//! CBOR (RFC 8949) decoding implementation.
#![allow(clippy::extra_unused_type_parameters)]
#![allow(clippy::redundant_pub_crate)]
#![allow(unsafe_code)]
#![allow(clippy::cast_ptr_alignment)]
#![allow(clippy::cast_possible_wrap)]

use crate::config::CborDeterministicMode;
use crate::config::CborOptions;
use crate::config::Config;
use crate::de::read::Reader;
use crate::error::DecodeError;
use crate::error::cold_decode_error_invalid_boolean_value;
use crate::error::cold_decode_error_invalid_cbor_info;
use crate::error::cold_decode_error_outside_isize_range;
use crate::error::cold_decode_error_outside_usize_range;
use crate::error::cold_decode_error_unexpected_end;

#[inline(always)]
fn check_arg_minimal(
    info: u8,
    val: u64,
    opts: CborOptions,
) -> Result<(), DecodeError> {
    if opts.deterministic_mode != CborDeterministicMode::None {
        let non_minimal = match info {
            | 24 => val < 24,
            | 25 => val <= 0xFF,
            | 26 => val <= 0xFFFF,
            | 27 => val <= 0xFFFF_FFFF,
            | _ => false,
        };
        if non_minimal {
            return cold_decode_error_invalid_cbor_info(info);
        }
    }
    Ok(())
}

#[inline(always)]
fn decode_after_first_opts<R: Reader>(
    reader: &mut R,
    first: u8,
    opts: CborOptions,
) -> Result<(u8, u64, bool), DecodeError> {
    let major = first >> 5;
    let info = first & 0x1F;

    if info < 24 {
        Ok((major, u64::from(info), false))
    } else if crate::utils::is_likely!(info < 28) {
        if major == 7 {
            return Ok((major, u64::from(info), false));
        }
        let val = match info {
            | 24 => u64::from(reader.read_u8()?),
            | 25 => u64::from(u16::from_be(reader.read_u16()?)),
            | 26 => u64::from(u32::from_be(reader.read_u32()?)),
            | 27 => u64::from_be(reader.read_u64()?),
            | _ => unsafe { core::hint::unreachable_unchecked() },
        };
        check_arg_minimal(info, val, opts)?;
        Ok((major, val, false))
    } else if info == 31 {
        if !opts.allow_indefinite || major == 0 || major == 1 || major == 6 {
            return cold_decode_error_invalid_cbor_info(info);
        }
        Ok((major, 0, true))
    } else {
        cold_decode_error_invalid_cbor_info(info)
    }
}

/// Decodes a CBOR header (major type + value/argument + indefinite flag) using `C::CBOR_OPTIONS`.
///
/// # Errors
///
/// Returns `DecodeError` if the encoding fails.
#[inline(always)]
pub(crate) fn decode_header<R: Reader, C: Config>(
    reader: &mut R
) -> Result<(u8, u64, bool), DecodeError> {
    decode_header_opts(reader, C::CBOR_OPTIONS)
}

/// Decodes a CBOR header (major type + value/argument + indefinite flag) with explicit options.
///
/// # Errors
///
/// Returns `DecodeError` if the encoding fails.
#[inline(always)]
pub(crate) fn decode_header_opts<R: Reader>(
    reader: &mut R,
    opts: CborOptions,
) -> Result<(u8, u64, bool), DecodeError> {
    let first = reader.read_u8()?;
    let info = first & 0x1F;
    if crate::utils::is_likely!(info < 24) {
        return Ok((first >> 5, u64::from(info), false));
    }
    decode_after_first_opts(reader, first, opts)
}

/// Decode a `u8` value from CBOR.
///
/// # Errors
///
/// Returns `DecodeError` if the encoding fails.
#[inline(always)]
pub(crate) fn decode_u8<R: Reader, C: Config>(reader: &mut R) -> Result<u8, DecodeError> {
    let first = reader.read_u8()?;
    if crate::utils::is_likely!(first < 24) {
        return Ok(first);
    }
    if crate::utils::is_likely!(first == 24) {
        let val = reader.read_u8()?;
        if C::CBOR_OPTIONS.deterministic_mode == CborDeterministicMode::None || val >= 24 {
            return Ok(val);
        }
        return cold_decode_error_invalid_cbor_info(24);
    }
    decode_u8_after_first_cold::<R, C>(reader, first)
}

#[inline(never)]
#[cold]
fn decode_u8_after_first_cold<R: Reader, C: Config>(
    reader: &mut R,
    first: u8,
) -> Result<u8, DecodeError> {
    let (major, val, indefinite) = decode_after_first_opts(reader, first, C::CBOR_OPTIONS)?;
    if major != 0 || indefinite {
        return cold_decode_error_unexpected_end(0);
    }
    val.try_into()
        .map_err(|_| cold_decode_error_outside_usize_range::<u8>(val).unwrap_err())
}

/// Decode a `u16` value from CBOR.
///
/// # Errors
///
/// Returns `DecodeError` if the encoding fails.
#[inline(always)]
pub(crate) fn decode_u16<R: Reader, C: Config>(reader: &mut R) -> Result<u16, DecodeError> {
    let first = reader.read_u8()?;
    if crate::utils::is_likely!(first < 24) {
        return Ok(u16::from(first));
    }
    decode_u16_after_first::<R, C>(reader, first)
}

#[inline(always)]
fn decode_u16_after_first<R: Reader, C: Config>(
    reader: &mut R,
    first: u8,
) -> Result<u16, DecodeError> {
    let det = C::CBOR_OPTIONS.deterministic_mode != CborDeterministicMode::None;
    match first {
        | 24 => {
            let val = reader.read_u8()?;
            if det && val < 24 {
                return cold_decode_error_invalid_cbor_info(24);
            }
            Ok(u16::from(val))
        },
        | 25 => {
            let val = u16::from_be(reader.read_u16()?);
            if det && val <= 0xFF {
                return cold_decode_error_invalid_cbor_info(25);
            }
            Ok(val)
        },
        | _ => decode_u16_after_first_cold::<R, C>(reader, first),
    }
}

#[inline(never)]
#[cold]
fn decode_u16_after_first_cold<R: Reader, C: Config>(
    reader: &mut R,
    first: u8,
) -> Result<u16, DecodeError> {
    let (major, val, indefinite) = decode_after_first_opts(reader, first, C::CBOR_OPTIONS)?;
    if major != 0 || indefinite {
        return cold_decode_error_unexpected_end(0);
    }
    val.try_into()
        .map_err(|_| cold_decode_error_outside_usize_range::<u16>(val).unwrap_err())
}

/// Decode a `u32` value from CBOR.
///
/// # Errors
///
/// Returns `DecodeError` if the encoding fails.
#[inline(always)]
pub(crate) fn decode_u32<R: Reader, C: Config>(reader: &mut R) -> Result<u32, DecodeError> {
    let first = reader.read_u8()?;
    if crate::utils::is_likely!(first < 24) {
        return Ok(u32::from(first));
    }
    decode_u32_after_first::<R, C>(reader, first)
}

#[inline(always)]
fn decode_u32_after_first<R: Reader, C: Config>(
    reader: &mut R,
    first: u8,
) -> Result<u32, DecodeError> {
    let det = C::CBOR_OPTIONS.deterministic_mode != CborDeterministicMode::None;
    match first {
        | 24 => {
            let val = reader.read_u8()?;
            if det && val < 24 {
                return cold_decode_error_invalid_cbor_info(24);
            }
            Ok(u32::from(val))
        },
        | 25 => {
            let val = u16::from_be(reader.read_u16()?);
            if det && val <= 0xFF {
                return cold_decode_error_invalid_cbor_info(25);
            }
            Ok(u32::from(val))
        },
        | 26 => {
            let val = u32::from_be(reader.read_u32()?);
            if det && val <= 0xFFFF {
                return cold_decode_error_invalid_cbor_info(26);
            }
            Ok(val)
        },
        | _ => decode_u32_after_first_cold::<R, C>(reader, first),
    }
}

#[inline(never)]
#[cold]
fn decode_u32_after_first_cold<R: Reader, C: Config>(
    reader: &mut R,
    first: u8,
) -> Result<u32, DecodeError> {
    let (major, val, indefinite) = decode_after_first_opts(reader, first, C::CBOR_OPTIONS)?;
    if major != 0 || indefinite {
        return cold_decode_error_unexpected_end(0);
    }
    val.try_into()
        .map_err(|_| cold_decode_error_outside_usize_range::<u32>(val).unwrap_err())
}

/// Decode a `u64` value from CBOR.
///
/// # Errors
///
/// Returns `DecodeError` if the encoding fails.
#[inline(always)]
pub(crate) fn decode_u64<R: Reader, C: Config>(reader: &mut R) -> Result<u64, DecodeError> {
    let first = reader.read_u8()?;
    if crate::utils::is_likely!(first < 24) {
        return Ok(u64::from(first));
    }
    decode_u64_after_first::<R, C>(reader, first)
}

#[inline(always)]
fn decode_u64_after_first<R: Reader, C: Config>(
    reader: &mut R,
    first: u8,
) -> Result<u64, DecodeError> {
    let det = C::CBOR_OPTIONS.deterministic_mode != CborDeterministicMode::None;
    match first {
        | 24 => {
            let val = reader.read_u8()?;
            if det && val < 24 {
                return cold_decode_error_invalid_cbor_info(24);
            }
            Ok(u64::from(val))
        },
        | 25 => {
            let val = u16::from_be(reader.read_u16()?);
            if det && val <= 0xFF {
                return cold_decode_error_invalid_cbor_info(25);
            }
            Ok(u64::from(val))
        },
        | 26 => {
            let val = u32::from_be(reader.read_u32()?);
            if det && val <= 0xFFFF {
                return cold_decode_error_invalid_cbor_info(26);
            }
            Ok(u64::from(val))
        },
        | 27 => {
            let val = u64::from_be(reader.read_u64()?);
            if det && val <= 0xFFFF_FFFF {
                return cold_decode_error_invalid_cbor_info(27);
            }
            Ok(val)
        },
        | _ => cold_decode_error_unexpected_end(0),
    }
}

/// Decode a `u128` value from CBOR.
///
/// # Errors
///
/// Returns `DecodeError` if the encoding fails.
#[inline(always)]
pub(crate) fn decode_u128<R: Reader, C: Config>(reader: &mut R) -> Result<u128, DecodeError> {
    let first = reader.read_u8()?;
    if crate::utils::is_likely!(first < 24) {
        return Ok(u128::from(first));
    }
    if first <= 27 {
        return decode_u64_after_first::<R, C>(reader, first).map(u128::from);
    }
    decode_u128_after_first_cold::<R, C>(reader, first)
}

#[inline(never)]
#[cold]
fn decode_u128_after_first_cold<R: Reader, C: Config>(
    reader: &mut R,
    first: u8,
) -> Result<u128, DecodeError> {
    let (major, val, indefinite) = decode_after_first_opts(reader, first, C::CBOR_OPTIONS)?;
    match major {
        | 0 if !indefinite => Ok(u128::from(val)),
        | 6 if !indefinite => {
            if val != 2 {
                return cold_decode_error_unexpected_end(0);
            }
            decode_bignum_bytes::<R, C>(reader)
        },
        | _ => cold_decode_error_unexpected_end(0),
    }
}

/// Decode an i8 value from CBOR.
///
/// # Errors
///
/// Returns `DecodeError` if the encoding fails.
#[inline(always)]
pub(crate) fn decode_i8<R: Reader, C: Config>(reader: &mut R) -> Result<i8, DecodeError> {
    let first = reader.read_u8()?;
    if crate::utils::is_likely!(first < 24) {
        return Ok(first as i8);
    }
    if crate::utils::is_likely!((0x20..0x20 + 24).contains(&first)) {
        return Ok((-1 - i64::from(first - 0x20)) as i8);
    }
    decode_i8_after_first_cold::<R, C>(reader, first)
}

#[inline(never)]
#[cold]
fn decode_i8_after_first_cold<R: Reader, C: Config>(
    reader: &mut R,
    first: u8,
) -> Result<i8, DecodeError> {
    let (major, val, indefinite) = decode_after_first_opts(reader, first, C::CBOR_OPTIONS)?;
    if indefinite {
        return cold_decode_error_unexpected_end(0);
    }
    match major {
        | 0 => {
            val.try_into()
                .map_err(|_| cold_decode_error_outside_isize_range::<i8>(val as i64).unwrap_err())
        },
        | 1 => {
            let res = -1 - (val as i64);
            res.try_into()
                .map_err(|_| cold_decode_error_outside_isize_range::<i8>(res).unwrap_err())
        },
        | _ => cold_decode_error_unexpected_end(0),
    }
}

/// Decode an i16 value from CBOR.
///
/// # Errors
///
/// Returns `DecodeError` if the encoding fails.
#[inline(always)]
pub(crate) fn decode_i16<R: Reader, C: Config>(reader: &mut R) -> Result<i16, DecodeError> {
    let first = reader.read_u8()?;
    if crate::utils::is_likely!(first < 24) {
        return Ok(i16::from(first));
    }
    if crate::utils::is_likely!((0x20..0x20 + 24).contains(&first)) {
        return Ok(-1 - i16::from(first - 0x20));
    }
    decode_i16_after_first::<R, C>(reader, first)
}

#[inline(always)]
fn decode_i16_after_first<R: Reader, C: Config>(
    reader: &mut R,
    first: u8,
) -> Result<i16, DecodeError> {
    let det = C::CBOR_OPTIONS.deterministic_mode != CborDeterministicMode::None;
    match first {
        | 24 => {
            let val = reader.read_u8()?;
            if det && val < 24 {
                return cold_decode_error_invalid_cbor_info(24);
            }
            Ok(i16::from(val))
        },
        | 25 => {
            let val = u16::from_be(reader.read_u16()?);
            if det && val <= 0xFF {
                return cold_decode_error_invalid_cbor_info(25);
            }
            i16::try_from(val).map_err(|_| {
                cold_decode_error_outside_isize_range::<i16>(i64::from(val)).unwrap_err()
            })
        },
        | 0x38 => {
            let val = reader.read_u8()?;
            if det && val < 24 {
                return cold_decode_error_invalid_cbor_info(24);
            }
            Ok(-1 - i16::from(val))
        },
        | 0x39 => {
            let val = u16::from_be(reader.read_u16()?);
            if det && val <= 0xFF {
                return cold_decode_error_invalid_cbor_info(25);
            }
            let res = -1 - i64::from(val);
            res.try_into()
                .map_err(|_| cold_decode_error_outside_isize_range::<i16>(res).unwrap_err())
        },
        | _ => decode_i16_after_first_cold::<R, C>(reader, first),
    }
}

#[inline(never)]
#[cold]
fn decode_i16_after_first_cold<R: Reader, C: Config>(
    reader: &mut R,
    first: u8,
) -> Result<i16, DecodeError> {
    let (major, val, indefinite) = decode_after_first_opts(reader, first, C::CBOR_OPTIONS)?;
    if indefinite {
        return cold_decode_error_unexpected_end(0);
    }
    match major {
        | 0 => {
            val.try_into()
                .map_err(|_| cold_decode_error_outside_isize_range::<i16>(val as i64).unwrap_err())
        },
        | 1 => {
            let res = -1 - (val as i64);
            res.try_into()
                .map_err(|_| cold_decode_error_outside_isize_range::<i16>(res).unwrap_err())
        },
        | _ => cold_decode_error_unexpected_end(0),
    }
}

/// Decode an i32 value from CBOR.
///
/// # Errors
///
/// Returns `DecodeError` if the encoding fails.
#[inline(always)]
pub(crate) fn decode_i32<R: Reader, C: Config>(reader: &mut R) -> Result<i32, DecodeError> {
    let first = reader.read_u8()?;
    if crate::utils::is_likely!(first < 24) {
        return Ok(i32::from(first));
    }
    if crate::utils::is_likely!((0x20..0x20 + 24).contains(&first)) {
        return Ok(-1 - i32::from(first - 0x20));
    }
    decode_i32_after_first::<R, C>(reader, first)
}

#[inline(always)]
fn decode_i32_after_first<R: Reader, C: Config>(
    reader: &mut R,
    first: u8,
) -> Result<i32, DecodeError> {
    let det = C::CBOR_OPTIONS.deterministic_mode != CborDeterministicMode::None;
    match first {
        | 24 => {
            let val = reader.read_u8()?;
            if det && val < 24 {
                return cold_decode_error_invalid_cbor_info(24);
            }
            Ok(i32::from(val))
        },
        | 25 => {
            let val = u16::from_be(reader.read_u16()?);
            if det && val <= 0xFF {
                return cold_decode_error_invalid_cbor_info(25);
            }
            Ok(i32::from(val))
        },
        | 26 => {
            let val = u32::from_be(reader.read_u32()?);
            if det && val <= 0xFFFF {
                return cold_decode_error_invalid_cbor_info(26);
            }
            i32::try_from(val).map_err(|_| {
                cold_decode_error_outside_isize_range::<i32>(i64::from(val)).unwrap_err()
            })
        },
        | 0x38 => {
            let val = reader.read_u8()?;
            if det && val < 24 {
                return cold_decode_error_invalid_cbor_info(24);
            }
            Ok(-1 - i32::from(val))
        },
        | 0x39 => {
            let val = u16::from_be(reader.read_u16()?);
            if det && val <= 0xFF {
                return cold_decode_error_invalid_cbor_info(25);
            }
            Ok((-1 - i64::from(val)) as i32)
        },
        | 0x3A => {
            let val = u32::from_be(reader.read_u32()?);
            if det && val <= 0xFFFF {
                return cold_decode_error_invalid_cbor_info(26);
            }
            let res = -1 - i64::from(val);
            res.try_into()
                .map_err(|_| cold_decode_error_outside_isize_range::<i32>(res).unwrap_err())
        },
        | _ => decode_i32_after_first_cold::<R, C>(reader, first),
    }
}

#[inline(never)]
#[cold]
fn decode_i32_after_first_cold<R: Reader, C: Config>(
    reader: &mut R,
    first: u8,
) -> Result<i32, DecodeError> {
    let (major, val, indefinite) = decode_after_first_opts(reader, first, C::CBOR_OPTIONS)?;
    if indefinite {
        return cold_decode_error_unexpected_end(0);
    }
    match major {
        | 0 => {
            val.try_into()
                .map_err(|_| cold_decode_error_outside_isize_range::<i32>(val as i64).unwrap_err())
        },
        | 1 => {
            let res = -1 - (val as i64);
            res.try_into()
                .map_err(|_| cold_decode_error_outside_isize_range::<i32>(res).unwrap_err())
        },
        | _ => cold_decode_error_unexpected_end(0),
    }
}

/// Decode an i64 value from CBOR.
///
/// # Errors
///
/// Returns `DecodeError` if the encoding fails.
#[inline(always)]
pub(crate) fn decode_i64<R: Reader, C: Config>(reader: &mut R) -> Result<i64, DecodeError> {
    let first = reader.read_u8()?;
    if crate::utils::is_likely!(first < 24) {
        return Ok(i64::from(first));
    }
    if crate::utils::is_likely!((0x20..0x20 + 24).contains(&first)) {
        return Ok(-1 - i64::from(first - 0x20));
    }
    decode_i64_after_first::<R, C>(reader, first)
}

#[inline(always)]
fn decode_i64_after_first<R: Reader, C: Config>(
    reader: &mut R,
    first: u8,
) -> Result<i64, DecodeError> {
    let det = C::CBOR_OPTIONS.deterministic_mode != CborDeterministicMode::None;
    match first {
        | 24 => {
            let val = reader.read_u8()?;
            if det && val < 24 {
                return cold_decode_error_invalid_cbor_info(24);
            }
            Ok(i64::from(val))
        },
        | 25 => {
            let val = u16::from_be(reader.read_u16()?);
            if det && val <= 0xFF {
                return cold_decode_error_invalid_cbor_info(25);
            }
            Ok(i64::from(val))
        },
        | 26 => {
            let val = u32::from_be(reader.read_u32()?);
            if det && val <= 0xFFFF {
                return cold_decode_error_invalid_cbor_info(26);
            }
            Ok(i64::from(val))
        },
        | 27 => {
            let val = u64::from_be(reader.read_u64()?);
            if det && val <= 0xFFFF_FFFF {
                return cold_decode_error_invalid_cbor_info(27);
            }
            i64::try_from(val)
                .map_err(|_| cold_decode_error_outside_isize_range::<i64>(val as i64).unwrap_err())
        },
        | 0x38 => {
            let val = reader.read_u8()?;
            if det && val < 24 {
                return cold_decode_error_invalid_cbor_info(24);
            }
            Ok(-1 - i64::from(val))
        },
        | 0x39 => {
            let val = u16::from_be(reader.read_u16()?);
            if det && val <= 0xFF {
                return cold_decode_error_invalid_cbor_info(25);
            }
            Ok(-1 - i64::from(val))
        },
        | 0x3A => {
            let val = u32::from_be(reader.read_u32()?);
            if det && val <= 0xFFFF {
                return cold_decode_error_invalid_cbor_info(26);
            }
            Ok(-1 - i64::from(val))
        },
        | 0x3B => {
            let val = u64::from_be(reader.read_u64()?);
            if det && val <= 0xFFFF_FFFF {
                return cold_decode_error_invalid_cbor_info(27);
            }
            if val > (i64::MIN.unsigned_abs() - 1) {
                return cold_decode_error_outside_isize_range(-1);
            }
            Ok(-1 - (val as i64))
        },
        | _ => cold_decode_error_unexpected_end(0),
    }
}

/// Decode an i128 value from CBOR.
///
/// # Errors
///
/// Returns `DecodeError` if the encoding fails.
#[inline(always)]
pub(crate) fn decode_i128<R: Reader, C: Config>(reader: &mut R) -> Result<i128, DecodeError> {
    if let Some(bytes) = reader.peek_read(1).filter(|b| !b.is_empty()) {
        let first = unsafe { *bytes.as_ptr() };
        if crate::utils::is_likely!(first < 24) {
            reader.consume(1);
            return Ok(i128::from(first));
        }
        if crate::utils::is_likely!((0x20..0x20 + 24).contains(&first)) {
            reader.consume(1);
            return Ok(-1 - i128::from(first - 0x20));
        }
    }
    if let Some(bytes) = reader.peek_read(9).filter(|b| b.len() >= 9) {
        let first = unsafe { *bytes.as_ptr() };
        let det = C::CBOR_OPTIONS.deterministic_mode != CborDeterministicMode::None;
        if crate::utils::is_unlikely!(first == 24) {
            let val = unsafe { *bytes.as_ptr().add(1) };
            if !det || val >= 24 {
                reader.consume(2);
                return Ok(i128::from(val));
            }
        }
        if crate::utils::is_unlikely!(first == 25) {
            let val = u16::from_be(unsafe { bytes.as_ptr().add(1).cast::<u16>().read_unaligned() });
            if !det || val > 0xFF {
                reader.consume(3);
                return Ok(i128::from(val));
            }
        }
        if crate::utils::is_unlikely!(first == 26) {
            let val = u32::from_be(unsafe { bytes.as_ptr().add(1).cast::<u32>().read_unaligned() });
            if !det || val > 0xFFFF {
                reader.consume(5);
                return Ok(i128::from(val));
            }
        }
        if crate::utils::is_likely!(first == 27) {
            let val = u64::from_be(unsafe { bytes.as_ptr().add(1).cast::<u64>().read_unaligned() });
            if !det || val > 0xFFFF_FFFF {
                reader.consume(9);
                return Ok(i128::from(val));
            }
        }
        if crate::utils::is_unlikely!(first == 0x38) {
            let val = unsafe { *bytes.as_ptr().add(1) };
            if !det || val >= 24 {
                reader.consume(2);
                return Ok(-1 - i128::from(val));
            }
        }
        if crate::utils::is_unlikely!(first == 0x39) {
            let val = u16::from_be(unsafe { bytes.as_ptr().add(1).cast::<u16>().read_unaligned() });
            if !det || val > 0xFF {
                reader.consume(3);
                return Ok(-1 - i128::from(val));
            }
        }
        if crate::utils::is_unlikely!(first == 0x3A) {
            let val = u32::from_be(unsafe { bytes.as_ptr().add(1).cast::<u32>().read_unaligned() });
            if !det || val > 0xFFFF {
                reader.consume(5);
                return Ok(-1 - i128::from(val));
            }
        }
        if crate::utils::is_likely!(first == 0x3B) {
            let val = u64::from_be(unsafe { bytes.as_ptr().add(1).cast::<u64>().read_unaligned() });
            if !det || val > 0xFFFF_FFFF {
                reader.consume(9);
                return Ok(-1 - i128::from(val));
            }
        }
    }
    decode_i128_cold::<R, C>(reader)
}

#[inline(never)]
#[cold]
fn decode_i128_cold<R: Reader, C: Config>(reader: &mut R) -> Result<i128, DecodeError> {
    let first = reader.read_u8()?;
    let (major, val, indefinite) = decode_after_first_opts(reader, first, C::CBOR_OPTIONS)?;
    if indefinite {
        return cold_decode_error_unexpected_end(0);
    }
    match major {
        | 0 => Ok(i128::from(val)),
        | 1 => Ok(-1 - i128::from(val)),
        | 6 => {
            match val {
                | 2 => {
                    let magnitude = decode_bignum_bytes::<R, C>(reader)?;
                    if magnitude > i128::MAX as u128 {
                        return cold_decode_error_outside_isize_range(-1);
                    }
                    Ok(magnitude as i128)
                },
                | 3 => {
                    let magnitude = decode_bignum_bytes::<R, C>(reader)?;
                    if magnitude > i128::MAX as u128 {
                        return cold_decode_error_outside_isize_range(-1);
                    }
                    Ok(-1 - (magnitude as i128))
                },
                | _ => cold_decode_error_unexpected_end(0),
            }
        },
        | _ => cold_decode_error_unexpected_end(0),
    }
}

/// Decode a CBOR byte string into a u128 (big-endian bignum).
///
/// # Errors
///
/// Returns `DecodeError` if the encoding fails.
#[inline(always)]
fn decode_bignum_bytes<R: Reader, C: Config>(reader: &mut R) -> Result<u128, DecodeError> {
    let (major, len, indefinite) = decode_header::<R, C>(reader)?;
    if major != 2 || indefinite {
        return cold_decode_error_unexpected_end(0);
    }
    if len > 16 {
        return cold_decode_error_outside_usize_range::<u128>(len);
    }
    let len = len as usize;
    let mut buf = [0u8; 16];
    reader.read(&mut buf[16 - len..])?;
    if C::CBOR_OPTIONS.deterministic_mode != CborDeterministicMode::None
        && (len <= 8 || buf[16 - len] == 0)
    {
        return cold_decode_error_invalid_cbor_info(2);
    }
    Ok(u128::from_be_bytes(buf))
}

/// Decode a `bool` value from CBOR.
///
/// # Errors
///
/// Returns `DecodeError` if the encoding fails.
#[inline(always)]
pub(crate) fn decode_bool<R: Reader, C: Config>(reader: &mut R) -> Result<bool, DecodeError> {
    let b = reader.read_u8()?;
    if crate::utils::is_likely!((b ^ 0xF4) <= 1) {
        Ok((b & 1) != 0)
    } else {
        cold_decode_error_invalid_boolean_value(b)
    }
}

/// Convert f16 bits to f32.
#[inline(always)]
pub(crate) fn f16_to_f32(bits: u16) -> f32 {
    let sign = u32::from(bits & 0x8000);
    let exp = u32::from((bits & 0x7C00) >> 10);
    let mat = u32::from(bits & 0x03FF);

    if exp == 0x1F {
        f32::from_bits((sign << 16) | (0xFF << 23) | (mat << 13))
    } else if exp == 0 {
        if mat == 0 {
            f32::from_bits(sign << 16)
        } else {
            // Subnormal f16 to normal f32
            let mut m = mat;
            let mut e = 0i32;
            while (m & 0x400) == 0 {
                m <<= 1;
                e -= 1;
            }
            e += 1;
            m &= !0x400;
            let f32_exp = (127 - 15 + e) as u32;
            f32::from_bits((sign << 16) | (f32_exp << 23) | (m << 13))
        }
    } else {
        f32::from_bits((sign << 16) | ((exp + 127 - 15) << 23) | (mat << 13))
    }
}

/// Decode an `f32` value from CBOR. Supports f16, f32, f64 per RFC preference.
///
/// # Errors
///
/// Returns `DecodeError` if the encoding fails.
#[inline(always)]
pub(crate) fn decode_f32<R: Reader, C: Config>(reader: &mut R) -> Result<f32, DecodeError> {
    let first = reader.read_u8()?;
    if C::CBOR_OPTIONS.deterministic_mode == CborDeterministicMode::None
        && crate::utils::is_likely!(first == 0xFA)
    {
        return Ok(f32::from_bits(u32::from_be(reader.read_u32()?)));
    }
    decode_f32_after_first_cold::<R, C>(reader, first)
}

#[inline(never)]
#[cold]
fn decode_f32_after_first_cold<R: Reader, C: Config>(
    reader: &mut R,
    first: u8,
) -> Result<f32, DecodeError> {
    let (major, info, indefinite) = decode_after_first_opts(reader, first, C::CBOR_OPTIONS)?;
    if major != 7 || indefinite {
        return cold_decode_error_unexpected_end(4);
    }
    let opts = C::CBOR_OPTIONS;
    let det = opts.deterministic_mode != CborDeterministicMode::None;
    match info {
        | 25 => {
            let bits = u16::from_be(reader.read_u16()?);
            let v = f16_to_f32(bits);
            if det {
                if opts.canonical_nan && v.is_nan() && bits != 0x7E00 {
                    return cold_decode_error_invalid_cbor_info(25);
                }
                if opts.normalize_neg_zero && bits == 0x8000 {
                    return cold_decode_error_invalid_cbor_info(25);
                }
            }
            Ok(v)
        },
        | 26 => {
            let v = f32::from_bits(u32::from_be(reader.read_u32()?));
            if det {
                if opts.canonical_nan && v.is_nan() {
                    return cold_decode_error_invalid_cbor_info(26);
                }
                if opts.preferred_float && crate::enc::cbor::f32_to_f16(v).is_some() {
                    return cold_decode_error_invalid_cbor_info(26);
                }
                if opts.normalize_neg_zero && v == 0.0 && v.is_sign_negative() {
                    return cold_decode_error_invalid_cbor_info(26);
                }
            }
            Ok(v)
        },
        | 27 => {
            let v = f64::from_bits(u64::from_be(reader.read_u64()?));
            if det {
                if opts.canonical_nan && v.is_nan() {
                    return cold_decode_error_invalid_cbor_info(27);
                }
                if opts.preferred_float && crate::enc::cbor::f64_to_f32(v).is_some() {
                    return cold_decode_error_invalid_cbor_info(27);
                }
                if opts.normalize_neg_zero && v == 0.0 && v.is_sign_negative() {
                    return cold_decode_error_invalid_cbor_info(27);
                }
            }
            Ok(v as f32)
        },
        | _ => cold_decode_error_unexpected_end(4),
    }
}

/// Decode an `f64` value from CBOR. Supports f16, f32, f64.
///
/// # Errors
///
/// Returns `DecodeError` if the encoding fails.
#[inline(always)]
pub(crate) fn decode_f64<R: Reader, C: Config>(reader: &mut R) -> Result<f64, DecodeError> {
    let first = reader.read_u8()?;
    if C::CBOR_OPTIONS.deterministic_mode == CborDeterministicMode::None
        && crate::utils::is_likely!(first == 0xFB)
    {
        return Ok(f64::from_bits(u64::from_be(reader.read_u64()?)));
    }
    decode_f64_after_first_cold::<R, C>(reader, first)
}

#[inline(never)]
#[cold]
fn decode_f64_after_first_cold<R: Reader, C: Config>(
    reader: &mut R,
    first: u8,
) -> Result<f64, DecodeError> {
    let (major, info, indefinite) = decode_after_first_opts(reader, first, C::CBOR_OPTIONS)?;
    if major != 7 || indefinite {
        return cold_decode_error_unexpected_end(8);
    }
    let opts = C::CBOR_OPTIONS;
    let det = opts.deterministic_mode != CborDeterministicMode::None;
    match info {
        | 25 => {
            let bits = u16::from_be(reader.read_u16()?);
            let v = f64::from(f16_to_f32(bits));
            if det {
                if opts.canonical_nan && v.is_nan() && bits != 0x7E00 {
                    return cold_decode_error_invalid_cbor_info(25);
                }
                if opts.normalize_neg_zero && bits == 0x8000 {
                    return cold_decode_error_invalid_cbor_info(25);
                }
            }
            Ok(v)
        },
        | 26 => {
            let f = f32::from_bits(u32::from_be(reader.read_u32()?));
            if det {
                if opts.canonical_nan && f.is_nan() {
                    return cold_decode_error_invalid_cbor_info(26);
                }
                if opts.preferred_float && crate::enc::cbor::f32_to_f16(f).is_some() {
                    return cold_decode_error_invalid_cbor_info(26);
                }
                if opts.normalize_neg_zero && f == 0.0 && f.is_sign_negative() {
                    return cold_decode_error_invalid_cbor_info(26);
                }
            }
            Ok(f64::from(f))
        },
        | 27 => {
            let v = f64::from_bits(u64::from_be(reader.read_u64()?));
            if det {
                if opts.canonical_nan && v.is_nan() {
                    return cold_decode_error_invalid_cbor_info(27);
                }
                if opts.preferred_float && crate::enc::cbor::f64_to_f32(v).is_some() {
                    return cold_decode_error_invalid_cbor_info(27);
                }
                if opts.normalize_neg_zero && v == 0.0 && v.is_sign_negative() {
                    return cold_decode_error_invalid_cbor_info(27);
                }
            }
            Ok(v)
        },
        | _ => cold_decode_error_unexpected_end(8),
    }
}

#[inline(always)]
fn decode_tagged_len<R: Reader, C: Config>(
    reader: &mut R,
    expected_major: u8,
) -> Result<usize, DecodeError> {
    let first = reader.read_u8()?;
    let tag: u8 = expected_major << 5;
    let diff = first.wrapping_sub(tag);
    if crate::utils::is_likely!(diff < 24) {
        return Ok(diff as usize);
    }
    decode_tagged_len_after_first::<R, C>(reader, expected_major, first)
}

#[inline(always)]
fn decode_tagged_len_after_first<R: Reader, C: Config>(
    reader: &mut R,
    expected_major: u8,
    first: u8,
) -> Result<usize, DecodeError> {
    let tag: u8 = expected_major << 5;
    let det = C::CBOR_OPTIONS.deterministic_mode != CborDeterministicMode::None;
    let diff = first.wrapping_sub(tag);
    match diff {
        | 24 => {
            let val = reader.read_u8()?;
            if det && val < 24 {
                return cold_decode_error_invalid_cbor_info(24);
            }
            Ok(val as usize)
        },
        | 25 => {
            let val = u16::from_be(reader.read_u16()?);
            if det && val <= 0xFF {
                return cold_decode_error_invalid_cbor_info(25);
            }
            Ok(val as usize)
        },
        | 26 => {
            let val = u32::from_be(reader.read_u32()?);
            if det && val <= 0xFFFF {
                return cold_decode_error_invalid_cbor_info(26);
            }
            Ok(val as usize)
        },
        | 27 => {
            let val = u64::from_be(reader.read_u64()?);
            if det && val <= 0xFFFF_FFFF {
                return cold_decode_error_invalid_cbor_info(27);
            }
            val.try_into()
                .map_err(|_| cold_decode_error_outside_usize_range::<usize>(val).unwrap_err())
        },
        | 31 if C::CBOR_OPTIONS.allow_indefinite => Ok(usize::MAX),
        | 31 => cold_decode_error_invalid_cbor_info(31),
        | _ => cold_decode_error_unexpected_end(0),
    }
}

/// Decodes the remainder of a CBOR struct header after reading the first byte when `expected_len < 24`.
///
/// # Errors
///
/// Returns `DecodeError` if the header is invalid or mismatched.
#[inline(never)]
#[cold]
pub(crate) fn decode_struct_header_after_first<R: Reader, C: Config>(
    reader: &mut R,
    first: u8,
    expected_len: usize,
) -> Result<(), DecodeError> {
    let actual_len = decode_tagged_len_after_first::<R, C>(reader, 4, first)?;
    if actual_len != expected_len && actual_len != usize::MAX {
        return crate::error::cold_decode_error_other("struct length mismatch");
    }
    Ok(())
}

/// Decode a slice length from CBOR.
///
/// # Errors
///
/// Returns `DecodeError` if the encoding fails.
#[inline(always)]
pub(crate) fn decode_slice_len<R: Reader, C: Config>(reader: &mut R) -> Result<usize, DecodeError> {
    decode_tagged_len::<R, C>(reader, 4)
}

/// Decode a map length from CBOR.
///
/// # Errors
///
/// Returns `DecodeError` if the encoding fails.
#[inline(always)]
pub(crate) fn decode_map_len<R: Reader, C: Config>(reader: &mut R) -> Result<usize, DecodeError> {
    decode_tagged_len::<R, C>(reader, 5)
}

/// Decode a byte slice length from CBOR (Major Type 2).
///
/// # Errors
///
/// Returns `DecodeError` if the encoding fails.
#[inline(always)]
pub(crate) fn decode_byte_slice_len<R: Reader, C: Config>(
    reader: &mut R
) -> Result<usize, DecodeError> {
    decode_tagged_len::<R, C>(reader, 2)
}

/// Decode a length that can be either a byte slice (Major Type 2) or an array (Major Type 4).
///
/// # Errors
///
/// Returns `DecodeError` if the encoding fails.
#[inline(always)]
pub(crate) fn decode_byte_slice_or_array_len<R: Reader, C: Config>(
    reader: &mut R
) -> Result<(u8, usize), DecodeError> {
    let first = reader.read_u8()?;
    let major = first >> 5;
    let info = first & 0x1F;
    if (major == 2 || major == 4) && crate::utils::is_likely!(info < 24) {
        return Ok((major, info as usize));
    }
    decode_byte_slice_or_array_len_after_first_cold::<R, C>(reader, first)
}

#[inline(never)]
#[cold]
fn decode_byte_slice_or_array_len_after_first_cold<R: Reader, C: Config>(
    reader: &mut R,
    first: u8,
) -> Result<(u8, usize), DecodeError> {
    let (major, val, indefinite) = decode_after_first_opts(reader, first, C::CBOR_OPTIONS)?;
    if major != 2 && major != 4 {
        return cold_decode_error_unexpected_end(0);
    }
    let len = if indefinite {
        usize::MAX
    } else {
        val.try_into()
            .map_err(|_| cold_decode_error_outside_usize_range::<usize>(val).unwrap_err())?
    };
    Ok((major, len))
}

/// Decode a string length from CBOR (Major Type 3).
///
/// # Errors
///
/// Returns `DecodeError` if the encoding fails.
#[inline(always)]
pub(crate) fn decode_str_len<R: Reader, C: Config>(reader: &mut R) -> Result<usize, DecodeError> {
    decode_tagged_len::<R, C>(reader, 3)
}
