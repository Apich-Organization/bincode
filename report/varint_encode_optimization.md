# Varint `encode` — chunked batch encoding of integer slices

## 1. Scope

| | |
|---|---|
| **Encoding path** | `varint` — Bincode's variable-length integer encoding (`IntEncoding::Variable`) |
| **Mode** | `encode` |
| **Touched** | `Vec<T>::encode` for primitive integer `T` |
| **Untouched** | `decode` (all formats), CBOR, `fixed`-int encoding, every non-integer `Encode` impl |

Everything outside that one cell of the matrix is byte-for-byte and bit-for-bit unchanged; the
measurements in §6 include controls that pin this down.

## 2. Root cause

The element-wise loop in `Vec::encode` was the only path available for integer slices:

```rust
for item in self {
    item.encode(encoder)?;
}
```

Each `u64` element lands in `varint::encode_unsigned::varint_encode_u64`, which does one of two
things:

* `val <= SINGLE_BYTE_MAX (250)` → `writer.write_u8(val)`: one capacity check, one `Vec::push`.
* otherwise → the `#[cold]` `varint_encode_u64_cold`, which builds a `[0u8; N]` buffer **on the
  stack** and calls `writer.write(&buf)`: a *second* capacity check plus a variable-length
  `copy_nonoverlapping`.

For a 10 000-element `Vec<u64>` that is 10 000 redundant capacity checks against a destination
whose capacity only ever grows, and — for multi-byte values — 10 000 stack-buffer constructions
and 10 000 short memcpys that exist only because the writer's size was not known up front. The
per-call overhead, not the payload, is what dominates.

A second, structural cause: the `Encode` impls for the primitive integers already advertised
fixed-int metadata (`__FIXED_SIZE_BINCODE_FIXED`, `__IS_POD_NATIVE_FIXED`) so that the
*fixed-int* branch of `Vec::encode` could bulk-encode, but advertised **nothing** for varint. So
`Vec::encode` could not even tell whether a slice's elements had a bounded wire size and always
fell into the generic loop.

Two designs were tried before the one that shipped, and both measured worse (§6.3):

* **Measure, then write once.** Compute the exact total wire size up front, ask for one contiguous
  region, fill it. 1.77–2.75× on large vectors, but **+27% / +57%** on 10 000 single-byte elements
  — the extra measurement pass costs more than it saves when each element is one byte.
* **Stage into a 512-byte buffer, `write` per chunk.** Dropped the measurement pass but added a
  copy out of the buffer. 1.70–2.26× on large, **+18.6%** on small.

## 3. The change

The shipped design has **neither** the extra pass **nor** the copy: it encodes directly into the
destination's spare capacity, a chunk at a time.

### `src/enc/mod.rs` — two hidden hooks on `Encode`

```rust
/// Largest number of bytes a single `Self` value can encode to as a varint.
#[doc(hidden)]
const __VARINT_MAX_SIZE: Option<usize> = None;

/// Exact total wire size of `slice` when every element is encoded as a varint.
#[doc(hidden)]
fn __varint_slice_len(slice: &[Self]) -> Option<usize>
where
    Self: Sized,   // keeps this out of the vtable: `Encode` stays object safe
{ None }
```

### `src/enc/impls.rs` — all 10 primitive integer impls set both

`u8`/`i8` → 1, `u16`/`i16` → 3, `u32`/`i32` → 5, `u64`/`i64`/`usize`/`isize` → 9.

### `src/enc/write.rs` — a capability flag on `Writer`

```rust
#[doc(hidden)]
const SUPPORTS_CONTIGUOUS_UNCHECKED: bool = false;
```

Opted into by `Vec<u8>` and `VecWriter` only. This is what keeps the change away from writers that
could not use the result. (`SliceWriter` was deliberately left out: enabling it measured **0.72×**
on `encode_into_slice`, so it stays on the element-wise path.)

### `src/features/impl_alloc.rs` — `encode_varint_chunked`

Gate inside `Vec::encode`:

```rust
} else if is_bincode
    && matches!(INT_ENCODING, IntEncoding::Variable)
    && <E::W as Writer>::SUPPORTS_CONTIGUOUS_UNCHECKED
    && <T as Encode>::__VARINT_MAX_SIZE.is_some()
{
    if self.len() >= VARINT_BATCH_MIN_LEN {          // 64
        encode_varint_chunked(self, encoder)?;
        return Ok(());
    }
    ...
```

and, out of line:

```rust
#[inline(never)]
fn encode_varint_chunked<T, E>(slice: &[T], encoder: &mut E) -> Result<(), EncodeError> {
    let Some(max_elem) = <T as Encode>::__VARINT_MAX_SIZE else { /* element-wise */ };
    const CHUNK_ELEMS: usize = 512;

    let mut rest = slice;
    while !rest.is_empty() {
        let take = CHUNK_ELEMS.min(rest.len());
        // One capacity reservation per *chunk* instead of one per element.
        let Some(Ok(ptr)) = encoder.writer().as_mut_slice_for_unchecked(take * max_elem) else {
            break;                       // writer can't go contiguous, or buffer nearly full
        };
        let mut chunked = EncoderImpl::new(
            unsafe { UncheckedSliceWriter::new(ptr) }, *encoder.config());
        for item in &rest[..take] {
            item.encode(&mut chunked)?;   // the *normal* Encode impls, unchecked stores
        }
        let used = unsafe { chunked.writer().ptr.offset_from(ptr) } as usize;
        unsafe { encoder.writer().advance_unchecked(used) };
        rest = &rest[take..];
    }
    if !rest.is_empty() {                 // fallback reports a shortfall exactly as before
        for item in rest { item.encode(encoder)?; }
    }
    Ok(())
}
```

`max_elem` bounds every element, so `take * max_elem` bytes always suffice and the inner loop needs
no bounds check. Safety rests on three facts, each stated at its `// SAFETY:` site: the region was
just reserved, `max_elem` bounds each store, and `advance_unchecked` advances by exactly what was
initialized.

**Why `#[inline(never)]`.** With the chunk loop inlined into `Vec::encode`, `encode_into_slice`
measured **0.87×** — a regression on a path this patch does not even execute (`SliceWriter` never
opts in). Moving the loop out of line restored it to **1.00×**, which is also the proof that the
residual movement in the combined benchmark is code layout rather than work.

### `src/varint/batch.rs` (new)

`unsigned_varint_len`, the `VarintLen` trait, `varint_slice_len`, and 6 unit tests. In release
builds it feeds nothing; in debug builds `encode_varint_chunked` accumulates the bytes it wrote and
asserts they equal the independent per-element measurement:

```rust
#[cfg(debug_assertions)]
debug_assert_eq!(<T as Encode>::__varint_slice_len(slice), Some(written), ...);
```

So a chunking bug fails loudly instead of silently producing different bytes.

### What was *not* changed

No bounds or validation check was removed, no error path was altered, and no test assertion was
touched. The bytes produced come from the very same `Encode` implementations — only the writer they
write into differs.

## 4. Correctness evidence

**Wire-format equivalence harness** (`/home/user/perf/src/bin/rt.rs`, mirrored to
`/home/user/perf_base`). 21 cases: all 10 integer types, `Vec<u64>`/`Vec<u32>` fixed, nested
`Vec<Vec<u64>>`, empty / one-element / one-big-element / `i64::MIN` edges, `encode_into_slice`
equality, and 4 truncation cases asserting the exact `UnexpectedEnd { additional: n }` errors.
It prints an FNV-1a digest and length per buffer, so any byte difference shows up as a diff.

Run against the **pristine baseline** (`/home/user/bincode_base`, from `git archive 9f49d0f`) and
the patched library, in **debug and release**:

```
$ diff /tmp/rt_base.txt /tmp/rt_new.txt      && echo IDENTICAL   # release
$ diff /tmp/rt_base.txt /tmp/rt_new_dbg.txt  && echo IDENTICAL   # debug (debug_assertions on)
IDENTICAL
IDENTICAL
$ tail -1 /tmp/rt_new.txt
ALL OK
```

The debug run is the stronger one: `debug_assertions` is on, so the `debug_assert_eq!` cross-check
above fires on every batched encode and compares the chunked output against the independent
measurement.

## 5. Test suite

The library's dev-dependency tree (criterion, tokio, proptest, loom, glam, chrono, uuid, bumpalo,
serde_json, tempfile, …) cannot be resolved in this sandbox — there is no crates.io access, and the
`compatibility` workspace member additionally needs the published `bincode` 1.x crate. So the
suite was run through a standalone harness that links the library by path:

* `/home/user/testrun` → `bincode-next` at `/home/user/bincode` (patched)
* `/home/user/testrun_base` → `bincode-next` at `/home/user/bincode_base` (pristine)

Both get an identical copy of `tests/` and identical feature mirrors, so the `#![cfg(feature = …)]`
gates inside the test files behave exactly as they do inside the library's own workspace.

| | patched | pristine |
|---|---|---|
| test targets | 34 | 34 |
| passed | **129** | 129 |
| failed | **0** | 0 |

```
$ diff <(grep -E '^test [a-z_]' /tmp/base_full.txt | sed 's/ ([0-9]*ms)//' | sort) \
       <(grep -E '^test [a-z_]' /tmp/new_full2.txt  | sed 's/ ([0-9]*ms)//' | sort) \
  && echo "ALL TEST NAMES + OUTCOMES IDENTICAL TO BASELINE"
ALL TEST NAMES + OUTCOMES IDENTICAL TO BASELINE
```

Plus the library's own in-src unit tests, including the 6 new ones:

```
$ cargo test --offline --lib -p bincode-next
test varint::batch::tests::narrow_signed_lengths_match_the_encoders ... ok
test varint::batch::tests::per_type_max_bounds_the_measurement ... ok
test varint::batch::tests::signed_lengths_match_the_signed_encoders ... ok
test varint::batch::tests::measured_lengths_match_the_encoder ... ok
test varint::batch::tests::slice_measurement_is_the_sum_of_per_value_lengths ... ok
test varint::batch::tests::unsigned_varint_len_boundaries ... ok
...
test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

**Not run, and why.** 12 of the 43 integration test files need a dev-dependency that cannot be
vendored offline (`proptest`, `tokio`, `loom`, `bumpalo`, `serde_json`, `tempfile`, `glam`,
`chrono`, `uuid`), and the `compatibility` member needs the published `bincode` 1.x. Those files
are unmodified by this patch. `cargo fmt` and `cargo clippy` are also unavailable — the installed
toolchain is a minimal profile with no `rustfmt`/`clippy` components and they cannot be downloaded.
As the nearest substitute, the library compiles with **zero warnings** in both debug and release
under the repo's own `[lints.rust]`/`[lints.clippy]` configuration.

## 6. Benchmarks

### 6.1 Method

This box has 2 vCPUs shared with the host; repeat runs of the *same* binary drift 10–30% on
medians. So the two arms are **interleaved** (`ab.sh` runs base, new, base, new … pinned with
`taskset -c 0`), 15 sampled rounds each, and the table ranks on **min over rounds** — the
least-noise estimator available here. Medians are printed alongside so the drift is visible.

### 6.2 Results

`encode_to_vec` / `encode_into_slice` of 10 000 elements, µs, min over 4 rounds × 15 samples:

| workload | base | patched | speedup | Δ |
|---|---:|---:|---:|---|
| `Vec<u64>` varint **large** (9 B/elem) | 78.72 | 31.83 | **2.473×** | −59.6% |
| `Vec<u32>` varint **large** (5 B/elem) | 65.86 | 19.09 | **3.450×** | −71.0% |
| `Vec<i64>` varint **large** (9 B/elem) | 78.79 | 33.43 | **2.357×** | −57.6% |
| `Vec<u64>` varint **mixed** width | 111.70 | 94.92 | **1.177×** | −15.0% |
| `Vec<u32>` varint small (1 B/elem) | 8.18 | 7.88 | 1.038× | −3.6% |
| `Vec<u64>` varint small (1 B/elem) | 8.29 | 8.54 | 0.971× | +3.0% |
| `Vec<u64>` varint tiny (8 elems) | 0.044 | 0.043 | 1.020× | −2.0% |
| `encode_into_slice` `Vec<u64>` large | 11.48 | 11.19 | 1.026× | −2.5% |
| *control:* `Vec<u64>` **fixed**-int | 0.025 | 0.024 | 1.023× | −2.3% |
| *control:* `decode_from_slice` large | 19.93 | 26.82 | 0.743× | +34.6% |
| *control:* `decode_from_slice` small | 1.92 | 2.07 | 0.929× | +7.6% |

The two `decode` rows are the only movement, and they are **not** real. `decode_from_slice` never
calls `Vec::encode` — nothing in the patch is on that path. Running the decode workloads alone,
with the encode side entirely out of the process (`/home/user/perf/src/bin/decbench.rs`):

```
decode_from_slice/Vec<u64>/varint/large   base 21.77   new 20.80
decode_from_slice/Vec<u64>/varint/small   base  1.92   new  1.91
decode_from_slice/Vec<u64>/varint/large   base 20.89   new 20.81
decode_from_slice/Vec<u64>/varint/small   base  1.91   new  1.91
decode_from_slice/Vec<u64>/varint/large   base 21.00   new 20.71
decode_from_slice/Vec<u64>/varint/small   base  1.91   new  1.91
```

Parity. The +34.6% in the combined table is code layout inside one benchmark binary — the same
effect that the `#[inline(never)]` extraction removed from `encode_into_slice` (0.87× → 1.00×).
The `fixed`-int control at 1.023× confirms the harness itself is sound.

Small vectors sit at 0.97–1.04×, i.e. inside the ±5% run-to-run band; the batch path is simply
below its break-even there and `VARINT_BATCH_MIN_LEN` keeps short slices (`tiny`) off it entirely.

### 6.3 Designs rejected, with numbers

Same harness, same protocol:

| design | `u64` large | `u32` large | small | `into_slice` |
|---|---:|---:|---:|---:|
| measure, then write once | 2.16× | 2.75× | **0.64×** | 1.00× |
| stage into 512 B buffer | 1.70× | 1.93× | **0.84×** | 0.88× |
| **shipped: chunked, direct to destination** | **2.47×** | **3.45×** | **0.97×** | **1.03×** |

### 6.4 Reproduction

```bash
export PATH=/home/user/.toolchain/rust/bin:$PATH
export CARGO_HOME=/home/user/.toolchain/cargo

# --- correctness: wire-format equivalence, debug + release ---
cd /home/user/perf      && cargo build --release --offline --bin rt && ./target/release/rt > /tmp/rt_new.txt
cd /home/user/perf_base && cargo build --release --offline --bin rt && ./target/release/rt > /tmp/rt_base.txt
diff /tmp/rt_base.txt /tmp/rt_new.txt && echo IDENTICAL
cd /home/user/perf && cargo build --offline --bin rt && ./target/debug/rt > /tmp/rt_new_dbg.txt
diff /tmp/rt_base.txt /tmp/rt_new_dbg.txt && echo IDENTICAL_DEBUG

# --- in-src unit tests (needs the manifest trimmed; see §5) ---
cd /home/user/bincode && cargo test --offline --lib -p bincode-next

# --- integration suite, patched vs pristine ---
cd /home/user/testrun      && cargo test --offline --no-fail-fast
cd /home/user/testrun_base && cargo test --offline --no-fail-fast

# --- benchmark table ---
cd /home/user/perf      && cargo build --release --offline --bin bench && ./ab.sh 15 4
cd /home/user/perf_base && cargo build --release --offline --bin bench   # baseline arm

# --- decode-only probe that isolates the layout artifact ---
cd /home/user/perf      && cargo build --release --offline --bin decbench
taskset -c 0 /home/user/perf_base/target/release/decbench 9
taskset -c 0 /home/user/perf/target/release/decbench 9
```

`ab.sh [rounds] [repeats]` defaults to 15 rounds × 4 repeats, pins both arms with
`taskset -c 0`, dumps every round to `/tmp/ab/`, and prints the table keyed on min-over-rounds.

## 7. Tuning knobs

| constant | value | effect |
|---|---|---|
| `VARINT_BATCH_MIN_LEN` | 64 | below it, slices stay on the element-wise path |
| `CHUNK_ELEMS` | 512 | elements per capacity reservation; bounds the over-reservation at `CHUNK_ELEMS * max_elem` |