#![allow(unsafe_code)]
#![allow(clippy::cast_ptr_alignment)]
use super::SINGLE_BYTE_MAX;
use super::U16_BYTE;
use super::U32_BYTE;
use super::U64_BYTE;
use super::U128_BYTE;
use crate::config::Endianness;
use crate::de::read::Reader;
use crate::error::DecodeError;
use crate::error::IntegerType;

#[cold]
#[inline(never)]
const fn invalid_varint_discriminant<T>(
    expected: IntegerType,
    found: IntegerType,
) -> Result<T, DecodeError> {
    crate::error::cold_decode_error_invalid_integer_type(expected, found)
}

#[inline(always)]
const fn from_endian_u16(
    endian: Endianness,
    val: u16,
) -> u16 {
    match endian {
        | Endianness::Little => u16::from_le(val),
        | Endianness::Big => u16::from_be(val),
    }
}

#[inline(always)]
const fn from_endian_u32(
    endian: Endianness,
    val: u32,
) -> u32 {
    match endian {
        | Endianness::Little => u32::from_le(val),
        | Endianness::Big => u32::from_be(val),
    }
}

#[inline(always)]
const fn from_endian_u64(
    endian: Endianness,
    val: u64,
) -> u64 {
    match endian {
        | Endianness::Little => u64::from_le(val),
        | Endianness::Big => u64::from_be(val),
    }
}

#[inline(always)]
pub fn varint_decode_u16<R: Reader>(
    read: &mut R,
    endian: Endianness,
) -> Result<u16, DecodeError> {
    let b = read.read_u8()?;
    if crate::utils::is_likely!(b <= SINGLE_BYTE_MAX) {
        return Ok(u16::from(b));
    }
    match b {
        | U16_BYTE => Ok(from_endian_u16(endian, read.read_u16()?)),
        | U32_BYTE => invalid_varint_discriminant(IntegerType::U16, IntegerType::U32),
        | U64_BYTE => invalid_varint_discriminant(IntegerType::U16, IntegerType::U64),
        | U128_BYTE => invalid_varint_discriminant(IntegerType::U16, IntegerType::U128),
        | _ => invalid_varint_discriminant(IntegerType::U16, IntegerType::Reserved),
    }
}

#[inline(always)]
pub fn varint_decode_u32<R: Reader>(
    read: &mut R,
    endian: Endianness,
) -> Result<u32, DecodeError> {
    let b = read.read_u8()?;
    if crate::utils::is_likely!(b <= SINGLE_BYTE_MAX) {
        return Ok(u32::from(b));
    }
    match b {
        | U16_BYTE => Ok(u32::from(from_endian_u16(endian, read.read_u16()?))),
        | U32_BYTE => Ok(from_endian_u32(endian, read.read_u32()?)),
        | U64_BYTE => invalid_varint_discriminant(IntegerType::U32, IntegerType::U64),
        | U128_BYTE => invalid_varint_discriminant(IntegerType::U32, IntegerType::U128),
        | _ => invalid_varint_discriminant(IntegerType::U32, IntegerType::Reserved),
    }
}

#[inline(always)]
pub fn varint_decode_u64<R: Reader>(
    read: &mut R,
    endian: Endianness,
) -> Result<u64, DecodeError> {
    let b = read.read_u8()?;
    if crate::utils::is_likely!(b <= SINGLE_BYTE_MAX) {
        return Ok(u64::from(b));
    }
    match b {
        | U16_BYTE => Ok(u64::from(from_endian_u16(endian, read.read_u16()?))),
        | U32_BYTE => Ok(u64::from(from_endian_u32(endian, read.read_u32()?))),
        | U64_BYTE => Ok(from_endian_u64(endian, read.read_u64()?)),
        | U128_BYTE => invalid_varint_discriminant(IntegerType::U64, IntegerType::U128),
        | _ => invalid_varint_discriminant(IntegerType::U64, IntegerType::Reserved),
    }
}

#[cfg(feature = "alloc")]
#[inline(always)]
pub fn varint_decode_usize<R: Reader>(
    read: &mut R,
    endian: Endianness,
) -> Result<usize, DecodeError> {
    let b = read.read_u8()?;
    if crate::utils::is_likely!(b <= SINGLE_BYTE_MAX) {
        return Ok(b as usize);
    }
    match b {
        | U16_BYTE => Ok(usize::from(from_endian_u16(endian, read.read_u16()?))),
        | U32_BYTE => {
            let val = from_endian_u32(endian, read.read_u32()?);
            usize::try_from(val).map_err(|_| {
                crate::error::cold_decode_error_outside_usize_range::<()>(u64::from(val))
                    .unwrap_err()
            })
        },
        | U64_BYTE => {
            let val = from_endian_u64(endian, read.read_u64()?);
            usize::try_from(val).map_err(|_| {
                crate::error::cold_decode_error_outside_usize_range::<()>(val).unwrap_err()
            })
        },
        | U128_BYTE => invalid_varint_discriminant(IntegerType::Usize, IntegerType::U128),
        | _ => invalid_varint_discriminant(IntegerType::Usize, IntegerType::Reserved),
    }
}

#[inline(always)]
pub fn varint_decode_u128<R: Reader>(
    read: &mut R,
    endian: Endianness,
) -> Result<u128, DecodeError> {
    let b = read.read_u8()?;
    if crate::utils::is_likely!(b <= SINGLE_BYTE_MAX) {
        return Ok(u128::from(b));
    }
    match b {
        | U16_BYTE => Ok(u128::from(from_endian_u16(endian, read.read_u16()?))),
        | U32_BYTE => Ok(u128::from(from_endian_u32(endian, read.read_u32()?))),
        | U64_BYTE => Ok(u128::from(from_endian_u64(endian, read.read_u64()?))),
        | U128_BYTE => {
            let val = read.read_u128()?;
            Ok(match endian {
                | Endianness::Little => u128::from_le(val),
                | Endianness::Big => u128::from_be(val),
            })
        },
        | _ => invalid_varint_discriminant(IntegerType::U128, IntegerType::Reserved),
    }
}

#[test]
fn test_decode_u16() {
    let cases: &[(&[u8], u16, u16)] = &[
        (&[0], 0, 0),
        (&[10], 10, 10),
        (&[U16_BYTE, 0, 10], 2560, 10),
    ];
    for &(slice, expected_le, expected_be) in cases {
        let mut reader = crate::de::read::SliceReader::new(slice);
        let found = varint_decode_u16(&mut reader, Endianness::Little).unwrap();
        assert_eq!(expected_le, found);

        let mut reader = crate::de::read::SliceReader::new(slice);
        let found = varint_decode_u16(&mut reader, Endianness::Big).unwrap();
        assert_eq!(expected_be, found);
    }

    let errors: &[(&[u8], DecodeError)] = &[
        (
            &[U32_BYTE],
            DecodeError::InvalidIntegerType {
                expected: IntegerType::U16,
                found: IntegerType::U32,
            },
        ),
        (
            &[U64_BYTE],
            DecodeError::InvalidIntegerType {
                expected: IntegerType::U16,
                found: IntegerType::U64,
            },
        ),
        (
            &[U128_BYTE],
            DecodeError::InvalidIntegerType {
                expected: IntegerType::U16,
                found: IntegerType::U128,
            },
        ),
        (&[U16_BYTE], DecodeError::UnexpectedEnd { additional: 2 }),
        (&[U16_BYTE, 0], DecodeError::UnexpectedEnd { additional: 1 }),
    ];

    for (slice, expected) in errors {
        let mut reader = crate::de::read::SliceReader::new(slice);
        let found = varint_decode_u16(&mut reader, Endianness::Little).unwrap_err();
        assert_eq!(std::format!("{expected:?}"), std::format!("{found:?}"));
    }
}

#[test]
fn test_decode_u32() {
    let cases: &[(&[u8], u32, u32)] = &[
        (&[0], 0, 0),
        (&[10], 10, 10),
        (&[U16_BYTE, 0, 10], 2560, 10),
        (&[U32_BYTE, 0, 0, 0, 10], 167_772_160, 10),
    ];
    for &(slice, expected_le, expected_be) in cases {
        let mut reader = crate::de::read::SliceReader::new(slice);
        let found = varint_decode_u32(&mut reader, Endianness::Little).unwrap();
        assert_eq!(expected_le, found);

        let mut reader = crate::de::read::SliceReader::new(slice);
        let found = varint_decode_u32(&mut reader, Endianness::Big).unwrap();
        assert_eq!(expected_be, found);
    }

    let errors: &[(&[u8], DecodeError)] = &[
        (
            &[U64_BYTE],
            DecodeError::InvalidIntegerType {
                expected: IntegerType::U32,
                found: IntegerType::U64,
            },
        ),
        (
            &[U128_BYTE],
            DecodeError::InvalidIntegerType {
                expected: IntegerType::U32,
                found: IntegerType::U128,
            },
        ),
        (&[U16_BYTE], DecodeError::UnexpectedEnd { additional: 2 }),
        (&[U16_BYTE, 0], DecodeError::UnexpectedEnd { additional: 1 }),
        (&[U32_BYTE], DecodeError::UnexpectedEnd { additional: 4 }),
        (&[U32_BYTE, 0], DecodeError::UnexpectedEnd { additional: 3 }),
        (
            &[U32_BYTE, 0, 0],
            DecodeError::UnexpectedEnd { additional: 2 },
        ),
        (
            &[U32_BYTE, 0, 0, 0],
            DecodeError::UnexpectedEnd { additional: 1 },
        ),
    ];

    for (slice, expected) in errors {
        let mut reader = crate::de::read::SliceReader::new(slice);
        let found = varint_decode_u32(&mut reader, Endianness::Little).unwrap_err();
        assert_eq!(std::format!("{expected:?}"), std::format!("{found:?}"));
    }
}

#[test]
fn test_decode_u64() {
    let cases: &[(&[u8], u64, u64)] = &[
        (&[0], 0, 0),
        (&[10], 10, 10),
        (&[U16_BYTE, 0, 10], 2560, 10),
        (&[U32_BYTE, 0, 0, 0, 10], 167_772_160, 10),
        (
            &[U64_BYTE, 0, 0, 0, 0, 0, 0, 0, 10],
            720_575_940_379_279_360,
            10,
        ),
    ];
    for &(slice, expected_le, expected_be) in cases {
        let mut reader = crate::de::read::SliceReader::new(slice);
        let found = varint_decode_u64(&mut reader, Endianness::Little).unwrap();
        assert_eq!(expected_le, found);

        let mut reader = crate::de::read::SliceReader::new(slice);
        let found = varint_decode_u64(&mut reader, Endianness::Big).unwrap();
        assert_eq!(expected_be, found);
    }

    let errors: &[(&[u8], DecodeError)] = &[
        (
            &[U128_BYTE],
            DecodeError::InvalidIntegerType {
                expected: IntegerType::U64,
                found: IntegerType::U128,
            },
        ),
        (&[U16_BYTE], DecodeError::UnexpectedEnd { additional: 2 }),
        (&[U16_BYTE, 0], DecodeError::UnexpectedEnd { additional: 1 }),
        (&[U32_BYTE], DecodeError::UnexpectedEnd { additional: 4 }),
        (&[U32_BYTE, 0], DecodeError::UnexpectedEnd { additional: 3 }),
        (
            &[U32_BYTE, 0, 0],
            DecodeError::UnexpectedEnd { additional: 2 },
        ),
        (
            &[U32_BYTE, 0, 0, 0],
            DecodeError::UnexpectedEnd { additional: 1 },
        ),
        (&[U64_BYTE], DecodeError::UnexpectedEnd { additional: 8 }),
        (&[U64_BYTE, 0], DecodeError::UnexpectedEnd { additional: 7 }),
        (
            &[U64_BYTE, 0, 0],
            DecodeError::UnexpectedEnd { additional: 6 },
        ),
        (
            &[U64_BYTE, 0, 0, 0],
            DecodeError::UnexpectedEnd { additional: 5 },
        ),
        (
            &[U64_BYTE, 0, 0, 0, 0],
            DecodeError::UnexpectedEnd { additional: 4 },
        ),
        (
            &[U64_BYTE, 0, 0, 0, 0, 0],
            DecodeError::UnexpectedEnd { additional: 3 },
        ),
        (
            &[U64_BYTE, 0, 0, 0, 0, 0, 0],
            DecodeError::UnexpectedEnd { additional: 2 },
        ),
        (
            &[U64_BYTE, 0, 0, 0, 0, 0, 0, 0],
            DecodeError::UnexpectedEnd { additional: 1 },
        ),
    ];

    for (slice, expected) in errors {
        let mut reader = crate::de::read::SliceReader::new(slice);
        let found = varint_decode_u64(&mut reader, Endianness::Little).unwrap_err();
        assert_eq!(std::format!("{expected:?}"), std::format!("{found:?}"));
    }
}

#[test]
#[allow(clippy::too_many_lines)]
fn test_decode_u128() {
    let cases: &[(&[u8], u128, u128)] = &[
        (&[0], 0, 0),
        (&[10], 10, 10),
        (&[U16_BYTE, 0, 10], 2560, 10),
        (&[U32_BYTE, 0, 0, 0, 10], 167_772_160, 10),
        (
            &[U64_BYTE, 0, 0, 0, 0, 0, 0, 0, 10],
            720_575_940_379_279_360,
            10,
        ),
        (
            &[U128_BYTE, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 10],
            13_292_279_957_849_158_729_038_070_602_803_445_760,
            10,
        ),
    ];
    for &(slice, expected_le, expected_be) in cases {
        let mut reader = crate::de::read::SliceReader::new(slice);
        let found = varint_decode_u128(&mut reader, Endianness::Little).unwrap();
        assert_eq!(expected_le, found);

        let mut reader = crate::de::read::SliceReader::new(slice);
        let found = varint_decode_u128(&mut reader, Endianness::Big).unwrap();
        assert_eq!(expected_be, found);
    }

    let errors: &[(&[u8], DecodeError)] = &[
        (&[U16_BYTE], DecodeError::UnexpectedEnd { additional: 2 }),
        (&[U16_BYTE, 0], DecodeError::UnexpectedEnd { additional: 1 }),
        (&[U32_BYTE], DecodeError::UnexpectedEnd { additional: 4 }),
        (&[U32_BYTE, 0], DecodeError::UnexpectedEnd { additional: 3 }),
        (
            &[U32_BYTE, 0, 0],
            DecodeError::UnexpectedEnd { additional: 2 },
        ),
        (
            &[U32_BYTE, 0, 0, 0],
            DecodeError::UnexpectedEnd { additional: 1 },
        ),
        (&[U64_BYTE], DecodeError::UnexpectedEnd { additional: 8 }),
        (&[U64_BYTE, 0], DecodeError::UnexpectedEnd { additional: 7 }),
        (
            &[U64_BYTE, 0, 0],
            DecodeError::UnexpectedEnd { additional: 6 },
        ),
        (
            &[U64_BYTE, 0, 0, 0],
            DecodeError::UnexpectedEnd { additional: 5 },
        ),
        (
            &[U64_BYTE, 0, 0, 0, 0],
            DecodeError::UnexpectedEnd { additional: 4 },
        ),
        (
            &[U64_BYTE, 0, 0, 0, 0, 0],
            DecodeError::UnexpectedEnd { additional: 3 },
        ),
        (
            &[U64_BYTE, 0, 0, 0, 0, 0, 0],
            DecodeError::UnexpectedEnd { additional: 2 },
        ),
        (
            &[U64_BYTE, 0, 0, 0, 0, 0, 0, 0],
            DecodeError::UnexpectedEnd { additional: 1 },
        ),
        (&[U128_BYTE], DecodeError::UnexpectedEnd { additional: 16 }),
        (
            &[U128_BYTE, 0],
            DecodeError::UnexpectedEnd { additional: 15 },
        ),
        (
            &[U128_BYTE, 0, 0],
            DecodeError::UnexpectedEnd { additional: 14 },
        ),
        (
            &[U128_BYTE, 0, 0, 0],
            DecodeError::UnexpectedEnd { additional: 13 },
        ),
        (
            &[U128_BYTE, 0, 0, 0, 0],
            DecodeError::UnexpectedEnd { additional: 12 },
        ),
        (
            &[U128_BYTE, 0, 0, 0, 0, 0],
            DecodeError::UnexpectedEnd { additional: 11 },
        ),
        (
            &[U128_BYTE, 0, 0, 0, 0, 0, 0],
            DecodeError::UnexpectedEnd { additional: 10 },
        ),
        (
            &[U128_BYTE, 0, 0, 0, 0, 0, 0, 0],
            DecodeError::UnexpectedEnd { additional: 9 },
        ),
        (
            &[U128_BYTE, 0, 0, 0, 0, 0, 0, 0, 0],
            DecodeError::UnexpectedEnd { additional: 8 },
        ),
        (
            &[U128_BYTE, 0, 0, 0, 0, 0, 0, 0, 0, 0],
            DecodeError::UnexpectedEnd { additional: 7 },
        ),
        (
            &[U128_BYTE, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
            DecodeError::UnexpectedEnd { additional: 6 },
        ),
        (
            &[U128_BYTE, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
            DecodeError::UnexpectedEnd { additional: 5 },
        ),
        (
            &[U128_BYTE, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
            DecodeError::UnexpectedEnd { additional: 4 },
        ),
        (
            &[U128_BYTE, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
            DecodeError::UnexpectedEnd { additional: 3 },
        ),
        (
            &[U128_BYTE, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
            DecodeError::UnexpectedEnd { additional: 2 },
        ),
        (
            &[U128_BYTE, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
            DecodeError::UnexpectedEnd { additional: 1 },
        ),
    ];

    for (slice, expected) in errors {
        let mut reader = crate::de::read::SliceReader::new(slice);
        let found = varint_decode_u128(&mut reader, Endianness::Little).unwrap_err();
        std::dbg!(slice);
        assert_eq!(std::format!("{expected:?}"), std::format!("{found:?}"));
    }
}
