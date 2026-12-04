//! CBOR Sequences (RFC 8742): concatenation of zero or more CBOR data items.

use crate::alloc::vec::Vec;
use crate::config::Config;
use crate::config::InternalFingerprintGuard;
use crate::de::Decode;
use crate::enc::Encode;
use crate::error::DecodeError;
use crate::error::EncodeError;
use core::marker::PhantomData;

/// Encode a slice of items as a CBOR Sequence (RFC 8742) — concatenated CBOR items with no
/// enclosing array header.
///
/// # Errors
///
/// Returns `EncodeError` if encoding any item fails.
pub fn encode_cbor_sequence<T, C>(
    items: &[T],
    config: C,
) -> Result<Vec<u8>, EncodeError>
where
    T: Encode,
    C: Config,
    C::Mode: InternalFingerprintGuard<T, C>,
{
    let mut out = Vec::new();
    for item in items {
        let mut encoder = crate::enc::EncoderImpl::<_, C>::new(&mut out, config);
        item.encode(&mut encoder)?;
    }
    Ok(out)
}

/// Decode all items from a CBOR Sequence (RFC 8742) byte slice.
///
/// # Errors
///
/// Returns `DecodeError` if any item fails to decode.
pub fn decode_cbor_sequence<T, C>(
    bytes: &[u8],
    config: C,
) -> Result<Vec<T>, DecodeError>
where
    T: Decode<()>,
    C: Config,
    C::Mode: InternalFingerprintGuard<T, C>,
{
    let mut out = Vec::new();
    for item in CborSequenceIter::<T, C>::new(bytes, config) {
        out.push(item?);
    }
    Ok(out)
}

/// Streaming iterator over a CBOR Sequence (RFC 8742) byte slice.
pub struct CborSequenceIter<'a, T, C> {
    rest: &'a [u8],
    config: C,
    _marker: PhantomData<T>,
}

impl<'a, T, C> CborSequenceIter<'a, T, C> {
    /// Creates a new streaming iterator over `bytes` with `config`.
    #[must_use]
    pub const fn new(
        bytes: &'a [u8],
        config: C,
    ) -> Self {
        Self {
            rest: bytes,
            config,
            _marker: PhantomData,
        }
    }

    /// Returns the remaining unconsumed bytes.
    #[must_use]
    pub const fn remaining(&self) -> &'a [u8] {
        self.rest
    }
}

impl<T, C> Iterator for CborSequenceIter<'_, T, C>
where
    T: Decode<()>,
    C: Config,
    C::Mode: InternalFingerprintGuard<T, C>,
{
    type Item = Result<T, DecodeError>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.rest.is_empty() {
            return None;
        }
        match crate::decode_from_slice::<T, C>(self.rest, self.config) {
            | Ok((val, n)) => {
                if n == 0 {
                    self.rest = &[];
                    return Some(crate::error::cold_decode_error_other(
                        "zero-byte item in CBOR sequence",
                    ));
                }
                self.rest = &self.rest[n..];
                Some(Ok(val))
            },
            | Err(e) => {
                self.rest = &[];
                Some(Err(e))
            },
        }
    }
}
