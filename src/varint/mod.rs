mod batch;
mod decode_signed;
mod decode_unsigned;
mod encode_signed;
mod encode_unsigned;
#[cfg(feature = "alloc")]
pub mod simd;

pub use self::decode_signed::varint_decode_i16;
pub use self::decode_signed::varint_decode_i32;
pub use self::decode_signed::varint_decode_i64;
pub use self::decode_signed::varint_decode_i128;
#[cfg(feature = "alloc")]
pub use self::decode_signed::varint_decode_isize;
pub use self::decode_unsigned::varint_decode_u16;
pub use self::decode_unsigned::varint_decode_u32;
pub use self::decode_unsigned::varint_decode_u64;
pub use self::decode_unsigned::varint_decode_u128;
#[cfg(feature = "alloc")]
pub use self::decode_unsigned::varint_decode_usize;
pub use self::encode_signed::varint_encode_i16;
pub use self::encode_signed::varint_encode_i32;
pub use self::encode_signed::varint_encode_i64;
pub use self::encode_signed::varint_encode_i128;
pub use self::encode_signed::varint_encode_isize;
pub use self::encode_unsigned::varint_encode_u16;
pub use self::encode_unsigned::varint_encode_u32;
pub use self::encode_unsigned::varint_encode_u64;
pub use self::encode_unsigned::varint_encode_u128;
pub use self::encode_unsigned::varint_encode_usize;

// Slice-wide varint measurement, used by container `Encode` implementations to encode a whole
// slice of primitive integers into one contiguous writer region.
pub(crate) use self::batch::varint_slice_len;

const SINGLE_BYTE_MAX: u8 = 250;
const U16_BYTE: u8 = 251;
const U32_BYTE: u8 = 252;
const U64_BYTE: u8 = 253;
const U128_BYTE: u8 = 254;
