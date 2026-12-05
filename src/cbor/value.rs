//! Dynamic CBOR data model (`CborValue`) per RFC 8949.
#![allow(unsafe_code)]

use crate::alloc::boxed::Box;
use crate::alloc::string::String;
use crate::alloc::vec::Vec;
use crate::config::CborDeterministicMode;
use crate::config::Config;
use crate::config::InternalFormatConfig;
use crate::de::Decode;
use crate::de::Decoder;
use crate::de::read::Reader;
use crate::enc::Encode;
use crate::enc::Encoder;
use crate::enc::write::Writer;
use crate::error::DecodeError;
use crate::error::EncodeError;

const MAX_DEPTH: usize = 128;

/// A dynamically typed CBOR data item (RFC 8949).
#[derive(Debug, Clone, PartialEq)]
pub enum CborValue {
    /// Major type 0: unsigned integer `0..=u64::MAX`.
    Unsigned(u64),
    /// Major type 1: negative integer `-1 - n` (covering `-1..=-2^64`).
    Negative(u64),
    /// Major type 2: byte string.
    Bytes(Vec<u8>),
    /// Major type 3: UTF-8 text string.
    Text(String),
    /// Major type 4: array of CBOR data items.
    Array(Vec<Self>),
    /// Major type 5: map of `(key, value)` pairs.
    Map(Vec<(Self, Self)>),
    /// Major type 6: semantic tag wrapping a data item.
    Tag(u64, Box<Self>),
    /// Major type 7, simple values 20 (`false`) and 21 (`true`).
    Bool(bool),
    /// Major type 7, simple value 22 (`null`).
    Null,
    /// Major type 7, simple value 23 (`undefined`).
    Undefined,
    /// Major type 7, other simple value (`0..=19` or `32..=255`).
    Simple(u8),
    /// Major type 7, IEEE 754 floating-point value (f16, f32, or f64).
    Float(f64),
}

impl CborValue {
    /// Converts a signed 64-bit integer to `CborValue`.
    #[must_use]
    pub const fn from_i64(val: i64) -> Self {
        if val >= 0 {
            Self::Unsigned(val as u64)
        } else {
            Self::Negative((-1 - val) as u64)
        }
    }

    /// Returns this value as an `i128` if it is `Unsigned` or `Negative`.
    #[must_use]
    pub const fn as_i128(&self) -> Option<i128> {
        match *self {
            | Self::Unsigned(v) => Some(v as i128),
            | Self::Negative(v) => Some(-1 - (v as i128)),
            | _ => None,
        }
    }

    /// Returns this value as an `i64` if it is `Unsigned` or `Negative` and fits in `i64`.
    #[must_use]
    pub fn as_i64(&self) -> Option<i64> {
        self.as_i128().and_then(|v| i64::try_from(v).ok())
    }

    /// Returns this value as a `u64` if it is `Unsigned`.
    #[must_use]
    pub const fn as_u64(&self) -> Option<u64> {
        match *self {
            | Self::Unsigned(v) => Some(v),
            | _ => None,
        }
    }

    /// Returns this value as a byte slice if it is `Bytes`.
    #[must_use]
    pub const fn as_bytes(&self) -> Option<&[u8]> {
        match self {
            | Self::Bytes(b) => Some(b.as_slice()),
            | _ => None,
        }
    }

    /// Returns this value as a string slice if it is `Text`.
    #[must_use]
    pub const fn as_str(&self) -> Option<&str> {
        match self {
            | Self::Text(s) => Some(s.as_str()),
            | _ => None,
        }
    }

    /// Returns this value as a slice if it is `Array`.
    #[must_use]
    pub const fn as_array(&self) -> Option<&[Self]> {
        match self {
            | Self::Array(a) => Some(a.as_slice()),
            | _ => None,
        }
    }

    /// Returns this value as a slice of pairs if it is `Map`.
    #[must_use]
    pub const fn as_map(&self) -> Option<&[(Self, Self)]> {
        match self {
            | Self::Map(m) => Some(m.as_slice()),
            | _ => None,
        }
    }

    fn encode_with_depth<E: Encoder>(
        &self,
        encoder: &mut E,
        depth: usize,
    ) -> Result<(), EncodeError> {
        if depth > MAX_DEPTH {
            return crate::error::cold_encode_error_other("CBOR nesting depth exceeded");
        }
        match self {
            | Self::Unsigned(v) => crate::enc::cbor::encode_u64::<_, E::C>(encoder.writer(), *v),
            | Self::Negative(v) => crate::enc::cbor::encode_header(encoder.writer(), 1, *v),
            | Self::Bytes(b) => {
                crate::enc::cbor::encode_byte_slice::<_, E::C>(encoder.writer(), b.as_slice())
            },
            | Self::Text(s) => {
                crate::enc::cbor::encode_str::<_, E::C>(encoder.writer(), s.as_str())
            },
            | Self::Array(arr) => {
                crate::enc::cbor::encode_slice_len::<_, E::C>(encoder.writer(), arr.len())?;
                for item in arr {
                    item.encode_with_depth(encoder, depth + 1)?;
                }
                Ok(())
            },
            | Self::Map(entries) => {
                let det = <E::C as InternalFormatConfig>::CBOR_OPTIONS.deterministic_mode;
                crate::enc::cbor::encode_map_len::<_, E::C>(encoder.writer(), entries.len())?;
                if det == CborDeterministicMode::None {
                    for (k, v) in entries {
                        k.encode_with_depth(encoder, depth + 1)?;
                        v.encode_with_depth(encoder, depth + 1)?;
                    }
                } else {
                    let mut buf = Vec::new();
                    let mut encoded_keys = Vec::with_capacity(entries.len());
                    for (k, v) in entries {
                        let start = buf.len();
                        let mut key_enc =
                            crate::enc::EncoderImpl::<_, E::C>::new(&mut buf, *encoder.config());
                        k.encode_with_depth(&mut key_enc, depth + 1)?;
                        encoded_keys.push((start..buf.len(), v));
                    }
                    encoded_keys.sort_unstable_by(|(a, _), (b, _)| {
                        let sa = &buf[a.clone()];
                        let sb = &buf[b.clone()];
                        match det {
                            | CborDeterministicMode::LengthFirst => {
                                sa.len().cmp(&sb.len()).then(sa.cmp(sb))
                            },
                            | _ => sa.cmp(sb),
                        }
                    });
                    for (range, v) in encoded_keys {
                        encoder.writer().write(&buf[range])?;
                        v.encode_with_depth(encoder, depth + 1)?;
                    }
                }
                Ok(())
            },
            | Self::Tag(tag, inner) => {
                crate::enc::cbor::encode_header(encoder.writer(), 6, *tag)?;
                inner.encode_with_depth(encoder, depth + 1)
            },
            | Self::Bool(b) => crate::enc::cbor::encode_bool::<_, E::C>(encoder.writer(), *b),
            | Self::Null => encoder.writer().write_u8(0xF6),
            | Self::Undefined => encoder.writer().write_u8(0xF7),
            | Self::Simple(s) => {
                if *s < 24 {
                    encoder.writer().write_u8(0xE0 | *s)
                } else if *s >= 32 {
                    encoder.writer().write(&[0xF8, *s])
                } else {
                    crate::error::cold_encode_error_other("invalid CBOR simple value (24..=31)")
                }
            },
            | Self::Float(f) => crate::enc::cbor::encode_f64::<_, E::C>(encoder.writer(), *f),
        }
    }

    fn decode_bytes<D: Decoder>(
        decoder: &mut D,
        val: u64,
        indefinite: bool,
    ) -> Result<Vec<u8>, DecodeError> {
        if indefinite {
            let mut out = Vec::<u8>::new();
            while decoder.reader().peek_u8() != Some(0xFF) {
                let chunk_len =
                    crate::de::cbor::decode_byte_slice_len::<_, D::C>(decoder.reader())?;
                if chunk_len == usize::MAX {
                    return crate::error::cold_decode_error_invalid_cbor_info(31);
                }
                decoder.claim_bytes_read(chunk_len)?;
                let start = out.len();
                out.reserve(chunk_len);
                unsafe {
                    let ptr = out.as_mut_ptr().add(start).cast();
                    let slice = core::slice::from_raw_parts_mut(ptr, chunk_len);
                    crate::de::read::read_uninit(decoder.reader(), slice)?;
                    out.set_len(start + chunk_len);
                }
            }
            decoder.reader().read_u8()?;
            Ok(out)
        } else {
            let len: usize = val.try_into().map_err(|_| {
                crate::error::cold_decode_error_outside_usize_range::<usize>(val).unwrap_err()
            })?;
            decoder.claim_bytes_read(len)?;
            let mut out = Vec::with_capacity(len);
            crate::de::read::read_uninit(decoder.reader(), &mut out.spare_capacity_mut()[..len])?;
            unsafe {
                out.set_len(len);
            }
            Ok(out)
        }
    }

    fn decode_text<D: Decoder>(
        decoder: &mut D,
        val: u64,
        indefinite: bool,
    ) -> Result<String, DecodeError> {
        if indefinite {
            let mut out = Vec::<u8>::new();
            while decoder.reader().peek_u8() != Some(0xFF) {
                let chunk_len = crate::de::cbor::decode_str_len::<_, D::C>(decoder.reader())?;
                if chunk_len == usize::MAX {
                    return crate::error::cold_decode_error_invalid_cbor_info(31);
                }
                decoder.claim_bytes_read(chunk_len)?;
                let start = out.len();
                out.reserve(chunk_len);
                unsafe {
                    let ptr = out.as_mut_ptr().add(start).cast();
                    let slice = core::slice::from_raw_parts_mut(ptr, chunk_len);
                    crate::de::read::read_uninit(decoder.reader(), slice)?;
                    out.set_len(start + chunk_len);
                }
                if let Err(e) = core::str::from_utf8(&out[start..]) {
                    return crate::error::cold_decode_error_utf8(e);
                }
            }
            decoder.reader().read_u8()?;
            String::from_utf8(out).map_err(|e| {
                crate::error::cold_decode_error_utf8::<()>(e.utf8_error()).unwrap_err()
            })
        } else {
            let bytes = Self::decode_bytes(decoder, val, false)?;
            String::from_utf8(bytes).map_err(|e| {
                crate::error::cold_decode_error_utf8::<()>(e.utf8_error()).unwrap_err()
            })
        }
    }

    fn decode_array<D: Decoder>(
        decoder: &mut D,
        val: u64,
        indefinite: bool,
        depth: usize,
    ) -> Result<Vec<Self>, DecodeError> {
        if indefinite {
            let mut arr = Vec::new();
            while decoder.reader().peek_u8() != Some(0xFF) {
                arr.push(Self::decode_with_depth(decoder, depth + 1)?);
            }
            decoder.reader().read_u8()?;
            Ok(arr)
        } else {
            let len: usize = val.try_into().map_err(|_| {
                crate::error::cold_decode_error_outside_usize_range::<usize>(val).unwrap_err()
            })?;
            decoder.claim_container_read::<Self>(len)?;
            let mut arr = Vec::with_capacity(len);
            for _ in 0..len {
                decoder.unclaim_bytes_read(core::mem::size_of::<Self>());
                arr.push(Self::decode_with_depth(decoder, depth + 1)?);
            }
            Ok(arr)
        }
    }

    fn decode_map<D: Decoder>(
        decoder: &mut D,
        val: u64,
        indefinite: bool,
        depth: usize,
    ) -> Result<Vec<(Self, Self)>, DecodeError> {
        if indefinite {
            let mut map = Vec::new();
            while decoder.reader().peek_u8() != Some(0xFF) {
                let k = Self::decode_with_depth(decoder, depth + 1)?;
                let v = Self::decode_with_depth(decoder, depth + 1)?;
                map.push((k, v));
            }
            decoder.reader().read_u8()?;
            return Ok(map);
        }
        let len: usize = val.try_into().map_err(|_| {
            crate::error::cold_decode_error_outside_usize_range::<usize>(val).unwrap_err()
        })?;
        decoder.claim_container_read::<(Self, Self)>(len)?;
        let mut map = Vec::with_capacity(len);
        let det = <D::C as InternalFormatConfig>::CBOR_OPTIONS.deterministic_mode;
        let mut prev_key_bytes: Option<Vec<u8>> = None;
        for _ in 0..len {
            decoder.unclaim_bytes_read(core::mem::size_of::<(Self, Self)>());
            let k = Self::decode_with_depth(decoder, depth + 1)?;
            if det != CborDeterministicMode::None {
                let mut cur_bytes = Vec::new();
                let mut enc =
                    crate::enc::EncoderImpl::<_, D::C>::new(&mut cur_bytes, *decoder.config());
                k.encode_with_depth(&mut enc, depth + 1).map_err(|_| {
                    crate::error::cold_decode_error_other::<()>("key re-encode failed").unwrap_err()
                })?;
                if let Some(prev) = &prev_key_bytes {
                    let ord = match det {
                        | CborDeterministicMode::LengthFirst => {
                            prev.len().cmp(&cur_bytes.len()).then(prev.cmp(&cur_bytes))
                        },
                        | _ => prev.cmp(&cur_bytes),
                    };
                    if ord == core::cmp::Ordering::Equal {
                        return crate::error::cold_decode_error_duplicate_map_key();
                    }
                    if ord == core::cmp::Ordering::Greater {
                        return crate::error::cold_decode_error_other(
                            "non-canonical CBOR map key order",
                        );
                    }
                }
                prev_key_bytes = Some(cur_bytes);
            }
            let v = Self::decode_with_depth(decoder, depth + 1)?;
            map.push((k, v));
        }
        Ok(map)
    }

    fn decode_major7<D: Decoder>(
        decoder: &mut D,
        val: u64,
        indefinite: bool,
    ) -> Result<Self, DecodeError> {
        if indefinite {
            return crate::error::cold_decode_error_invalid_cbor_info(31);
        }
        let opts = <D::C as InternalFormatConfig>::CBOR_OPTIONS;
        let det = opts.deterministic_mode != CborDeterministicMode::None;
        match val {
            | 0..=19 => Ok(Self::Simple(val as u8)),
            | 20 => Ok(Self::Bool(false)),
            | 21 => Ok(Self::Bool(true)),
            | 22 => Ok(Self::Null),
            | 23 => Ok(Self::Undefined),
            | 24 => {
                let s = decoder.reader().read_u8()?;
                if s < 32 {
                    return crate::error::cold_decode_error_invalid_cbor_info(24);
                }
                Ok(Self::Simple(s))
            },
            | 25 => {
                let bits = u16::from_be(decoder.reader().read_u16()?);
                let v = f64::from(crate::de::cbor::f16_to_f32(bits));
                if det {
                    if opts.canonical_nan && v.is_nan() && bits != 0x7E00 {
                        return crate::error::cold_decode_error_invalid_cbor_info(25);
                    }
                    if opts.normalize_neg_zero && bits == 0x8000 {
                        return crate::error::cold_decode_error_invalid_cbor_info(25);
                    }
                }
                Ok(Self::Float(v))
            },
            | 26 => {
                let f = f32::from_bits(u32::from_be(decoder.reader().read_u32()?));
                if det {
                    if opts.canonical_nan && f.is_nan() {
                        return crate::error::cold_decode_error_invalid_cbor_info(26);
                    }
                    if opts.preferred_float && crate::enc::cbor::f32_to_f16(f).is_some() {
                        return crate::error::cold_decode_error_invalid_cbor_info(26);
                    }
                    if opts.normalize_neg_zero && f == 0.0 && f.is_sign_negative() {
                        return crate::error::cold_decode_error_invalid_cbor_info(26);
                    }
                }
                Ok(Self::Float(f64::from(f)))
            },
            | 27 => {
                let v = f64::from_bits(u64::from_be(decoder.reader().read_u64()?));
                if det {
                    if opts.canonical_nan && v.is_nan() {
                        return crate::error::cold_decode_error_invalid_cbor_info(27);
                    }
                    if opts.preferred_float && crate::enc::cbor::f64_to_f32(v).is_some() {
                        return crate::error::cold_decode_error_invalid_cbor_info(27);
                    }
                    if opts.normalize_neg_zero && v == 0.0 && v.is_sign_negative() {
                        return crate::error::cold_decode_error_invalid_cbor_info(27);
                    }
                }
                Ok(Self::Float(v))
            },
            | _ => crate::error::cold_decode_error_invalid_cbor_info(val as u8),
        }
    }

    fn decode_with_depth<D: Decoder>(
        decoder: &mut D,
        depth: usize,
    ) -> Result<Self, DecodeError> {
        if depth > MAX_DEPTH {
            return crate::error::cold_decode_error_other("CBOR nesting depth exceeded");
        }
        decoder.claim_bytes_read(1)?;
        let (major, val, indefinite) = crate::de::cbor::decode_header::<_, D::C>(decoder.reader())?;

        match major {
            | 0 => Ok(Self::Unsigned(val)),
            | 1 => Ok(Self::Negative(val)),
            | 2 => Ok(Self::Bytes(Self::decode_bytes(decoder, val, indefinite)?)),
            | 3 => Ok(Self::Text(Self::decode_text(decoder, val, indefinite)?)),
            | 4 => {
                Ok(Self::Array(Self::decode_array(
                    decoder, val, indefinite, depth,
                )?))
            },
            | 5 => {
                Ok(Self::Map(Self::decode_map(
                    decoder, val, indefinite, depth,
                )?))
            },
            | 6 => {
                Ok(Self::Tag(
                    val,
                    Box::new(Self::decode_with_depth(decoder, depth + 1)?),
                ))
            },
            | 7 => Self::decode_major7(decoder, val, indefinite),
            | _ => crate::error::cold_decode_error_invalid_cbor_info(major),
        }
    }
}

// Recursive CBOR AST (`Array`/`Map`/`Bytes`/`Text`); wire size is unbounded, so static size metadata stays `None`.
impl Encode for CborValue {
    #[inline]
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        self.encode_with_depth(encoder, 0)
    }
}

impl<Context> Decode<Context> for CborValue {
    #[inline]
    fn decode<D: Decoder<Context = Context>>(decoder: &mut D) -> Result<Self, DecodeError> {
        Self::decode_with_depth(decoder, 0)
    }
}

/// Encode a `CborValue` to a `Vec<u8>` using the given `Config`.
///
/// # Errors
///
/// Returns `EncodeError` if encoding fails.
pub fn encode_cbor_value<C: Config>(
    val: &CborValue,
    config: C,
) -> Result<Vec<u8>, EncodeError>
where
    for<'a> C::Mode: crate::config::InternalFingerprintGuard<&'a CborValue, C>,
{
    crate::encode_to_vec(val, config)
}

/// Decode a `CborValue` from `bytes` using the given `Config`.
///
/// # Errors
///
/// Returns `DecodeError` if decoding fails.
pub fn decode_cbor_value<C: Config>(
    bytes: &[u8],
    config: C,
) -> Result<(CborValue, usize), DecodeError>
where
    C::Mode: crate::config::InternalFingerprintGuard<CborValue, C>,
{
    crate::decode_from_slice(bytes, config)
}
