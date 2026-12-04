//! Slice-wide varint length measurement.
//!
//! The chunked varint encoder in
//! [`Vec::encode`](crate::features::impl_alloc) writes batches of elements straight into the
//! destination's spare capacity, sized from [`Encode::__VARINT_MAX_SIZE`](crate::enc::Encode)
//! rather than from a measurement. This module provides the *exact* counterpart: the true wire
//! size of a whole slice of primitive integers.
//!
//! It is what the debug-build cross-check in that encoder compares its chunked output against,
//! so a chunking bug shows up as a failed assertion instead of as silently different bytes. The
//! per-value [`VarintLen`](crate::varint::batch::VarintLen) implementations are also what the
//! `__VARINT_MAX_SIZE` constants in `enc::impls` are kept consistent with.

use super::SINGLE_BYTE_MAX;

/// Exact wire size of the varint encoding of a single unsigned value.
///
/// Mirrors the branch structure of `varint_encode_u64`/`varint_encode_usize`: values up to
/// [`SINGLE_BYTE_MAX`] take one byte, everything else is prefixed with one of the
/// `U16_BYTE`/`U32_BYTE`/`U64_BYTE` discriminants followed by 2/4/8 payload bytes.
#[inline(always)]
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

/// A type whose varint encoding can be measured in bulk.
///
/// Only implemented for the primitive integer types; every other type falls back to the
/// element-wise encoding path.
pub(crate) trait VarintLen: Copy {
    /// Largest number of bytes a single value of this type can encode to.
    const MAX: usize;

    /// Wire size of the varint encoding of `value`.
    fn varint_len(value: Self) -> usize;
}

/// Zig-zag mapping used by the signed varint encoders.
#[inline(always)]
const fn zigzag_i16(value: i16) -> u16 {
    ((value << 1) ^ (value >> 15)) as u16
}

#[inline(always)]
const fn zigzag_i32(value: i32) -> u32 {
    ((value << 1) ^ (value >> 31)) as u32
}

#[inline(always)]
const fn zigzag_i64(value: i64) -> u64 {
    ((value << 1) ^ (value >> 63)) as u64
}

#[inline(always)]
const fn zigzag_isize(value: isize) -> usize {
    ((value << 1) ^ (value >> (usize::BITS - 1))) as usize
}

impl VarintLen for u8 {
    const MAX: usize = 1;

    #[inline(always)]
    fn varint_len(value: Self) -> usize {
        unsigned_varint_len(u64::from(value))
    }
}

impl VarintLen for i8 {
    const MAX: usize = 1;

    #[inline(always)]
    fn varint_len(value: Self) -> usize {
        unsigned_varint_len(u64::from(zigzag_i16(i16::from(value))))
    }
}

impl VarintLen for u16 {
    const MAX: usize = 3;

    #[inline(always)]
    fn varint_len(value: Self) -> usize {
        unsigned_varint_len(u64::from(value))
    }
}

impl VarintLen for i16 {
    const MAX: usize = 3;

    #[inline(always)]
    fn varint_len(value: Self) -> usize {
        unsigned_varint_len(u64::from(zigzag_i16(value)))
    }
}

impl VarintLen for u32 {
    const MAX: usize = 5;

    #[inline(always)]
    fn varint_len(value: Self) -> usize {
        unsigned_varint_len(u64::from(value))
    }
}

impl VarintLen for i32 {
    const MAX: usize = 5;

    #[inline(always)]
    fn varint_len(value: Self) -> usize {
        unsigned_varint_len(u64::from(zigzag_i32(value)))
    }
}

impl VarintLen for u64 {
    const MAX: usize = 9;

    #[inline(always)]
    fn varint_len(value: Self) -> usize {
        unsigned_varint_len(value)
    }
}

impl VarintLen for i64 {
    const MAX: usize = 9;

    #[inline(always)]
    fn varint_len(value: Self) -> usize {
        unsigned_varint_len(zigzag_i64(value))
    }
}

impl VarintLen for usize {
    const MAX: usize = 9;

    #[inline(always)]
    fn varint_len(value: Self) -> usize {
        unsigned_varint_len(value as u64)
    }
}

impl VarintLen for isize {
    const MAX: usize = 9;

    #[inline(always)]
    fn varint_len(value: Self) -> usize {
        unsigned_varint_len(zigzag_isize(value) as u64)
    }
}

/// Exact total varint wire size of every element of `slice`.
///
/// Returns `None` when the total cannot be represented as a `usize`, in which case callers must
/// fall back to the element-wise path (which reports the overflow as an error instead).
///
/// The guard on `slice.len()` proves that the running sum below cannot overflow, so the loop
/// itself stays branch-free.
#[inline(always)]
pub(crate) fn varint_slice_len<T: VarintLen>(slice: &[T]) -> Option<usize> {
    // `slice.len() <= usize::MAX / T::MAX` implies `slice.len() * T::MAX <= usize::MAX`,
    // and every element contributes at most `T::MAX` bytes.
    if slice.len() > usize::MAX / T::MAX {
        return None;
    }
    let mut total = 0usize;
    for value in slice {
        total += T::varint_len(*value);
    }
    Some(total)
}

#[cfg(test)]
mod tests {
    use alloc::vec;
    use alloc::vec::Vec;

    use super::unsigned_varint_len;
    use super::VarintLen;
    use super::varint_slice_len;
    use crate::config::Endianness;
    use crate::enc::write::SliceWriter;
    use crate::varint::varint_encode_i16;
    use crate::varint::varint_encode_i32;
    use crate::varint::varint_encode_i64;
    use crate::varint::varint_encode_isize;
    use crate::varint::varint_encode_u16;
    use crate::varint::varint_encode_u32;
    use crate::varint::varint_encode_u64;
    use crate::varint::varint_encode_usize;

    /// The bulk measurement must agree with what the element-wise encoder actually writes.
    fn check_unsigned(slice: &[u64]) {
        let predicted =
            varint_slice_len(slice).expect("test slices are far too short to overflow");
        let mut buffer = [0u8; 8192];
        let mut writer = SliceWriter::new(&mut buffer);
        let mut actual = 0usize;
        for &value in slice {
            let before = writer.bytes_written();
            varint_encode_u64(&mut writer, Endianness::Little, value).unwrap();
            actual += writer.bytes_written() - before;
        }
        assert_eq!(predicted, actual, "measured {predicted} bytes, encoder wrote {actual}");
    }

    /// A spread of values covering every width boundary, plus a pseudo-random tail.
    fn boundary_values() -> Vec<u64> {
        let mut cases = vec![
            0,
            1,
            super::super::SINGLE_BYTE_MAX as u64,
            super::super::SINGLE_BYTE_MAX as u64 + 1,
            255,
            256,
            u16::MAX as u64,
            u16::MAX as u64 + 1,
            u32::MAX as u64,
            u32::MAX as u64 + 1,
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
        assert_eq!(unsigned_varint_len(u16::MAX as u64), 3);
        assert_eq!(unsigned_varint_len(u16::MAX as u64 + 1), 5);
        assert_eq!(unsigned_varint_len(u32::MAX as u64), 5);
        assert_eq!(unsigned_varint_len(u32::MAX as u64 + 1), 9);
        assert_eq!(unsigned_varint_len(u64::MAX), 9);
    }

    #[test]
    fn measured_lengths_match_the_encoder() {
        let cases = boundary_values();
        check_unsigned(&cases);

        // Slices made mostly of one width.
        for &max in &[250u64, 300, 70_000, 5_000_000_000] {
            let slice: Vec<u64> = cases.iter().map(|&v| v % (max + 1)).collect();
            check_unsigned(&slice);
        }

        // Degenerate slices.
        check_unsigned(&[]);
        check_unsigned(&[0]);
        check_unsigned(&[u64::MAX]);
    }

    #[test]
    fn per_type_max_bounds_the_measurement() {
        // `__VARINT_MAX_SIZE`-style bound: no value may encode past its type's `MAX`.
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

        for value in [0u64, 250, 251, u16::MAX as u64, u16::MAX as u64 + 1, u64::MAX] {
            assert!(unsigned_varint_len(value) <= <u64 as VarintLen>::MAX);
        }
    }

    #[test]
    fn signed_lengths_match_the_signed_encoders() {
        let values: [i64; 9] = [
            0,
            1,
            -1,
            127,
            -128,
            i16::MAX as i64,
            i16::MIN as i64,
            i32::MAX as i64,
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
    }

    #[test]
    fn narrow_signed_lengths_match_the_encoders() {
        let mut buffer = [0u8; 64];
        for value in [0i16, 1, -1, 250, 251, -256, i16::MAX, i16::MIN] {
            let mut writer = SliceWriter::new(&mut buffer);
            varint_encode_i16(&mut writer, Endianness::Little, value).unwrap();
            assert_eq!(<i16 as VarintLen>::varint_len(value), writer.bytes_written());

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
            assert_eq!(<i32 as VarintLen>::varint_len(value), writer.bytes_written());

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
            assert_eq!(<usize as VarintLen>::varint_len(value), writer.bytes_written());
        }
    }

    #[test]
    fn slice_measurement_is_the_sum_of_per_value_lengths() {
        let cases = boundary_values();
        let expected: usize = cases.iter().map(|&v| unsigned_varint_len(v)).sum();
        assert_eq!(varint_slice_len(&cases), Some(expected));
    }
}
