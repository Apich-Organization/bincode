//! CBOR (RFC 8949), CBOR Sequences (RFC 8742), and COSE (RFC 9052 / RFC 9053) support.
//!
//! Core tag types ([`CborTag`], [`SelfDescribedCbor`], and standard tag constants) work in
//! `no_std` environments without `alloc`. Dynamic [`CborValue`], [`sequence`], and [`cose`]
//! modules are available when the `alloc` feature is enabled.

pub mod tags;
pub use tags::*;

#[cfg(feature = "alloc")]
pub mod value;
#[cfg(feature = "alloc")]
pub use value::CborValue;

#[cfg(feature = "alloc")]
pub mod sequence;
#[cfg(feature = "alloc")]
pub use sequence::CborSequenceIter;
#[cfg(feature = "alloc")]
pub use sequence::decode_cbor_sequence;
#[cfg(feature = "alloc")]
pub use sequence::encode_cbor_sequence;

#[cfg(feature = "alloc")]
pub mod cose;
#[cfg(feature = "alloc")]
pub use cose::*;
