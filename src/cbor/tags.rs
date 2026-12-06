//! Standard CBOR semantic tags (RFC 8949 §3.4 & RFC 9052 COSE tags).

use crate::config::Format;
use crate::config::InternalFormatConfig;
use crate::de::BorrowDecode;
use crate::de::BorrowDecoder;
use crate::de::Decode;
use crate::de::Decoder;
use crate::enc::Encode;
use crate::enc::Encoder;
use crate::error::DecodeError;
use crate::error::EncodeError;

/// Standard date/time string (RFC 3339).
pub const TAG_DATETIME_STRING: u64 = 0;
/// Epoch-based date/time (number of seconds since 1970-01-01T00:00Z).
pub const TAG_EPOCH_DATETIME: u64 = 1;
/// Positive bignum.
pub const TAG_POS_BIGNUM: u64 = 2;
/// Negative bignum.
pub const TAG_NEG_BIGNUM: u64 = 3;
/// Decimal fraction `[exponent, mantissa]`.
pub const TAG_DECIMAL_FRACTION: u64 = 4;
/// Bigfloat `[exponent, mantissa]`.
pub const TAG_BIGFLOAT: u64 = 5;
/// COSE single-recipient encrypted data object (`COSE_Encrypt0`, RFC 9052).
pub const TAG_COSE_ENCRYPT0: u64 = 16;
/// COSE MAC-authenticated data object without recipients (`COSE_Mac0`, RFC 9052).
pub const TAG_COSE_MAC0: u64 = 17;
/// COSE single-signer signed data object (`COSE_Sign1`, RFC 9052).
pub const TAG_COSE_SIGN1: u64 = 18;
/// Expected conversion to base64url encoding.
pub const TAG_EXPECTED_BASE64URL: u64 = 21;
/// Expected conversion to base64 encoding.
pub const TAG_EXPECTED_BASE64: u64 = 22;
/// Expected conversion to base16 encoding.
pub const TAG_EXPECTED_BASE16: u64 = 23;
/// Encoded CBOR data item (byte string containing a CBOR item, RFC 8949 §3.4.5.1).
pub const TAG_EMBEDDED_CBOR: u64 = 24;
/// URI (RFC 3986).
pub const TAG_URI: u64 = 32;
/// Base64url-encoded text string.
pub const TAG_BASE64URL: u64 = 33;
/// Base64-encoded text string.
pub const TAG_BASE64: u64 = 34;
/// MIME message (RFC 2045).
pub const TAG_MIME: u64 = 36;
/// COSE encrypted data object with recipients (`COSE_Encrypt`, RFC 9052).
pub const TAG_COSE_ENCRYPT: u64 = 96;
/// COSE MAC-authenticated data object with recipients (`COSE_Mac`, RFC 9052).
pub const TAG_COSE_MAC: u64 = 97;
/// COSE signed data object with multiple signers (`COSE_Sign`, RFC 9052).
pub const TAG_COSE_SIGN: u64 = 98;
/// Self-described CBOR tag (RFC 8949 §3.4.6: `0xD9 0xD9 0xF7`).
pub const TAG_SELF_DESCRIBED_CBOR: u64 = 55799;

#[inline(always)]
const fn is_cbor_format<C: InternalFormatConfig>() -> bool {
    matches!(C::FORMAT, Format::Cbor | Format::CborDeterministic)
}

/// A CBOR semantic tag (Major Type 6) wrapping a value `T`.
///
/// In CBOR format, encodes as Major Type 6 with `tag` followed by `value`.
/// In non-CBOR bincode formats, encodes `tag` (`u64`) followed by `value`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CborTag<T> {
    /// The CBOR tag number.
    pub tag: u64,
    /// The tagged data item.
    pub value: T,
}

#[cfg(feature = "fuzzing")]
impl<'a, T: arbitrary::Arbitrary<'a>> arbitrary::Arbitrary<'a> for CborTag<T> {
    fn arbitrary(u: &mut arbitrary::Unstructured<'a>) -> arbitrary::Result<Self> {
        Ok(Self {
            tag: u64::arbitrary(u)?,
            value: T::arbitrary(u)?,
        })
    }
}

impl<T> CborTag<T> {
    /// Creates a new `CborTag` wrapping `value` with `tag`.
    #[must_use]
    pub const fn new(
        tag: u64,
        value: T,
    ) -> Self {
        Self { tag, value }
    }
}

impl<T: Encode> Encode for CborTag<T> {
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> =
        crate::utils::add_fixed_size(Some(8), T::__FIXED_SIZE_BINCODE_FIXED);
    const __VARINT_MAX_SIZE: Option<usize> =
        crate::utils::add_fixed_size(Some(9), T::__VARINT_MAX_SIZE);

    #[inline(always)]
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        if is_cbor_format::<E::C>() {
            crate::enc::cbor::encode_header(encoder.writer(), 6, self.tag)?;
        } else {
            if let Some(res) = crate::enc::try_encode_fixed(
                encoder,
                Self::__FIXED_SIZE_BINCODE_FIXED,
                None,
                |encoder| {
                    self.tag.encode(encoder)?;
                    self.value.encode(encoder)
                },
            ) {
                return res;
            }
            if let Some(res) =
                crate::enc::try_encode_varint_bounded(encoder, Self::__VARINT_MAX_SIZE, |encoder| {
                    self.tag.encode(encoder)?;
                    self.value.encode(encoder)
                })
            {
                return res;
            }
            self.tag.encode(encoder)?;
        }
        self.value.encode(encoder)
    }
}

impl<Context, T: Decode<Context>> Decode<Context> for CborTag<T> {
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> =
        crate::utils::add_fixed_size(Some(8), T::__FIXED_SIZE_BINCODE_FIXED);

    #[inline(always)]
    fn decode<D: Decoder<Context = Context>>(decoder: &mut D) -> Result<Self, DecodeError> {
        let tag = if is_cbor_format::<D::C>() {
            decoder.claim_bytes_read(9)?;
            let (major, val, indefinite) =
                crate::de::cbor::decode_header::<_, D::C>(decoder.reader())?;
            if major != 6 || indefinite {
                return crate::error::cold_decode_error_invalid_cbor_info(major);
            }
            val
        } else {
            if let Some(res) = crate::de::try_decode_fixed(
                decoder,
                <Self as Decode<Context>>::__FIXED_SIZE_BINCODE_FIXED,
                None,
                |decoder| {
                    let tag = u64::decode(decoder)?;
                    let value = T::decode(decoder)?;
                    Ok(Self { tag, value })
                },
            ) {
                return res;
            }
            u64::decode(decoder)?
        };
        let value = T::decode(decoder)?;
        Ok(Self { tag, value })
    }
}

impl<'de, Context, T: BorrowDecode<'de, Context>> BorrowDecode<'de, Context> for CborTag<T> {
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> =
        crate::utils::add_fixed_size(Some(8), T::__FIXED_SIZE_BINCODE_FIXED);

    #[inline(always)]
    fn borrow_decode<D: BorrowDecoder<'de, Context = Context>>(
        decoder: &mut D
    ) -> Result<Self, DecodeError> {
        let tag = if is_cbor_format::<D::C>() {
            decoder.claim_bytes_read(9)?;
            let (major, val, indefinite) =
                crate::de::cbor::decode_header::<_, D::C>(decoder.reader())?;
            if major != 6 || indefinite {
                return crate::error::cold_decode_error_invalid_cbor_info(major);
            }
            val
        } else {
            if let Some(res) = crate::de::try_borrow_decode_fixed(
                decoder,
                <Self as BorrowDecode<'de, Context>>::__FIXED_SIZE_BINCODE_FIXED,
                None,
                |decoder| {
                    let tag = u64::decode(decoder)?;
                    let value = T::borrow_decode(decoder)?;
                    Ok(Self { tag, value })
                },
            ) {
                return res;
            }
            u64::decode(decoder)?
        };
        let value = T::borrow_decode(decoder)?;
        Ok(Self { tag, value })
    }
}

/// Wrapper for Self-Described CBOR (Tag 55799, RFC 8949 §3.4.6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SelfDescribedCbor<T>(pub T);

#[cfg(feature = "fuzzing")]
impl<'a, T: arbitrary::Arbitrary<'a>> arbitrary::Arbitrary<'a> for SelfDescribedCbor<T> {
    fn arbitrary(u: &mut arbitrary::Unstructured<'a>) -> arbitrary::Result<Self> {
        Ok(Self(T::arbitrary(u)?))
    }
}

impl<T: Encode> Encode for SelfDescribedCbor<T> {
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> = T::__FIXED_SIZE_BINCODE_FIXED;
    const __FIXED_SIZE_BINCODE_VARINT: Option<usize> = T::__FIXED_SIZE_BINCODE_VARINT;
    const __VARINT_MAX_SIZE: Option<usize> = T::__VARINT_MAX_SIZE;

    #[inline(always)]
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        if is_cbor_format::<E::C>() {
            crate::enc::cbor::encode_header(encoder.writer(), 6, TAG_SELF_DESCRIBED_CBOR)?;
        }
        self.0.encode(encoder)
    }
}

impl<Context, T: Decode<Context>> Decode<Context> for SelfDescribedCbor<T> {
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> = T::__FIXED_SIZE_BINCODE_FIXED;
    const __FIXED_SIZE_BINCODE_VARINT: Option<usize> = T::__FIXED_SIZE_BINCODE_VARINT;

    #[inline(always)]
    fn decode<D: Decoder<Context = Context>>(decoder: &mut D) -> Result<Self, DecodeError> {
        if is_cbor_format::<D::C>() {
            decoder.claim_bytes_read(3)?;
            let (major, val, indefinite) =
                crate::de::cbor::decode_header::<_, D::C>(decoder.reader())?;
            if major != 6 || indefinite || val != TAG_SELF_DESCRIBED_CBOR {
                return crate::error::cold_decode_error_invalid_cbor_info(major);
            }
        }
        Ok(Self(T::decode(decoder)?))
    }
}

impl<'de, Context, T: BorrowDecode<'de, Context>> BorrowDecode<'de, Context>
    for SelfDescribedCbor<T>
{
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> = T::__FIXED_SIZE_BINCODE_FIXED;
    const __FIXED_SIZE_BINCODE_VARINT: Option<usize> = T::__FIXED_SIZE_BINCODE_VARINT;

    #[inline(always)]
    fn borrow_decode<D: BorrowDecoder<'de, Context = Context>>(
        decoder: &mut D
    ) -> Result<Self, DecodeError> {
        if is_cbor_format::<D::C>() {
            decoder.claim_bytes_read(3)?;
            let (major, val, indefinite) =
                crate::de::cbor::decode_header::<_, D::C>(decoder.reader())?;
            if major != 6 || indefinite || val != TAG_SELF_DESCRIBED_CBOR {
                return crate::error::cold_decode_error_invalid_cbor_info(major);
            }
        }
        Ok(Self(T::borrow_decode(decoder)?))
    }
}

/// An embedded CBOR data item (Tag 24, RFC 8949 §3.4.5.1) containing raw CBOR bytes.
#[cfg(feature = "alloc")]
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EmbeddedCbor(pub crate::alloc::vec::Vec<u8>);

#[cfg(all(feature = "alloc", feature = "fuzzing"))]
impl<'a> arbitrary::Arbitrary<'a> for EmbeddedCbor {
    fn arbitrary(u: &mut arbitrary::Unstructured<'a>) -> arbitrary::Result<Self> {
        Ok(Self(crate::alloc::vec::Vec::<u8>::arbitrary(u)?))
    }
}

// Dynamically sized byte payload (`Vec<u8>`); wire size is unbounded and encoding delegates to `encode_byte_slice`.
#[cfg(feature = "alloc")]
impl Encode for EmbeddedCbor {
    #[inline]
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        if is_cbor_format::<E::C>() {
            crate::enc::cbor::encode_header(encoder.writer(), 6, TAG_EMBEDDED_CBOR)?;
        }
        encoder.encode_byte_slice(&self.0)
    }
}

#[cfg(feature = "alloc")]
impl<Context> Decode<Context> for EmbeddedCbor {
    #[inline]
    fn decode<D: Decoder<Context = Context>>(decoder: &mut D) -> Result<Self, DecodeError> {
        if is_cbor_format::<D::C>() {
            decoder.claim_bytes_read(2)?;
            let (major, val, indefinite) =
                crate::de::cbor::decode_header::<_, D::C>(decoder.reader())?;
            if major != 6 || indefinite || val != TAG_EMBEDDED_CBOR {
                return crate::error::cold_decode_error_invalid_cbor_info(major);
            }
        }
        Ok(Self(crate::alloc::vec::Vec::<u8>::decode(decoder)?))
    }
}

#[cfg(feature = "alloc")]
crate::impl_borrow_decode!(EmbeddedCbor);
