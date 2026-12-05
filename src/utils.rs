pub trait Sealed {}

impl<T> Sealed for &mut T where T: Sealed {}

/// A helper trait to perform compile-time checks on bit-packed fields.
pub trait BitPackedCheck<const BITS: u8> {
    /// Performs the check.
    const CHECK: ();
}

impl<const BITS: u8, T> BitPackedCheck<BITS> for T {
    const CHECK: () = assert!(
        BITS > 0 && BITS <= 64 && BITS as usize <= core::mem::size_of::<Self>() * 8,
        "Bit width must be 1-64 and not exceed type size"
    );
}

/// A trait to indicate that a type is a bincode primitive.
/// This is used for bulk copy optimizations when the configuration allows it.
pub trait IsPrimitive: Copy + 'static {}

impl IsPrimitive for u8 {}
impl IsPrimitive for i8 {}
impl IsPrimitive for u16 {}
impl IsPrimitive for i16 {}
impl IsPrimitive for u32 {}
impl IsPrimitive for i32 {}
impl IsPrimitive for u64 {}
impl IsPrimitive for i64 {}
impl IsPrimitive for u128 {}
impl IsPrimitive for i128 {}
impl IsPrimitive for f32 {}
impl IsPrimitive for f64 {}

#[doc(hidden)]
#[macro_export]
macro_rules! assume {
    ($cond:expr) => {
        if !$cond {
            debug_assert!(false, "Assumption failed: {}", stringify!($cond));
            unsafe { core::hint::unreachable_unchecked() };
        }
    };
}

pub use assume;

#[cfg(not(is_nightly))]
#[cold]
#[inline(always)]
const fn cold_path() {}

/// Hints to the compiler that `b` is likely to be `true`.
#[inline(always)]
#[must_use]
pub const fn likely(b: bool) -> bool {
    #[cfg(is_nightly)]
    {
        core::intrinsics::likely(b)
    }
    #[cfg(not(is_nightly))]
    {
        if !b {
            cold_path();
        }
        b
    }
}

/// Hints to the compiler that `b` is unlikely to be `true`.
#[inline(always)]
#[must_use]
pub const fn unlikely(b: bool) -> bool {
    #[cfg(is_nightly)]
    {
        core::intrinsics::unlikely(b)
    }
    #[cfg(not(is_nightly))]
    {
        if b {
            cold_path();
        }
        b
    }
}

#[doc(hidden)]
#[macro_export]
macro_rules! is_likely {
    ($e:expr) => {{ $crate::utils::likely($e) }};
}

pub use is_likely;

#[doc(hidden)]
#[macro_export]
macro_rules! is_unlikely {
    ($e:expr) => {{ $crate::utils::unlikely($e) }};
}

/// Const-evaluable addition of two optional fixed wire sizes.
#[doc(hidden)]
#[inline(always)]
#[must_use]
pub const fn add_fixed_size(
    a: Option<usize>,
    b: Option<usize>,
) -> Option<usize> {
    match (a, b) {
        | (Some(x), Some(y)) => x.checked_add(y),
        | _ => None,
    }
}

/// Const-evaluable multiplication of an optional fixed wire size by a constant count.
#[doc(hidden)]
#[inline(always)]
#[must_use]
pub const fn mul_fixed_size(
    a: Option<usize>,
    n: usize,
) -> Option<usize> {
    match a {
        | Some(x) => x.checked_mul(n),
        | None => None,
    }
}

/// Resolves the compile-time fixed wire size for a given `Config`, or `None` if variable-length.
#[doc(hidden)]
#[inline(always)]
#[must_use]
pub const fn fixed_wire_size<C: crate::config::Config>(
    fixed: Option<usize>,
    varint: Option<usize>,
) -> Option<usize> {
    use crate::config::Format;
    use crate::config::IntEncoding;
    match <C as crate::config::InternalFormatConfig>::FORMAT {
        | Format::Bincode | Format::BincodeDeterministic => {
            match <C as crate::config::InternalIntEncodingConfig>::INT_ENCODING {
                | IntEncoding::Fixed => fixed,
                | IntEncoding::Variable => varint,
            }
        },
        | Format::Cbor | Format::CborDeterministic => None,
    }
}

/// Returns `true` if a slice/array/struct of `T` can be bulk-copied as raw bytes.
#[doc(hidden)]
#[inline(always)]
#[must_use]
pub const fn is_pod_bulk_copy<C: crate::config::Config>(
    pod_fixed: bool,
    pod_varint: bool,
    elem_size: usize,
) -> bool {
    use crate::config::Endianness;
    use crate::config::Format;
    use crate::config::IntEncoding;

    let is_bincode = matches!(
        <C as crate::config::InternalFormatConfig>::FORMAT,
        Format::Bincode | Format::BincodeDeterministic
    );
    if !is_bincode {
        return false;
    }
    let is_native_endian = match <C as crate::config::InternalEndianConfig>::ENDIAN {
        | Endianness::Little => cfg!(target_endian = "little"),
        | Endianness::Big => cfg!(target_endian = "big"),
    };
    if elem_size > 1 && !is_native_endian {
        return false;
    }
    match <C as crate::config::InternalIntEncodingConfig>::INT_ENCODING {
        | IntEncoding::Fixed => pod_fixed,
        | IntEncoding::Variable => pod_varint,
    }
}

/// Issues a non-faulting read prefetch hint for `ptr` when supported by the target.
///
/// # Safety
///
/// `ptr` does not need to be dereferenceable on architectures where prefetch is a hint,
/// but callers should only pass pointers derived from valid allocations.
#[cfg(feature = "alloc")]
#[inline(always)]
#[allow(unsafe_code, unused_variables)]
pub(crate) unsafe fn prefetch_read(ptr: *const u8) {
    #[cfg(all(target_arch = "x86_64", target_feature = "sse"))]
    // SAFETY: `_mm_prefetch` is a non-faulting hint.
    unsafe {
        core::arch::x86_64::_mm_prefetch(ptr.cast::<i8>(), core::arch::x86_64::_MM_HINT_T0);
    }
    #[cfg(target_arch = "aarch64")]
    // SAFETY: `prfm pldl1keep` is a non-faulting prefetch hint.
    unsafe {
        core::arch::asm!(
            "prfm pldl1keep, [{ptr}]",
            ptr = in(reg) ptr,
            options(nostack, preserves_flags, readonly)
        );
    }
    #[cfg(all(
        any(target_arch = "riscv64", target_arch = "riscv32"),
        target_feature = "zicbop"
    ))]
    // SAFETY: `prefetch.r` (Zicbop) is a non-faulting cache prefetch hint.
    unsafe {
        core::arch::asm!(
            "prefetch.r 0({ptr})",
            ptr = in(reg) ptr,
            options(nostack, preserves_flags, readonly)
        );
    }
}

/// Returns `true` if `bytes` contains only ASCII bytes (`< 0x80`), using overlapping loads and SIMD.
#[inline(always)]
#[must_use]
#[allow(unsafe_code, clippy::cast_ptr_alignment, clippy::too_many_lines)]
pub(crate) fn is_ascii_fast(bytes: &[u8]) -> bool {
    const ASCII_MASK_64: u64 = 0x8080_8080_8080_8080;
    const ASCII_MASK_32: u32 = 0x8080_8080;

    let len = bytes.len();
    if len == 0 {
        return true;
    }
    let ptr = bytes.as_ptr();

    if len < 4 {
        // SAFETY: `len` is 1, 2, or 3, so all indexed bytes are within `bytes`.
        unsafe {
            let mut b = *ptr;
            if len >= 2 {
                b |= *ptr.add(1);
            }
            if len == 3 {
                b |= *ptr.add(2);
            }
            return b < 0x80;
        }
    }

    if len < 8 {
        // SAFETY: `4 <= len < 8`, so `[0..4]` and `[len-4..len]` are both valid 4-byte reads.
        unsafe {
            let a = core::ptr::read_unaligned(ptr.cast::<u32>());
            let b = core::ptr::read_unaligned(ptr.add(len - 4).cast::<u32>());
            return ((a | b) & ASCII_MASK_32) == 0;
        }
    }

    if len < 16 {
        // SAFETY: `8 <= len < 16`, so `[0..8]` and `[len-8..len]` are both valid 8-byte reads.
        unsafe {
            let a = core::ptr::read_unaligned(ptr.cast::<u64>());
            let b = core::ptr::read_unaligned(ptr.add(len - 8).cast::<u64>());
            return ((a | b) & ASCII_MASK_64) == 0;
        }
    }

    #[cfg(all(target_arch = "x86_64", target_feature = "sse2"))]
    // SAFETY: `len >= 16` and SSE2 is enabled on this target.
    unsafe {
        use core::arch::x86_64::__m128i;
        use core::arch::x86_64::_mm_loadu_si128;
        use core::arch::x86_64::_mm_movemask_epi8;
        use core::arch::x86_64::_mm_or_si128;

        if len <= 32 {
            let a = _mm_loadu_si128(ptr.cast::<__m128i>());
            let b = _mm_loadu_si128(ptr.add(len - 16).cast::<__m128i>());
            return _mm_movemask_epi8(_mm_or_si128(a, b)) == 0;
        }
        let mut p = ptr;
        let end32 = ptr.add(len - 32);
        let mut acc1 = _mm_loadu_si128(ptr.add(len - 16).cast::<__m128i>());
        let mut acc2 = acc1;
        while p <= end32 {
            acc1 = _mm_or_si128(acc1, _mm_loadu_si128(p.cast::<__m128i>()));
            acc2 = _mm_or_si128(acc2, _mm_loadu_si128(p.add(16).cast::<__m128i>()));
            p = p.add(32);
        }
        if p < ptr.add(len - 16) {
            acc1 = _mm_or_si128(acc1, _mm_loadu_si128(p.cast::<__m128i>()));
        }
        _mm_movemask_epi8(_mm_or_si128(acc1, acc2)) == 0
    }

    #[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
    // SAFETY: `len >= 16` and NEON is enabled on this target.
    unsafe {
        use core::arch::aarch64::vld1q_u8;
        use core::arch::aarch64::vmaxvq_u8;
        use core::arch::aarch64::vorrq_u8;

        if len <= 32 {
            let a = vld1q_u8(ptr);
            let b = vld1q_u8(ptr.add(len - 16));
            return vmaxvq_u8(vorrq_u8(a, b)) < 0x80;
        }
        let mut p = ptr;
        let end32 = ptr.add(len - 32);
        let mut acc1 = vld1q_u8(ptr.add(len - 16));
        let mut acc2 = acc1;
        while p <= end32 {
            acc1 = vorrq_u8(acc1, vld1q_u8(p));
            acc2 = vorrq_u8(acc2, vld1q_u8(p.add(16)));
            p = p.add(32);
        }
        if p < ptr.add(len - 16) {
            acc1 = vorrq_u8(acc1, vld1q_u8(p));
        }
        return vmaxvq_u8(vorrq_u8(acc1, acc2)) < 0x80;
    }

    #[cfg(all(
        any(target_arch = "riscv64", target_arch = "riscv32"),
        target_feature = "v"
    ))]
    // SAFETY: `len >= 16` and RISC-V Vector extension (`v`) is enabled on this target.
    unsafe {
        let mut rem = len;
        let mut p = ptr;
        while rem > 0 {
            let vl: usize;
            let first: isize;
            core::arch::asm!(
                "vsetvli {vl}, {rem}, e8, m1, ta, ma",
                "vle8.v v8, ({p})",
                "vmsgtu.vx v0, v8, {limit}",
                "vfirst.m {first}, v0",
                rem = in(reg) rem,
                p = in(reg) p,
                limit = in(reg) 0x7Fu8,
                vl = out(reg) vl,
                first = out(reg) first,
                out("v0") _,
                out("v8") _,
                options(nostack, readonly),
            );
            if first >= 0 {
                return false;
            }
            p = p.add(vl);
            rem -= vl;
        }
        return true;
    }

    #[cfg(not(any(
        all(target_arch = "x86_64", target_feature = "sse2"),
        all(target_arch = "aarch64", target_feature = "neon"),
        all(
            any(target_arch = "riscv64", target_arch = "riscv32"),
            target_feature = "v"
        )
    )))]
    {
        // SAFETY: `len >= 16` guarantees all 8-byte unaligned loads stay within `bytes`.
        unsafe {
            let mut p = ptr;
            let end16 = ptr.add(len - 16);
            let mut acc1 = core::ptr::read_unaligned(ptr.add(len - 8).cast::<u64>());
            let mut acc2 = acc1;
            while p <= end16 {
                acc1 |= core::ptr::read_unaligned(p.cast::<u64>());
                acc2 |= core::ptr::read_unaligned(p.add(8).cast::<u64>());
                p = p.add(16);
            }
            if p < ptr.add(len - 8) {
                acc1 |= core::ptr::read_unaligned(p.cast::<u64>());
            }
            ((acc1 | acc2) & ASCII_MASK_64) == 0
        }
    }
}

#[cold]
#[inline(never)]
fn from_utf8_slow(bytes: &[u8]) -> Result<&str, crate::error::DecodeError> {
    core::str::from_utf8(bytes)
        .map_err(|inner| crate::error::cold_decode_error_utf8::<()>(inner).unwrap_err())
}

/// Validates UTF-8 with an inline SWAR ASCII fast path and a cold fallback for non-ASCII.
///
/// # Errors
///
/// Returns `DecodeError::Utf8` if `bytes` is not valid UTF-8.
#[inline(always)]
#[allow(unsafe_code)]
pub(crate) fn from_utf8_fast(bytes: &[u8]) -> Result<&str, crate::error::DecodeError> {
    if is_likely!(is_ascii_fast(bytes)) {
        // SAFETY: `is_ascii_fast(bytes)` verified every byte is `< 0x80`, which is valid UTF-8.
        Ok(unsafe { core::str::from_utf8_unchecked(bytes) })
    } else {
        from_utf8_slow(bytes)
    }
}

pub use is_unlikely;
