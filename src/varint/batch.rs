//! Slice-wide varint length measurement.
//!
//! The chunked varint encoder in [`crate::enc::encode_varint_slice_chunked`] writes batches of
//! elements straight into the destination's spare capacity, sized from
//! [`Encode::__VARINT_MAX_SIZE`](crate::enc::Encode) rather than from a measurement. This module
//! provides the *exact* counterpart: the true wire size of a whole slice of primitive integers.
//!
//! It serves two purposes:
//! 1. Accelerating [`SizeWriter`](crate::enc::write::SizeWriter) (pass 1 of `encode_to_vec`) in O(N)
//!    without any per-element writer dispatch.
//! 2. Cross-checking the chunked encoder in debug builds so any mismatch fails loudly.

#![allow(clippy::cast_sign_loss)]

use core::num::NonZeroI8;
use core::num::NonZeroI16;
use core::num::NonZeroI32;
use core::num::NonZeroI64;
use core::num::NonZeroI128;
use core::num::NonZeroIsize;
use core::num::NonZeroU8;
use core::num::NonZeroU16;
use core::num::NonZeroU32;
use core::num::NonZeroU64;
use core::num::NonZeroU128;
use core::num::NonZeroUsize;

use super::SINGLE_BYTE_MAX;

/// Exact wire size of the varint encoding of a single unsigned `u64` value.
#[inline(always)]
#[must_use]
pub const fn unsigned_varint_len(value: u64) -> usize {
    if value <= SINGLE_BYTE_MAX as u64 {
        1
    } else if value <= u16::MAX as u64 {
        3
    } else if value <= u32::MAX as u64 {
        5
    } else {
        9
    }
}

/// Exact wire size of the varint encoding of a single unsigned `u128` value.
#[inline(always)]
#[must_use]
pub const fn unsigned_varint_len_u128(value: u128) -> usize {
    if value <= SINGLE_BYTE_MAX as u128 {
        1
    } else if value <= u16::MAX as u128 {
        3
    } else if value <= u32::MAX as u128 {
        5
    } else if value <= u64::MAX as u128 {
        9
    } else {
        17
    }
}

/// A type whose varint encoding length can be measured in bulk.
pub trait VarintLen: Copy {
    /// Largest number of bytes a single value of this type can encode to.
    const MAX: usize;

    /// Wire size of the varint encoding of `value`.
    fn varint_len(value: Self) -> usize;
}

#[inline(always)]
const fn zigzag_i16(value: i16) -> u16 {
    (value.wrapping_shl(1) ^ value.wrapping_shr(15)) as u16
}

#[inline(always)]
const fn zigzag_i32(value: i32) -> u32 {
    (value.wrapping_shl(1) ^ value.wrapping_shr(31)) as u32
}

#[inline(always)]
const fn zigzag_i64(value: i64) -> u64 {
    (value.wrapping_shl(1) ^ value.wrapping_shr(63)) as u64
}

#[inline(always)]
const fn zigzag_i128(value: i128) -> u128 {
    (value.wrapping_shl(1) ^ value.wrapping_shr(127)) as u128
}

#[inline(always)]
const fn zigzag_isize(value: isize) -> usize {
    (value.wrapping_shl(1) ^ value.wrapping_shr(usize::BITS - 1)) as usize
}

impl VarintLen for u8 {
    const MAX: usize = 1;

    #[inline(always)]
    fn varint_len(_value: Self) -> usize {
        1
    }
}

impl VarintLen for i8 {
    const MAX: usize = 1;

    #[inline(always)]
    fn varint_len(_value: Self) -> usize {
        1
    }
}

impl VarintLen for NonZeroU8 {
    const MAX: usize = 1;

    #[inline(always)]
    fn varint_len(_value: Self) -> usize {
        1
    }
}

impl VarintLen for NonZeroI8 {
    const MAX: usize = 1;

    #[inline(always)]
    fn varint_len(_value: Self) -> usize {
        1
    }
}

impl VarintLen for u16 {
    const MAX: usize = 3;

    #[inline(always)]
    fn varint_len(value: Self) -> usize {
        unsigned_varint_len(u64::from(value))
    }
}

impl VarintLen for NonZeroU16 {
    const MAX: usize = 3;

    #[inline(always)]
    fn varint_len(value: Self) -> usize {
        unsigned_varint_len(u64::from(value.get()))
    }
}

impl VarintLen for i16 {
    const MAX: usize = 3;

    #[inline(always)]
    fn varint_len(value: Self) -> usize {
        unsigned_varint_len(u64::from(zigzag_i16(value)))
    }
}

impl VarintLen for NonZeroI16 {
    const MAX: usize = 3;

    #[inline(always)]
    fn varint_len(value: Self) -> usize {
        unsigned_varint_len(u64::from(zigzag_i16(value.get())))
    }
}

impl VarintLen for u32 {
    const MAX: usize = 5;

    #[inline(always)]
    fn varint_len(value: Self) -> usize {
        unsigned_varint_len(u64::from(value))
    }
}

impl VarintLen for NonZeroU32 {
    const MAX: usize = 5;

    #[inline(always)]
    fn varint_len(value: Self) -> usize {
        unsigned_varint_len(u64::from(value.get()))
    }
}

impl VarintLen for i32 {
    const MAX: usize = 5;

    #[inline(always)]
    fn varint_len(value: Self) -> usize {
        unsigned_varint_len(u64::from(zigzag_i32(value)))
    }
}

impl VarintLen for NonZeroI32 {
    const MAX: usize = 5;

    #[inline(always)]
    fn varint_len(value: Self) -> usize {
        unsigned_varint_len(u64::from(zigzag_i32(value.get())))
    }
}

impl VarintLen for u64 {
    const MAX: usize = 9;

    #[inline(always)]
    fn varint_len(value: Self) -> usize {
        unsigned_varint_len(value)
    }
}

impl VarintLen for NonZeroU64 {
    const MAX: usize = 9;

    #[inline(always)]
    fn varint_len(value: Self) -> usize {
        unsigned_varint_len(value.get())
    }
}

impl VarintLen for i64 {
    const MAX: usize = 9;

    #[inline(always)]
    fn varint_len(value: Self) -> usize {
        unsigned_varint_len(zigzag_i64(value))
    }
}

impl VarintLen for NonZeroI64 {
    const MAX: usize = 9;

    #[inline(always)]
    fn varint_len(value: Self) -> usize {
        unsigned_varint_len(zigzag_i64(value.get()))
    }
}

impl VarintLen for usize {
    const MAX: Self = 9;

    #[inline(always)]
    fn varint_len(value: Self) -> usize {
        unsigned_varint_len(value as u64)
    }
}

impl VarintLen for NonZeroUsize {
    const MAX: usize = 9;

    #[inline(always)]
    fn varint_len(value: Self) -> usize {
        unsigned_varint_len(value.get() as u64)
    }
}

impl VarintLen for isize {
    const MAX: usize = 9;

    #[inline(always)]
    fn varint_len(value: Self) -> usize {
        unsigned_varint_len(zigzag_isize(value) as u64)
    }
}

impl VarintLen for NonZeroIsize {
    const MAX: usize = 9;

    #[inline(always)]
    fn varint_len(value: Self) -> usize {
        unsigned_varint_len(zigzag_isize(value.get()) as u64)
    }
}

impl VarintLen for u128 {
    const MAX: usize = 17;

    #[inline(always)]
    fn varint_len(value: Self) -> usize {
        unsigned_varint_len_u128(value)
    }
}

impl VarintLen for NonZeroU128 {
    const MAX: usize = 17;

    #[inline(always)]
    fn varint_len(value: Self) -> usize {
        unsigned_varint_len_u128(value.get())
    }
}

impl VarintLen for i128 {
    const MAX: usize = 17;

    #[inline(always)]
    fn varint_len(value: Self) -> usize {
        unsigned_varint_len_u128(zigzag_i128(value))
    }
}

impl VarintLen for NonZeroI128 {
    const MAX: usize = 17;

    #[inline(always)]
    fn varint_len(value: Self) -> usize {
        unsigned_varint_len_u128(zigzag_i128(value.get()))
    }
}

/// Exact total varint wire size of every element of `slice`.
///
/// Returns `None` when the total cannot be represented as a `usize`, in which case callers must
/// fall back to the element-wise path.
#[inline(always)]
pub fn varint_slice_len<T: VarintLen>(slice: &[T]) -> Option<usize> {
    if T::MAX == 1 {
        return Some(slice.len());
    }
    if slice.len() > usize::MAX / T::MAX {
        return None;
    }
    let mut total = 0usize;
    for value in slice {
        total = total.wrapping_add(T::varint_len(*value));
    }
    Some(total)
}

#[cfg(all(test, feature = "alloc"))]
mod tests {
    use alloc::vec;
    use alloc::vec::Vec;
    use core::num::NonZeroI8;
    use core::num::NonZeroI128;
    use core::num::NonZeroU8;
    use core::num::NonZeroU128;

    use super::VarintLen;
    use super::unsigned_varint_len;
    use super::unsigned_varint_len_u128;
    use super::varint_slice_len;
    use crate::config::Endianness;
    use crate::enc::write::SliceWriter;
    use crate::varint::varint_encode_i16;
    use crate::varint::varint_encode_i32;
    use crate::varint::varint_encode_i64;
    use crate::varint::varint_encode_i128;
    use crate::varint::varint_encode_isize;
    use crate::varint::varint_encode_u16;
    use crate::varint::varint_encode_u32;
    use crate::varint::varint_encode_u64;
    use crate::varint::varint_encode_u128;
    use crate::varint::varint_encode_usize;

    fn check_unsigned(slice: &[u64]) {
        let predicted = varint_slice_len(slice).expect("test slices are far too short to overflow");
        let mut buffer = [0u8; 8192];
        let mut writer = SliceWriter::new(&mut buffer);
        let mut actual = 0usize;
        for &value in slice {
            let before = writer.bytes_written();
            varint_encode_u64(&mut writer, Endianness::Little, value).unwrap();
            actual += writer.bytes_written() - before;
        }
        assert_eq!(predicted, actual);
    }

    fn boundary_values() -> Vec<u64> {
        let mut cases = vec![
            0,
            1,
            u64::from(super::super::SINGLE_BYTE_MAX),
            u64::from(super::super::SINGLE_BYTE_MAX) + 1,
            255,
            256,
            u64::from(u16::MAX),
            u64::from(u16::MAX) + 1,
            u64::from(u32::MAX),
            u64::from(u32::MAX) + 1,
            u64::MAX,
        ];
        let mut state = 0x2545_F491_4F6C_DD1D;
        for _ in 0..512 {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            cases.push(state);
        }
        cases
    }

    #[test]
    fn unsigned_varint_len_boundaries() {
        assert_eq!(unsigned_varint_len(0), 1);
        assert_eq!(unsigned_varint_len(250), 1);
        assert_eq!(unsigned_varint_len(251), 3);
        assert_eq!(unsigned_varint_len(u64::from(u16::MAX)), 3);
        assert_eq!(unsigned_varint_len(u64::from(u16::MAX) + 1), 5);
        assert_eq!(unsigned_varint_len(u64::from(u32::MAX)), 5);
        assert_eq!(unsigned_varint_len(u64::from(u32::MAX) + 1), 9);
        assert_eq!(unsigned_varint_len(u64::MAX), 9);

        assert_eq!(unsigned_varint_len_u128(u128::from(u64::MAX)), 9);
        assert_eq!(unsigned_varint_len_u128(u128::from(u64::MAX) + 1), 17);
        assert_eq!(unsigned_varint_len_u128(u128::MAX), 17);
    }

    #[test]
    fn u8_i8_always_one_byte() {
        for v in 0..=u8::MAX {
            assert_eq!(<u8 as VarintLen>::varint_len(v), 1);
            if let Some(nz) = NonZeroU8::new(v) {
                assert_eq!(<NonZeroU8 as VarintLen>::varint_len(nz), 1);
            }
        }
        for v in i8::MIN..=i8::MAX {
            assert_eq!(<i8 as VarintLen>::varint_len(v), 1);
            if let Some(nz) = NonZeroI8::new(v) {
                assert_eq!(<NonZeroI8 as VarintLen>::varint_len(nz), 1);
            }
        }
        assert_eq!(varint_slice_len(&[251u8, 255u8, 0u8]), Some(3));
        assert_eq!(varint_slice_len(&[-128i8, -126i8, 127i8]), Some(3));
    }

    #[test]
    fn measured_lengths_match_the_encoder() {
        let cases = boundary_values();
        check_unsigned(&cases);

        for &max in &[250u64, 300, 70_000, 5_000_000_000] {
            let slice: Vec<u64> = cases.iter().map(|&v| v % (max + 1)).collect();
            check_unsigned(&slice);
        }

        check_unsigned(&[]);
        check_unsigned(&[0]);
        check_unsigned(&[u64::MAX]);
    }

    #[test]
    fn per_type_max_bounds_the_measurement() {
        assert_eq!(<u8 as VarintLen>::MAX, 1);
        assert_eq!(<i8 as VarintLen>::MAX, 1);
        assert_eq!(<u16 as VarintLen>::MAX, 3);
        assert_eq!(<i16 as VarintLen>::MAX, 3);
        assert_eq!(<u32 as VarintLen>::MAX, 5);
        assert_eq!(<i32 as VarintLen>::MAX, 5);
        assert_eq!(<u64 as VarintLen>::MAX, 9);
        assert_eq!(<i64 as VarintLen>::MAX, 9);
        assert_eq!(<usize as VarintLen>::MAX, 9);
        assert_eq!(<isize as VarintLen>::MAX, 9);
        assert_eq!(<u128 as VarintLen>::MAX, 17);
        assert_eq!(<i128 as VarintLen>::MAX, 17);

        for value in [
            0u64,
            250,
            251,
            u64::from(u16::MAX),
            u64::from(u16::MAX) + 1,
            u64::MAX,
        ] {
            assert!(unsigned_varint_len(value) <= <u64 as VarintLen>::MAX);
        }
    }

    #[test]
    fn signed_and_128_lengths_match_the_encoders() {
        let values: [i64; 9] = [
            0,
            1,
            -1,
            127,
            -128,
            i64::from(i16::MAX),
            i64::from(i16::MIN),
            i64::from(i32::MAX),
            i64::MIN,
        ];
        let mut buffer = [0u8; 64];
        for &value in &values {
            let mut writer = SliceWriter::new(&mut buffer);
            varint_encode_i64(&mut writer, Endianness::Little, value).unwrap();
            assert_eq!(
                <i64 as VarintLen>::varint_len(value),
                writer.bytes_written()
            );

            let mut writer = SliceWriter::new(&mut buffer);
            varint_encode_isize(&mut writer, Endianness::Little, value as isize).unwrap();
            assert_eq!(
                <isize as VarintLen>::varint_len(value as isize),
                writer.bytes_written()
            );
        }

        for value in [
            0u128,
            250,
            251,
            u128::from(u64::MAX),
            u128::from(u64::MAX) + 1,
            u128::MAX,
        ] {
            let mut writer = SliceWriter::new(&mut buffer);
            varint_encode_u128(&mut writer, Endianness::Little, value).unwrap();
            assert_eq!(
                <u128 as VarintLen>::varint_len(value),
                writer.bytes_written()
            );
            if let Some(nz) = NonZeroU128::new(value) {
                assert_eq!(
                    <NonZeroU128 as VarintLen>::varint_len(nz),
                    writer.bytes_written()
                );
            }
        }

        for value in [
            0i128,
            1,
            -1,
            i128::from(i64::MAX),
            i128::from(i64::MIN),
            i128::MAX,
            i128::MIN,
        ] {
            let mut writer = SliceWriter::new(&mut buffer);
            varint_encode_i128(&mut writer, Endianness::Little, value).unwrap();
            assert_eq!(
                <i128 as VarintLen>::varint_len(value),
                writer.bytes_written()
            );
            if let Some(nz) = NonZeroI128::new(value) {
                assert_eq!(
                    <NonZeroI128 as VarintLen>::varint_len(nz),
                    writer.bytes_written()
                );
            }
        }
    }

    #[test]
    fn narrow_signed_lengths_match_the_encoders() {
        let mut buffer = [0u8; 64];
        for value in [0i16, 1, -1, 250, 251, -256, i16::MAX, i16::MIN] {
            let mut writer = SliceWriter::new(&mut buffer);
            varint_encode_i16(&mut writer, Endianness::Little, value).unwrap();
            assert_eq!(
                <i16 as VarintLen>::varint_len(value),
                writer.bytes_written()
            );

            let mut writer = SliceWriter::new(&mut buffer);
            varint_encode_u16(&mut writer, Endianness::Little, value as u16).unwrap();
            assert_eq!(
                <u16 as VarintLen>::varint_len(value as u16),
                writer.bytes_written()
            );
        }
        for value in [0i32, 1, -1, 70_000, -70_000, i32::MAX, i32::MIN] {
            let mut writer = SliceWriter::new(&mut buffer);
            varint_encode_i32(&mut writer, Endianness::Little, value).unwrap();
            assert_eq!(
                <i32 as VarintLen>::varint_len(value),
                writer.bytes_written()
            );

            let mut writer = SliceWriter::new(&mut buffer);
            varint_encode_u32(&mut writer, Endianness::Little, value as u32).unwrap();
            assert_eq!(
                <u32 as VarintLen>::varint_len(value as u32),
                writer.bytes_written()
            );
        }
        for value in [0usize, 1, 300, usize::MAX] {
            let mut writer = SliceWriter::new(&mut buffer);
            varint_encode_usize(&mut writer, Endianness::Little, value).unwrap();
            assert_eq!(
                <usize as VarintLen>::varint_len(value),
                writer.bytes_written()
            );
        }
    }

    #[test]
    fn slice_measurement_is_the_sum_of_per_value_lengths() {
        let cases = boundary_values();
        let expected: usize = cases.iter().map(|&v| unsigned_varint_len(v)).sum();
        assert_eq!(varint_slice_len(&cases), Some(expected));
    }
}
