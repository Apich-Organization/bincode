#![cfg(all(feature = "std", feature = "derive"))]
//! Regression tests for inputs found by the CI fuzzers.

use bincode_next::Decode;
use bincode_next::Encode;
use bincode_next::config;
use bincode_next::decode_from_slice;
use bincode_next::encode_to_vec;
use bincode_next::error::DecodeError;
use std::collections::BTreeMap;
use std::collections::HashMap;
use std::collections::HashSet;

type Key = Result<(u8, u8, u8), Vec<u8>>;

#[derive(Decode, Encode, PartialEq, Debug)]
struct Payload {
    map: BTreeMap<Key, String>,
    set: std::collections::BTreeSet<Vec<u8>>,
    heap: Vec<u32>,
}

/// `deterministic` fuzzer: batch varint decoding of `Vec<u32>` computed
/// `len * size_of::<T>() - consumed` and underflowed (panic in debug builds) because a
/// varint-encoded `u32` can occupy 5 bytes, more than its in-memory size of 4.
#[test]
fn varint_batch_decode_does_not_underflow_limit_accounting() {
    let crash: &[u8] = include_bytes!("fuzz_regressions/varint_vec_unclaim_underflow.bin");
    let lf = config::standard()
        .with_deterministic_bincode_length_first()
        .with_limit::<4096>();
    let core = config::standard()
        .with_deterministic_bincode()
        .with_limit::<4096>();
    let _ = decode_from_slice::<Payload, _>(crash, lf);
    let _ = decode_from_slice::<HashMap<Key, u8>, _>(crash, core);
    let _ = decode_from_slice::<HashSet<Key>, _>(crash, lf);

    // Minimal form: three 5-byte varint u32s (marker 0xFC + u32) under a byte limit.
    let mut bytes = vec![3u8];
    for v in [70_000u32, 80_000, 90_000] {
        bytes.push(252);
        bytes.extend_from_slice(&v.to_le_bytes());
    }
    let cfg = config::standard().with_limit::<64>();
    let (v, n): (Vec<u32>, usize) = decode_from_slice(&bytes, cfg).unwrap();
    assert_eq!(v, [70_000, 80_000, 90_000]);
    assert_eq!(n, bytes.len());
    let (v, _): (Vec<u64>, usize) = decode_from_slice(&bytes, cfg.with_limit::<128>()).unwrap();
    assert_eq!(v, [70_000, 80_000, 90_000]);
}

#[derive(Decode, Encode, PartialEq, Debug)]
struct Doc {
    a: u64,
    b: i64,
    c: String,
    d: Vec<u8>,
    e: Option<f64>,
    f: BTreeMap<String, Vec<i32>>,
}

/// `cbor` fuzzer: an indefinite-length array was accepted without charging its elements'
/// in-memory size against the limit, so re-encoding the result as a (definite) array — which
/// charges `len * size_of::<T>()` up front — was rejected with `LimitExceeded`.
#[test]
fn cbor_indefinite_array_charges_element_size() {
    let crash: &[u8] = include_bytes!("fuzz_regressions/cbor_indefinite_array_limit.bin");
    let cbor = config::standard().with_cbor_format().with_limit::<8192>();
    if let Ok((doc, _)) = decode_from_slice::<Doc, _>(crash, cbor) {
        let enc = encode_to_vec(&doc, cbor).unwrap();
        decode_from_slice::<Doc, _>(&enc, cbor).expect("re-decode of own encoding");
    }

    // 3000 one-byte ints: tiny on the wire, 12000 bytes as `Vec<i32>`.
    let mut indefinite = vec![0x9F];
    indefinite.extend(std::iter::repeat_n(0x01, 3000));
    indefinite.push(0xFF);
    let mut definite = vec![0x99, 0x0B, 0xB8]; // array(3000)
    definite.extend(std::iter::repeat_n(0x01, 3000));

    let cfg = config::standard().with_cbor_format().with_limit::<8192>();
    let a = decode_from_slice::<Vec<i32>, _>(&definite, cfg);
    let b = decode_from_slice::<Vec<i32>, _>(&indefinite, cfg);
    assert!(matches!(a, Err(DecodeError::LimitExceeded)), "{a:?}");
    assert!(
        matches!(b, Err(DecodeError::LimitExceeded)),
        "indefinite encoding must obey the same limit as the definite one: {b:?}"
    );

    // Below the limit both forms decode to the same value.
    let big = config::standard().with_cbor_format().with_limit::<65536>();
    let (a, _): (Vec<i32>, _) = decode_from_slice(&definite, big).unwrap();
    let (b, _): (Vec<i32>, _) = decode_from_slice(&indefinite, big).unwrap();
    assert_eq!(a, b);
}

#[derive(bincode_next::Fingerprint, Encode, Decode, PartialEq, Debug)]
struct Fp {
    a: u32,
    b: String,
}

/// `features_config` fuzzer: the seed passed to `with_fingerprint_and_seed` was ignored when
/// computing the schema hash, so every seed accepted every other seed's data.
#[test]
fn fingerprint_seed_changes_schema_hash() {
    let v = Fp { a: 1, b: "x".into() };
    let s1 = config::standard().with_fingerprint_and_seed::<1>();
    let s2 = config::standard().with_fingerprint_and_seed::<2>();
    let enc = encode_to_vec(&v, s1).unwrap();
    assert_eq!(decode_from_slice::<Fp, _>(&enc, s1).unwrap().0, v);
    assert!(decode_from_slice::<Fp, _>(&enc, s2).is_err());
    // The default seed (0) is unchanged by `with_fingerprint`.
    let d = config::standard().with_fingerprint();
    let z = config::standard().with_fingerprint_and_seed::<0>();
    assert_eq!(encode_to_vec(&v, d).unwrap(), encode_to_vec(&v, z).unwrap());
}

/// `compat` fuzzer: `Result`'s variant tag was written as a single byte in every config, but the
/// spec (and bincode 1.x / the serde path) use a `u32` discriminant, which is 4 bytes with
/// fixed-width integers.
#[test]
fn result_variant_tag_is_u32() {
    let ok: Result<u32, String> = Ok(7);
    let err: Result<u32, String> = Err("x".into());
    let legacy = config::legacy();
    assert_eq!(
        encode_to_vec(&ok, legacy).unwrap(),
        [0, 0, 0, 0, 7, 0, 0, 0]
    );
    assert_eq!(
        encode_to_vec(&err, legacy).unwrap(),
        [1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, b'x']
    );
    // Varint configs: a small u32 is still one byte, so the standard encoding is unchanged.
    assert_eq!(encode_to_vec(&ok, config::standard()).unwrap(), [0, 7]);
    for v in [ok, err] {
        for_each_cfg(&v);
    }
    fn for_each_cfg(v: &Result<u32, String>) {
        let c = config::standard()
            .with_big_endian()
            .with_fixed_int_encoding();
        let e = encode_to_vec(v, c).unwrap();
        assert_eq!(
            &decode_from_slice::<Result<u32, String>, _>(&e, c)
                .unwrap()
                .0,
            v
        );
    }
}

/// `reader_equiv` fuzzer: `IoReader<R>` did not implement `peek_u8`, so CBOR indefinite-length
/// containers decoded through `decode_from_std_read` diverged from `decode_from_slice`.
#[test]
fn reader_equiv_cbor_indefinite_length_parity() {
    use std::io::Read;

    #[derive(Encode, Decode, PartialEq, Debug)]
    enum Kind {
        Unit,
        Tuple(u32, i64),
        Struct { xs: Vec<i64>, name: Option<String> },
        Nested(Box<Kind>),
    }

    #[derive(Encode, Decode, PartialEq, Debug)]
    struct Msg {
        a: u8,
        b: u16,
        c: u32,
        d: u64,
        e: u128,
        f: usize,
        g: i8,
        h: i16,
        i: i32,
        j: i64,
        k: i128,
        l: isize,
        flag: bool,
        ch: char,
        fl: f32,
        db: f64,
        vu8: Vec<u8>,
        vi8: Vec<i8>,
        vu16: Vec<u16>,
        vi16: Vec<i16>,
        vu32: Vec<u32>,
        vi32: Vec<i32>,
        vu64: Vec<u64>,
        vi64: Vec<i64>,
        vu128: Vec<u128>,
        vi128: Vec<i128>,
        vusize: Vec<usize>,
        visize: Vec<isize>,
        vf32: Vec<f32>,
        vf64: Vec<f64>,
        vbool: Vec<bool>,
        vchar: Vec<char>,
        s: String,
        opt: Option<Vec<u32>>,
        nested: Vec<Vec<i16>>,
        arr: [u16; 4],
        tup: (u8, i64, String),
        kind: Kind,
        kinds: Vec<Kind>,
        map: BTreeMap<u16, Vec<u32>>,
        dq: std::collections::VecDeque<u32>,
        boxed: Box<[u32]>,
        res: Result<u32, String>,
    }

    struct Chunked<'a> {
        data: &'a [u8],
        pos: usize,
        chunks: &'a [u8],
        next: usize,
    }

    impl Read for Chunked<'_> {
        fn read(
            &mut self,
            buf: &mut [u8],
        ) -> std::io::Result<usize> {
            let pick = if self.chunks.is_empty() {
                1
            } else {
                self.chunks[self.next % self.chunks.len()]
            };
            let step = usize::from(pick) % 17 + 1;
            self.next += 1;
            let n = step.min(buf.len()).min(self.data.len() - self.pos);
            buf[..n].copy_from_slice(&self.data[self.pos..self.pos + n]);
            self.pos += n;
            Ok(n)
        }
    }

    let crash: &[u8] = include_bytes!("fuzz_regressions/reader_equiv_cbor_indefinite.bin");
    let cfg = config::standard()
        .with_cbor_format()
        .with_limit::<1048576>();

    // Check parity on the raw crash artifact (skipping the first few fuzzer-header bytes as in reader_equiv)
    for offset in 0..crash.len().min(32) {
        let raw = &crash[offset..];
        let slice_res = decode_from_slice::<Msg, _>(raw, cfg);
        let mut rd = Chunked {
            data: raw,
            pos: 0,
            chunks: &[1, 2, 3],
            next: 0,
        };
        let io_res = bincode_next::decode_from_std_read::<Msg, _, _>(&mut rd, cfg);
        assert_eq!(slice_res.is_ok(), io_res.is_ok(), "offset={offset}");
    }

    // Minimal CBOR indefinite-length array, map, and chunked byte string parity
    let array_indef = [0x9f, 0x01, 0x02, 0x03, 0xff];
    let (s_arr, n_arr): (Vec<u8>, usize) = decode_from_slice(&array_indef, cfg).unwrap();
    let mut rd = Chunked {
        data: &array_indef,
        pos: 0,
        chunks: &[1],
        next: 0,
    };
    let io_arr: Vec<u8> = bincode_next::decode_from_std_read(&mut rd, cfg).unwrap();
    assert_eq!(s_arr, io_arr);
    assert_eq!(n_arr, array_indef.len());
    assert_eq!(rd.pos, array_indef.len());

    let map_indef = [0xbf, 0x01, 0x02, 0x03, 0x04, 0xff];
    let (s_map, n_map): (BTreeMap<u8, u8>, usize) = decode_from_slice(&map_indef, cfg).unwrap();
    let mut rd = Chunked {
        data: &map_indef,
        pos: 0,
        chunks: &[1, 2],
        next: 0,
    };
    let io_map: BTreeMap<u8, u8> = bincode_next::decode_from_std_read(&mut rd, cfg).unwrap();
    assert_eq!(s_map, io_map);
    assert_eq!(n_map, map_indef.len());
    assert_eq!(rd.pos, map_indef.len());

    let bytes_indef = [0x5f, 0x42, 0xaa, 0xbb, 0x41, 0xcc, 0xff];
    let (s_bytes, n_bytes): (Vec<u8>, usize) = decode_from_slice(&bytes_indef, cfg).unwrap();
    let mut rd = Chunked {
        data: &bytes_indef,
        pos: 0,
        chunks: &[1],
        next: 0,
    };
    let io_bytes: Vec<u8> = bincode_next::decode_from_std_read(&mut rd, cfg).unwrap();
    assert_eq!(s_bytes, io_bytes);
    assert_eq!(n_bytes, bytes_indef.len());
    assert_eq!(rd.pos, bytes_indef.len());
}
