//! Fixed-size integer and float decoding with unaligned direct buffer access.
#![allow(unsafe_code)]
#![allow(clippy::cast_possible_wrap)]

use crate::config::Endianness;
use crate::de::read::Reader;
use crate::error::DecodeError;

#[inline(always)]
pub fn decode_u16<R: Reader>(
    read: &mut R,
    endian: Endianness,
) -> Result<u16, DecodeError> {
    let val = read.read_u16()?;
    Ok(match endian {
        | Endianness::Little => u16::from_le(val),
        | Endianness::Big => u16::from_be(val),
    })
}

#[inline(always)]
pub fn decode_u32<R: Reader>(
    read: &mut R,
    endian: Endianness,
) -> Result<u32, DecodeError> {
    let val = read.read_u32()?;
    Ok(match endian {
        | Endianness::Little => u32::from_le(val),
        | Endianness::Big => u32::from_be(val),
    })
}

#[inline(always)]
pub fn decode_u64<R: Reader>(
    read: &mut R,
    endian: Endianness,
) -> Result<u64, DecodeError> {
    let val = read.read_u64()?;
    Ok(match endian {
        | Endianness::Little => u64::from_le(val),
        | Endianness::Big => u64::from_be(val),
    })
}

#[inline(always)]
pub fn decode_u128<R: Reader>(
    read: &mut R,
    endian: Endianness,
) -> Result<u128, DecodeError> {
    let val = read.read_u128()?;
    Ok(match endian {
        | Endianness::Little => u128::from_le(val),
        | Endianness::Big => u128::from_be(val),
    })
}

#[inline(always)]
#[allow(dead_code)]
pub fn decode_usize<R: Reader>(
    read: &mut R,
    endian: Endianness,
) -> Result<usize, DecodeError> {
    let val = decode_u64(read, endian)?;
    val.try_into()
        .map_err(|_| crate::error::cold_decode_error_outside_usize_range::<()>(val).unwrap_err())
}

#[inline(always)]
pub fn decode_i16<R: Reader>(
    read: &mut R,
    endian: Endianness,
) -> Result<i16, DecodeError> {
    decode_u16(read, endian).map(|v| v as i16)
}

#[inline(always)]
pub fn decode_i32<R: Reader>(
    read: &mut R,
    endian: Endianness,
) -> Result<i32, DecodeError> {
    decode_u32(read, endian).map(|v| v as i32)
}

#[inline(always)]
pub fn decode_i64<R: Reader>(
    read: &mut R,
    endian: Endianness,
) -> Result<i64, DecodeError> {
    decode_u64(read, endian).map(|v| v as i64)
}

#[inline(always)]
pub fn decode_i128<R: Reader>(
    read: &mut R,
    endian: Endianness,
) -> Result<i128, DecodeError> {
    decode_u128(read, endian).map(|v| v as i128)
}

#[inline(always)]
#[allow(dead_code)]
pub fn decode_isize<R: Reader>(
    read: &mut R,
    endian: Endianness,
) -> Result<isize, DecodeError> {
    let val = decode_i64(read, endian)?;
    val.try_into()
        .map_err(|_| crate::error::cold_decode_error_outside_isize_range::<()>(val).unwrap_err())
}

#[inline(always)]
pub fn decode_f32<R: Reader>(
    read: &mut R,
    endian: Endianness,
) -> Result<f32, DecodeError> {
    let bits = decode_u32(read, endian)?;
    Ok(f32::from_bits(bits))
}

#[inline(always)]
pub fn decode_f64<R: Reader>(
    read: &mut R,
    endian: Endianness,
) -> Result<f64, DecodeError> {
    let bits = decode_u64(read, endian)?;
    Ok(f64::from_bits(bits))
}
