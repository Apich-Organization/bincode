//! COSE (CBOR Object Signing and Encryption) per RFC 9052 and RFC 9053.

use crate::alloc::string::String;
use crate::alloc::vec::Vec;
use crate::cbor::tags::TAG_COSE_ENCRYPT;
use crate::cbor::tags::TAG_COSE_ENCRYPT0;
use crate::cbor::tags::TAG_COSE_MAC;
use crate::cbor::tags::TAG_COSE_MAC0;
use crate::cbor::tags::TAG_COSE_SIGN;
use crate::cbor::tags::TAG_COSE_SIGN1;
use crate::cbor::value::CborValue;
use crate::config;
use crate::config::InternalFormatConfig;
use crate::de::Decode;
use crate::de::Decoder;
use crate::enc::Encode;
use crate::enc::Encoder;
use crate::error::DecodeError;
use crate::error::EncodeError;

/// COSE common header parameter labels (RFC 9052 §3.1).
pub const HEADER_ALG: i64 = 1;
/// Critical headers to be understood (`crit`, RFC 9052 §3.1).
pub const HEADER_CRIT: i64 = 2;
/// Content type (`content type`, RFC 9052 §3.1).
pub const HEADER_CONTENT_TYPE: i64 = 3;
/// Key identifier (`kid`, RFC 9052 §3.1).
pub const HEADER_KID: i64 = 4;
/// Full Initialization Vector (`IV`, RFC 9052 §3.1).
pub const HEADER_IV: i64 = 5;
/// Partial Initialization Vector (`Partial IV`, RFC 9052 §3.1).
pub const HEADER_PARTIAL_IV: i64 = 6;
/// Counter signature (`counter signature`, RFC 9052 §3.1).
pub const HEADER_COUNTER_SIGNATURE: i64 = 7;

/// COSE key common parameter labels (RFC 9052 §7.1).
pub const KEY_KTY: i64 = 1;
/// Key identifier (`kid`).
pub const KEY_KID: i64 = 2;
/// Algorithm (`alg`).
pub const KEY_ALG: i64 = 3;
/// Key operations (`key_ops`).
pub const KEY_KEY_OPS: i64 = 4;
/// Base Initialization Vector (`Base IV`).
pub const KEY_BASE_IV: i64 = 5;

/// A COSE map label (`int / tstr` per RFC 9052 §1.5).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum HeaderLabel {
    /// Integer label.
    Int(i64),
    /// Text string label.
    Text(String),
}

impl HeaderLabel {
    /// Converts this label to a [`CborValue`].
    #[must_use]
    pub fn to_cbor_value(&self) -> CborValue {
        match self {
            | Self::Int(i) => CborValue::from_i64(*i),
            | Self::Text(s) => CborValue::Text(s.clone()),
        }
    }

    /// Converts a [`CborValue`] to a `HeaderLabel` if it is an integer or text string.
    #[must_use]
    pub fn from_cbor_value(val: &CborValue) -> Option<Self> {
        match val {
            | CborValue::Unsigned(_) | CborValue::Negative(_) => val.as_i64().map(Self::Int),
            | CborValue::Text(s) => Some(Self::Text(s.clone())),
            | _ => None,
        }
    }
}

// COSE types (`HeaderLabel`, `HeaderMap`, `CoseSign1`, etc.) contain variable-length strings, maps,
// and byte payloads, so static Bincode fixed/varint-max wire sizes cannot be determined at compile time.
impl Encode for HeaderLabel {
    #[inline]
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        match self {
            | Self::Int(i) => i.encode(encoder),
            | Self::Text(s) => s.encode(encoder),
        }
    }
}

impl<Context> Decode<Context> for HeaderLabel {
    #[inline]
    fn decode<D: Decoder<Context = Context>>(decoder: &mut D) -> Result<Self, DecodeError> {
        let val = CborValue::decode(decoder)?;
        Self::from_cbor_value(&val).ok_or_else(|| {
            crate::error::cold_decode_error_other::<()>("invalid COSE label").unwrap_err()
        })
    }
}

/// A COSE header map (`header_map` per RFC 9052 §3).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HeaderMap {
    /// Ordered list of `(label, value)` pairs.
    pub entries: Vec<(HeaderLabel, CborValue)>,
}

impl HeaderMap {
    /// Creates an empty `HeaderMap`.
    #[must_use]
    pub const fn new() -> Self {
        Self { entries: Vec::new() }
    }

    /// Returns `true` if the map has no entries.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Inserts or replaces an entry for `label`.
    pub fn insert(
        &mut self,
        label: HeaderLabel,
        value: CborValue,
    ) {
        if let Some((_, existing)) = self.entries.iter_mut().find(|(k, _)| k == &label) {
            *existing = value;
        } else {
            self.entries.push((label, value));
        }
    }

    /// Inserts or replaces an integer-labeled entry.
    pub fn insert_int(
        &mut self,
        label: i64,
        value: CborValue,
    ) {
        self.insert(HeaderLabel::Int(label), value);
    }

    /// Looks up an entry by `label`.
    #[must_use]
    pub fn get(
        &self,
        label: &HeaderLabel,
    ) -> Option<&CborValue> {
        self.entries
            .iter()
            .find(|(k, _)| k == label)
            .map(|(_, v)| v)
    }

    /// Looks up an entry by integer label.
    #[must_use]
    pub fn get_int(
        &self,
        label: i64,
    ) -> Option<&CborValue> {
        self.get(&HeaderLabel::Int(label))
    }

    /// Sets the `alg` (label 1) header parameter.
    pub fn set_alg(
        &mut self,
        alg: i64,
    ) {
        self.insert_int(HEADER_ALG, CborValue::from_i64(alg));
    }

    /// Returns the `alg` (label 1) integer value if present.
    #[must_use]
    pub fn alg(&self) -> Option<i64> {
        self.get_int(HEADER_ALG).and_then(CborValue::as_i64)
    }

    /// Sets the `kid` (label 4) header parameter.
    pub fn set_kid(
        &mut self,
        kid: Vec<u8>,
    ) {
        self.insert_int(HEADER_KID, CborValue::Bytes(kid));
    }

    /// Returns the `kid` (label 4) byte slice if present.
    #[must_use]
    pub fn kid(&self) -> Option<&[u8]> {
        self.get_int(HEADER_KID).and_then(CborValue::as_bytes)
    }

    /// Sets the `IV` (label 5) header parameter.
    pub fn set_iv(
        &mut self,
        iv: Vec<u8>,
    ) {
        self.insert_int(HEADER_IV, CborValue::Bytes(iv));
    }

    /// Returns the `IV` (label 5) byte slice if present.
    #[must_use]
    pub fn iv(&self) -> Option<&[u8]> {
        self.get_int(HEADER_IV).and_then(CborValue::as_bytes)
    }
}

impl Encode for HeaderMap {
    #[inline]
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        let pairs: Vec<(CborValue, CborValue)> = self
            .entries
            .iter()
            .map(|(k, v)| (k.to_cbor_value(), v.clone()))
            .collect();
        CborValue::Map(pairs).encode(encoder)
    }
}

impl<Context> Decode<Context> for HeaderMap {
    #[inline]
    fn decode<D: Decoder<Context = Context>>(decoder: &mut D) -> Result<Self, DecodeError> {
        let val = CborValue::decode(decoder)?;
        let CborValue::Map(pairs) = val else {
            return crate::error::cold_decode_error_other("expected CBOR map for COSE HeaderMap");
        };
        let mut entries = Vec::with_capacity(pairs.len());
        for (k, v) in pairs {
            let label = HeaderLabel::from_cbor_value(&k).ok_or_else(|| {
                crate::error::cold_decode_error_other::<()>("invalid COSE HeaderLabel").unwrap_err()
            })?;
            entries.push((label, v));
        }
        Ok(Self { entries })
    }
}

/// Serialized COSE protected header (`bstr .cbor header_map` or empty `bstr`, RFC 9052 §3).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProtectedHeader {
    /// Raw CBOR-encoded header map bytes (empty `Vec` if no protected parameters).
    pub raw: Vec<u8>,
}

impl ProtectedHeader {
    /// Creates an empty protected header (`h''`).
    #[must_use]
    pub const fn empty() -> Self {
        Self { raw: Vec::new() }
    }

    /// Encodes a [`HeaderMap`] into a `ProtectedHeader` using Core Deterministic CBOR.
    ///
    /// Per RFC 9052 §3, an empty map encodes as an empty byte string (`h''`).
    ///
    /// # Errors
    ///
    /// Returns `EncodeError` if encoding fails.
    pub fn from_map(map: &HeaderMap) -> Result<Self, EncodeError> {
        if map.is_empty() {
            return Ok(Self::empty());
        }
        let raw = crate::encode_to_vec(map, config::standard().with_deterministic_cbor())?;
        Ok(Self { raw })
    }

    /// Decodes the protected header bytes back into a [`HeaderMap`].
    ///
    /// # Errors
    ///
    /// Returns `DecodeError` if the bytes are not a valid CBOR header map.
    pub fn to_map(&self) -> Result<HeaderMap, DecodeError> {
        if self.raw.is_empty() {
            return Ok(HeaderMap::new());
        }
        let (map, n): (HeaderMap, usize) =
            crate::decode_from_slice(&self.raw, config::standard().with_cbor_format())?;
        if n != self.raw.len() {
            return crate::error::cold_decode_error_other("trailing bytes in protected header");
        }
        Ok(map)
    }
}

impl Encode for ProtectedHeader {
    #[inline]
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        encoder.encode_byte_slice(&self.raw)
    }
}

impl<Context> Decode<Context> for ProtectedHeader {
    #[inline]
    fn decode<D: Decoder<Context = Context>>(decoder: &mut D) -> Result<Self, DecodeError> {
        Ok(Self {
            raw: Vec::<u8>::decode(decoder)?,
        })
    }
}

#[inline]
fn encode_opt_bytes<E: Encoder>(
    val: Option<&[u8]>,
    encoder: &mut E,
) -> Result<(), EncodeError> {
    if <E::C as InternalFormatConfig>::FORMAT == crate::config::Format::Cbor
        || <E::C as InternalFormatConfig>::FORMAT == crate::config::Format::CborDeterministic
    {
        match val {
            | Some(b) => encoder.encode_byte_slice(b),
            | None => CborValue::Null.encode(encoder),
        }
    } else {
        val.encode(encoder)
    }
}

#[inline]
fn decode_opt_bytes<D: Decoder>(decoder: &mut D) -> Result<Option<Vec<u8>>, DecodeError> {
    if <D::C as InternalFormatConfig>::FORMAT == crate::config::Format::Cbor
        || <D::C as InternalFormatConfig>::FORMAT == crate::config::Format::CborDeterministic
    {
        match CborValue::decode(decoder)? {
            | CborValue::Null => Ok(None),
            | CborValue::Bytes(b) => Ok(Some(b)),
            | _ => crate::error::cold_decode_error_other("expected bstr or null in COSE"),
        }
    } else {
        Option::<Vec<u8>>::decode(decoder)
    }
}

#[inline]
fn encode_cbor_tagged<T: Encode>(
    tag: u64,
    value: &T,
) -> Result<Vec<u8>, EncodeError> {
    let tagged = crate::cbor::CborTag::new(tag, value);
    crate::encode_to_vec(tagged, config::standard().with_cbor_format())
}

#[inline]
fn decode_cbor_tagged<T: Decode<()>>(
    expected_tag: u64,
    bytes: &[u8],
) -> Result<T, DecodeError> {
    let (tagged, n): (crate::cbor::CborTag<T>, usize) =
        crate::decode_from_slice(bytes, config::standard().with_cbor_format())?;
    if tagged.tag != expected_tag {
        return crate::error::cold_decode_error_other("unexpected COSE CBOR tag");
    }
    if n != bytes.len() {
        return crate::error::cold_decode_error_other("trailing bytes after COSE message");
    }
    Ok(tagged.value)
}

/// `COSE_Sign1` (RFC 9052 §4.2, CBOR Tag 18).
#[derive(Debug, Clone, PartialEq)]
pub struct CoseSign1 {
    /// Protected header parameters.
    pub protected: ProtectedHeader,
    /// Unprotected header parameters.
    pub unprotected: HeaderMap,
    /// Payload (`None` for detached payloads, encoded as CBOR `null`).
    pub payload: Option<Vec<u8>>,
    /// Digital signature bytes.
    pub signature: Vec<u8>,
}

impl CoseSign1 {
    /// Encodes as a tagged CBOR `COSE_Sign1` (Tag 18).
    ///
    /// # Errors
    ///
    /// Returns `EncodeError` if encoding fails.
    pub fn to_tagged_bytes(&self) -> Result<Vec<u8>, EncodeError> {
        encode_cbor_tagged(TAG_COSE_SIGN1, self)
    }

    /// Decodes a tagged CBOR `COSE_Sign1` (Tag 18).
    ///
    /// # Errors
    ///
    /// Returns `DecodeError` if decoding fails or tag != 18.
    pub fn from_tagged_bytes(bytes: &[u8]) -> Result<Self, DecodeError> {
        decode_cbor_tagged(TAG_COSE_SIGN1, bytes)
    }
}

impl Encode for CoseSign1 {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        encoder.encode_array_len(4)?;
        self.protected.encode(encoder)?;
        self.unprotected.encode(encoder)?;
        encode_opt_bytes(self.payload.as_deref(), encoder)?;
        encoder.encode_byte_slice(&self.signature)
    }
}

impl<Context> Decode<Context> for CoseSign1 {
    fn decode<D: Decoder<Context = Context>>(decoder: &mut D) -> Result<Self, DecodeError> {
        let len = decoder.decode_array_len()?;
        if len != 4 {
            return crate::error::cold_decode_error_array_length_mismatch(4, len);
        }
        let protected = ProtectedHeader::decode(decoder)?;
        let unprotected = HeaderMap::decode(decoder)?;
        let payload = decode_opt_bytes(decoder)?;
        let signature = Vec::<u8>::decode(decoder)?;
        Ok(Self {
            protected,
            unprotected,
            payload,
            signature,
        })
    }
}

/// A single signature entry inside `COSE_Sign` (RFC 9052 §4.1).
#[derive(Debug, Clone, PartialEq)]
pub struct CoseSignature {
    /// Protected signer header parameters.
    pub protected: ProtectedHeader,
    /// Unprotected signer header parameters.
    pub unprotected: HeaderMap,
    /// Signature bytes.
    pub signature: Vec<u8>,
}

impl Encode for CoseSignature {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        encoder.encode_array_len(3)?;
        self.protected.encode(encoder)?;
        self.unprotected.encode(encoder)?;
        encoder.encode_byte_slice(&self.signature)
    }
}

impl<Context> Decode<Context> for CoseSignature {
    fn decode<D: Decoder<Context = Context>>(decoder: &mut D) -> Result<Self, DecodeError> {
        let len = decoder.decode_array_len()?;
        if len != 3 {
            return crate::error::cold_decode_error_array_length_mismatch(3, len);
        }
        Ok(Self {
            protected: ProtectedHeader::decode(decoder)?,
            unprotected: HeaderMap::decode(decoder)?,
            signature: Vec::<u8>::decode(decoder)?,
        })
    }
}

/// `COSE_Sign` (RFC 9052 §4.1, CBOR Tag 98).
#[derive(Debug, Clone, PartialEq)]
pub struct CoseSign {
    /// Body protected header parameters.
    pub protected: ProtectedHeader,
    /// Body unprotected header parameters.
    pub unprotected: HeaderMap,
    /// Payload (`None` for detached payloads).
    pub payload: Option<Vec<u8>>,
    /// One or more signer structures.
    pub signatures: Vec<CoseSignature>,
}

impl CoseSign {
    /// Encodes as a tagged CBOR `COSE_Sign` (Tag 98).
    ///
    /// # Errors
    ///
    /// Returns `EncodeError` if encoding fails.
    pub fn to_tagged_bytes(&self) -> Result<Vec<u8>, EncodeError> {
        encode_cbor_tagged(TAG_COSE_SIGN, self)
    }

    /// Decodes a tagged CBOR `COSE_Sign` (Tag 98).
    ///
    /// # Errors
    ///
    /// Returns `DecodeError` if decoding fails or tag != 98.
    pub fn from_tagged_bytes(bytes: &[u8]) -> Result<Self, DecodeError> {
        decode_cbor_tagged(TAG_COSE_SIGN, bytes)
    }
}

impl Encode for CoseSign {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        encoder.encode_array_len(4)?;
        self.protected.encode(encoder)?;
        self.unprotected.encode(encoder)?;
        encode_opt_bytes(self.payload.as_deref(), encoder)?;
        self.signatures.encode(encoder)
    }
}

impl<Context> Decode<Context> for CoseSign {
    fn decode<D: Decoder<Context = Context>>(decoder: &mut D) -> Result<Self, DecodeError> {
        let len = decoder.decode_array_len()?;
        if len != 4 {
            return crate::error::cold_decode_error_array_length_mismatch(4, len);
        }
        Ok(Self {
            protected: ProtectedHeader::decode(decoder)?,
            unprotected: HeaderMap::decode(decoder)?,
            payload: decode_opt_bytes(decoder)?,
            signatures: Vec::<CoseSignature>::decode(decoder)?,
        })
    }
}

/// `COSE_Encrypt0` (RFC 9052 §5.2, CBOR Tag 16).
#[derive(Debug, Clone, PartialEq)]
pub struct CoseEncrypt0 {
    /// Protected header parameters.
    pub protected: ProtectedHeader,
    /// Unprotected header parameters.
    pub unprotected: HeaderMap,
    /// Ciphertext (`None` for detached ciphertext).
    pub ciphertext: Option<Vec<u8>>,
}

impl CoseEncrypt0 {
    /// Encodes as a tagged CBOR `COSE_Encrypt0` (Tag 16).
    ///
    /// # Errors
    ///
    /// Returns `EncodeError` if encoding fails.
    pub fn to_tagged_bytes(&self) -> Result<Vec<u8>, EncodeError> {
        encode_cbor_tagged(TAG_COSE_ENCRYPT0, self)
    }

    /// Decodes a tagged CBOR `COSE_Encrypt0` (Tag 16).
    ///
    /// # Errors
    ///
    /// Returns `DecodeError` if decoding fails or tag != 16.
    pub fn from_tagged_bytes(bytes: &[u8]) -> Result<Self, DecodeError> {
        decode_cbor_tagged(TAG_COSE_ENCRYPT0, bytes)
    }
}

impl Encode for CoseEncrypt0 {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        encoder.encode_array_len(3)?;
        self.protected.encode(encoder)?;
        self.unprotected.encode(encoder)?;
        encode_opt_bytes(self.ciphertext.as_deref(), encoder)
    }
}

impl<Context> Decode<Context> for CoseEncrypt0 {
    fn decode<D: Decoder<Context = Context>>(decoder: &mut D) -> Result<Self, DecodeError> {
        let len = decoder.decode_array_len()?;
        if len != 3 {
            return crate::error::cold_decode_error_array_length_mismatch(3, len);
        }
        Ok(Self {
            protected: ProtectedHeader::decode(decoder)?,
            unprotected: HeaderMap::decode(decoder)?,
            ciphertext: decode_opt_bytes(decoder)?,
        })
    }
}

/// `COSE_recipient` (RFC 9052 §5.1).
#[derive(Debug, Clone, PartialEq)]
pub struct CoseRecipient {
    /// Protected recipient header parameters.
    pub protected: ProtectedHeader,
    /// Unprotected recipient header parameters.
    pub unprotected: HeaderMap,
    /// Encrypted key / ciphertext (`None` for direct key agreement).
    pub ciphertext: Option<Vec<u8>>,
    /// Nested recipients (omitted on the wire when empty per RFC 9052 §5.1).
    pub recipients: Vec<Self>,
}

impl Encode for CoseRecipient {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        let len = if self.recipients.is_empty() {
            3
        } else {
            4
        };
        encoder.encode_array_len(len)?;
        self.protected.encode(encoder)?;
        self.unprotected.encode(encoder)?;
        encode_opt_bytes(self.ciphertext.as_deref(), encoder)?;
        if !self.recipients.is_empty() {
            self.recipients.encode(encoder)?;
        }
        Ok(())
    }
}

impl<Context> Decode<Context> for CoseRecipient {
    fn decode<D: Decoder<Context = Context>>(decoder: &mut D) -> Result<Self, DecodeError> {
        let len = decoder.decode_array_len()?;
        if len != 3 && len != 4 {
            return crate::error::cold_decode_error_array_length_mismatch(3, len);
        }
        let protected = ProtectedHeader::decode(decoder)?;
        let unprotected = HeaderMap::decode(decoder)?;
        let ciphertext = decode_opt_bytes(decoder)?;
        let recipients = if len == 4 {
            Vec::<Self>::decode(decoder)?
        } else {
            Vec::new()
        };
        Ok(Self {
            protected,
            unprotected,
            ciphertext,
            recipients,
        })
    }
}

/// `COSE_Encrypt` (RFC 9052 §5.1, CBOR Tag 96).
#[derive(Debug, Clone, PartialEq)]
pub struct CoseEncrypt {
    /// Body protected header parameters.
    pub protected: ProtectedHeader,
    /// Body unprotected header parameters.
    pub unprotected: HeaderMap,
    /// Ciphertext (`None` for detached ciphertext).
    pub ciphertext: Option<Vec<u8>>,
    /// Recipient structures.
    pub recipients: Vec<CoseRecipient>,
}

impl CoseEncrypt {
    /// Encodes as a tagged CBOR `COSE_Encrypt` (Tag 96).
    ///
    /// # Errors
    ///
    /// Returns `EncodeError` if encoding fails.
    pub fn to_tagged_bytes(&self) -> Result<Vec<u8>, EncodeError> {
        encode_cbor_tagged(TAG_COSE_ENCRYPT, self)
    }

    /// Decodes a tagged CBOR `COSE_Encrypt` (Tag 96).
    ///
    /// # Errors
    ///
    /// Returns `DecodeError` if decoding fails or tag != 96.
    pub fn from_tagged_bytes(bytes: &[u8]) -> Result<Self, DecodeError> {
        decode_cbor_tagged(TAG_COSE_ENCRYPT, bytes)
    }
}

impl Encode for CoseEncrypt {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        encoder.encode_array_len(4)?;
        self.protected.encode(encoder)?;
        self.unprotected.encode(encoder)?;
        encode_opt_bytes(self.ciphertext.as_deref(), encoder)?;
        self.recipients.encode(encoder)
    }
}

impl<Context> Decode<Context> for CoseEncrypt {
    fn decode<D: Decoder<Context = Context>>(decoder: &mut D) -> Result<Self, DecodeError> {
        let len = decoder.decode_array_len()?;
        if len != 4 {
            return crate::error::cold_decode_error_array_length_mismatch(4, len);
        }
        Ok(Self {
            protected: ProtectedHeader::decode(decoder)?,
            unprotected: HeaderMap::decode(decoder)?,
            ciphertext: decode_opt_bytes(decoder)?,
            recipients: Vec::<CoseRecipient>::decode(decoder)?,
        })
    }
}

/// `COSE_Mac0` (RFC 9052 §6.2, CBOR Tag 17).
#[derive(Debug, Clone, PartialEq)]
pub struct CoseMac0 {
    /// Protected header parameters.
    pub protected: ProtectedHeader,
    /// Unprotected header parameters.
    pub unprotected: HeaderMap,
    /// Payload (`None` for detached payloads).
    pub payload: Option<Vec<u8>>,
    /// Authentication tag bytes.
    pub tag: Vec<u8>,
}

impl CoseMac0 {
    /// Encodes as a tagged CBOR `COSE_Mac0` (Tag 17).
    ///
    /// # Errors
    ///
    /// Returns `EncodeError` if encoding fails.
    pub fn to_tagged_bytes(&self) -> Result<Vec<u8>, EncodeError> {
        encode_cbor_tagged(TAG_COSE_MAC0, self)
    }

    /// Decodes a tagged CBOR `COSE_Mac0` (Tag 17).
    ///
    /// # Errors
    ///
    /// Returns `DecodeError` if decoding fails or tag != 17.
    pub fn from_tagged_bytes(bytes: &[u8]) -> Result<Self, DecodeError> {
        decode_cbor_tagged(TAG_COSE_MAC0, bytes)
    }
}

impl Encode for CoseMac0 {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        encoder.encode_array_len(4)?;
        self.protected.encode(encoder)?;
        self.unprotected.encode(encoder)?;
        encode_opt_bytes(self.payload.as_deref(), encoder)?;
        encoder.encode_byte_slice(&self.tag)
    }
}

impl<Context> Decode<Context> for CoseMac0 {
    fn decode<D: Decoder<Context = Context>>(decoder: &mut D) -> Result<Self, DecodeError> {
        let len = decoder.decode_array_len()?;
        if len != 4 {
            return crate::error::cold_decode_error_array_length_mismatch(4, len);
        }
        Ok(Self {
            protected: ProtectedHeader::decode(decoder)?,
            unprotected: HeaderMap::decode(decoder)?,
            payload: decode_opt_bytes(decoder)?,
            tag: Vec::<u8>::decode(decoder)?,
        })
    }
}

/// `COSE_Mac` (RFC 9052 §6.1, CBOR Tag 97).
#[derive(Debug, Clone, PartialEq)]
pub struct CoseMac {
    /// Body protected header parameters.
    pub protected: ProtectedHeader,
    /// Body unprotected header parameters.
    pub unprotected: HeaderMap,
    /// Payload (`None` for detached payloads).
    pub payload: Option<Vec<u8>>,
    /// Authentication tag bytes.
    pub tag: Vec<u8>,
    /// Recipient structures.
    pub recipients: Vec<CoseRecipient>,
}

impl CoseMac {
    /// Encodes as a tagged CBOR `COSE_Mac` (Tag 97).
    ///
    /// # Errors
    ///
    /// Returns `EncodeError` if encoding fails.
    pub fn to_tagged_bytes(&self) -> Result<Vec<u8>, EncodeError> {
        encode_cbor_tagged(TAG_COSE_MAC, self)
    }

    /// Decodes a tagged CBOR `COSE_Mac` (Tag 97).
    ///
    /// # Errors
    ///
    /// Returns `DecodeError` if decoding fails or tag != 97.
    pub fn from_tagged_bytes(bytes: &[u8]) -> Result<Self, DecodeError> {
        decode_cbor_tagged(TAG_COSE_MAC, bytes)
    }
}

impl Encode for CoseMac {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        encoder.encode_array_len(5)?;
        self.protected.encode(encoder)?;
        self.unprotected.encode(encoder)?;
        encode_opt_bytes(self.payload.as_deref(), encoder)?;
        encoder.encode_byte_slice(&self.tag)?;
        self.recipients.encode(encoder)
    }
}

impl<Context> Decode<Context> for CoseMac {
    fn decode<D: Decoder<Context = Context>>(decoder: &mut D) -> Result<Self, DecodeError> {
        let len = decoder.decode_array_len()?;
        if len != 5 {
            return crate::error::cold_decode_error_array_length_mismatch(5, len);
        }
        Ok(Self {
            protected: ProtectedHeader::decode(decoder)?,
            unprotected: HeaderMap::decode(decoder)?,
            payload: decode_opt_bytes(decoder)?,
            tag: Vec::<u8>::decode(decoder)?,
            recipients: Vec::<CoseRecipient>::decode(decoder)?,
        })
    }
}

/// Tagged COSE message enum dispatching on RFC 9052 CBOR tags (16, 17, 18, 96, 97, 98).
#[derive(Debug, Clone, PartialEq)]
pub enum CoseMessage {
    /// Tag 16: `COSE_Encrypt0`.
    Encrypt0(CoseEncrypt0),
    /// Tag 17: `COSE_Mac0`.
    Mac0(CoseMac0),
    /// Tag 18: `COSE_Sign1`.
    Sign1(CoseSign1),
    /// Tag 96: `COSE_Encrypt`.
    Encrypt(CoseEncrypt),
    /// Tag 97: `COSE_Mac`.
    Mac(CoseMac),
    /// Tag 98: `COSE_Sign`.
    Sign(CoseSign),
}

impl Encode for CoseMessage {
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        match self {
            | Self::Encrypt0(v) => crate::cbor::CborTag::new(TAG_COSE_ENCRYPT0, v).encode(encoder),
            | Self::Mac0(v) => crate::cbor::CborTag::new(TAG_COSE_MAC0, v).encode(encoder),
            | Self::Sign1(v) => crate::cbor::CborTag::new(TAG_COSE_SIGN1, v).encode(encoder),
            | Self::Encrypt(v) => crate::cbor::CborTag::new(TAG_COSE_ENCRYPT, v).encode(encoder),
            | Self::Mac(v) => crate::cbor::CborTag::new(TAG_COSE_MAC, v).encode(encoder),
            | Self::Sign(v) => crate::cbor::CborTag::new(TAG_COSE_SIGN, v).encode(encoder),
        }
    }
}

impl<Context> Decode<Context> for CoseMessage {
    fn decode<D: Decoder<Context = Context>>(decoder: &mut D) -> Result<Self, DecodeError> {
        decoder.claim_bytes_read(3)?;
        let (major, tag, indefinite) = crate::de::cbor::decode_header::<_, D::C>(decoder.reader())?;
        if major != 6 || indefinite {
            return crate::error::cold_decode_error_invalid_cbor_info(major);
        }
        match tag {
            | TAG_COSE_ENCRYPT0 => Ok(Self::Encrypt0(CoseEncrypt0::decode(decoder)?)),
            | TAG_COSE_MAC0 => Ok(Self::Mac0(CoseMac0::decode(decoder)?)),
            | TAG_COSE_SIGN1 => Ok(Self::Sign1(CoseSign1::decode(decoder)?)),
            | TAG_COSE_ENCRYPT => Ok(Self::Encrypt(CoseEncrypt::decode(decoder)?)),
            | TAG_COSE_MAC => Ok(Self::Mac(CoseMac::decode(decoder)?)),
            | TAG_COSE_SIGN => Ok(Self::Sign(CoseSign::decode(decoder)?)),
            | _ => crate::error::cold_decode_error_other("unknown COSE CBOR tag"),
        }
    }
}

/// `COSE_Key` (RFC 9052 §7).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CoseKey {
    /// Key parameters map (`label -> CborValue`).
    pub params: HeaderMap,
}

impl CoseKey {
    /// Creates an empty `CoseKey`.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            params: HeaderMap::new(),
        }
    }

    /// Returns the `kty` (label 1) value if present as an integer.
    #[must_use]
    pub fn kty(&self) -> Option<i64> {
        self.params.get_int(KEY_KTY).and_then(CborValue::as_i64)
    }

    /// Returns the `alg` (label 3) value if present as an integer.
    #[must_use]
    pub fn alg(&self) -> Option<i64> {
        self.params.get_int(KEY_ALG).and_then(CborValue::as_i64)
    }

    /// Returns the `kid` (label 2) byte slice if present.
    #[must_use]
    pub fn kid(&self) -> Option<&[u8]> {
        self.params.get_int(KEY_KID).and_then(CborValue::as_bytes)
    }
}

impl Encode for CoseKey {
    #[inline]
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        self.params.encode(encoder)
    }
}

impl<Context> Decode<Context> for CoseKey {
    #[inline]
    fn decode<D: Decoder<Context = Context>>(decoder: &mut D) -> Result<Self, DecodeError> {
        Ok(Self {
            params: HeaderMap::decode(decoder)?,
        })
    }
}

/// `COSE_KeySet` (RFC 9052 §7): array of `COSE_Key`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CoseKeySet(pub Vec<CoseKey>);

impl Encode for CoseKeySet {
    #[inline]
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        self.0.encode(encoder)
    }
}

impl<Context> Decode<Context> for CoseKeySet {
    #[inline]
    fn decode<D: Decoder<Context = Context>>(decoder: &mut D) -> Result<Self, DecodeError> {
        Ok(Self(Vec::<CoseKey>::decode(decoder)?))
    }
}

/// Canonical `Sig_structure` (RFC 9052 §4.4) for signing/verifying `COSE_Sign1` and `COSE_Sign`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SigStructure<'a> {
    /// Context string: `"Signature1"` or `"Signature"`.
    pub context: &'a str,
    /// Protected body header bytes.
    pub body_protected: &'a [u8],
    /// Protected signer header bytes (present only for `"Signature"`).
    pub sign_protected: Option<&'a [u8]>,
    /// External AAD bytes (`&[]` if none).
    pub external_aad: &'a [u8],
    /// Payload bytes.
    pub payload: &'a [u8],
}

impl SigStructure<'_> {
    /// Serializes `Sig_structure` using Core Deterministic CBOR (RFC 9052 §4.4).
    ///
    /// # Errors
    ///
    /// Returns `EncodeError` if encoding fails.
    pub fn to_bytes(&self) -> Result<Vec<u8>, EncodeError> {
        let mut items = Vec::with_capacity(5);
        items.push(CborValue::Text(String::from(self.context)));
        items.push(CborValue::Bytes(self.body_protected.to_vec()));
        if let Some(sp) = self.sign_protected {
            items.push(CborValue::Bytes(sp.to_vec()));
        }
        items.push(CborValue::Bytes(self.external_aad.to_vec()));
        items.push(CborValue::Bytes(self.payload.to_vec()));
        crate::encode_to_vec(
            CborValue::Array(items),
            config::standard().with_deterministic_cbor(),
        )
    }
}

/// Canonical `Enc_structure` (RFC 9052 §5.3) for AEAD AAD in `COSE_Encrypt`/`COSE_Encrypt0`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EncStructure<'a> {
    /// Context string: `"Encrypt"`, `"Encrypt0"`, `"Enc_Recipient"`, `"Mac_Recipient"`, or `"Rec_Recipient"`.
    pub context: &'a str,
    /// Protected header bytes.
    pub protected: &'a [u8],
    /// External AAD bytes (`&[]` if none).
    pub external_aad: &'a [u8],
}

impl EncStructure<'_> {
    /// Serializes `Enc_structure` using Core Deterministic CBOR (RFC 9052 §5.3).
    ///
    /// # Errors
    ///
    /// Returns `EncodeError` if encoding fails.
    pub fn to_bytes(&self) -> Result<Vec<u8>, EncodeError> {
        let items = crate::alloc::vec![
            CborValue::Text(String::from(self.context)),
            CborValue::Bytes(self.protected.to_vec()),
            CborValue::Bytes(self.external_aad.to_vec()),
        ];
        crate::encode_to_vec(
            CborValue::Array(items),
            config::standard().with_deterministic_cbor(),
        )
    }
}

/// Canonical `MAC_structure` (RFC 9052 §6.3) for computing/verifying `COSE_Mac`/`COSE_Mac0`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MacStructure<'a> {
    /// Context string: `"MAC"` or `"MAC0"`.
    pub context: &'a str,
    /// Protected header bytes.
    pub protected: &'a [u8],
    /// External AAD bytes (`&[]` if none).
    pub external_aad: &'a [u8],
    /// Payload bytes.
    pub payload: &'a [u8],
}

impl MacStructure<'_> {
    /// Serializes `MAC_structure` using Core Deterministic CBOR (RFC 9052 §6.3).
    ///
    /// # Errors
    ///
    /// Returns `EncodeError` if encoding fails.
    pub fn to_bytes(&self) -> Result<Vec<u8>, EncodeError> {
        let items = crate::alloc::vec![
            CborValue::Text(String::from(self.context)),
            CborValue::Bytes(self.protected.to_vec()),
            CborValue::Bytes(self.external_aad.to_vec()),
            CborValue::Bytes(self.payload.to_vec()),
        ];
        crate::encode_to_vec(
            CborValue::Array(items),
            config::standard().with_deterministic_cbor(),
        )
    }
}
