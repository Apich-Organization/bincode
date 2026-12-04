//! Encoder-based structs and traits.

pub(crate) mod deterministic;
mod encoder;
mod impl_tuples;
mod impls;

use self::write::Writer;
use crate::config::Config;
use crate::error::EncodeError;
use crate::utils::Sealed;

/// Bit-level writer for space-optimized packing.
pub mod bit_writer;
pub(crate) mod cbor;
pub mod write;

pub use self::encoder::EncoderImpl;

/// Any source that can be encoded. This trait should be implemented for all types that you want to be able to use with any of the `encode_with` methods.
///
/// This trait will be automatically implemented if you enable the `derive` feature and add `#[derive(bincode::Encode)]` to your trait.
///
/// # Implementing this trait manually
///
/// If you want to implement this trait for your type, the easiest way is to add a `#[derive(bincode::Encode)]`, build and check your `target/generated/bincode/` folder. This should generate a `<Struct name>_Encode.rs` file.
///
/// For this struct:
///
/// ```
/// struct Entity {
///     pub x: f32,
///     pub y: f32,
/// }
/// ```
/// It will look something like:
///
/// ```
/// # struct Entity {
/// #     pub x: f32,
/// #     pub y: f32,
/// # }
/// impl bincode_next::Encode for Entity {
///     fn encode<E: bincode_next::enc::Encoder>(
///         &self,
///         encoder: &mut E,
///     ) -> core::result::Result<(), bincode_next::error::EncodeError> {
///         bincode_next::Encode::encode(&self.x, encoder)?;
///         bincode_next::Encode::encode(&self.y, encoder)?;
///         Ok(())
///     }
/// }
/// ```
///
/// From here you can add/remove fields, or add custom logic.
pub trait Encode {
    /// Compile-time wire size in bytes when using fixed-int Bincode format, if constant.
    #[doc(hidden)]
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> = None;

    /// Compile-time wire size in bytes when using varint Bincode format, if constant.
    #[doc(hidden)]
    const __FIXED_SIZE_BINCODE_VARINT: Option<usize> = None;

    /// True when `Self` has no padding, fields are in wire order, and every byte is valid in fixed-int native-endian Bincode.
    #[doc(hidden)]
    const __IS_POD_NATIVE_FIXED: bool = false;

    /// True when `Self` has no padding, fields are in wire order, and every byte is valid in varint native-endian Bincode.
    #[doc(hidden)]
    const __IS_POD_NATIVE_VARINT: bool = false;

    /// Largest number of bytes a single `Self` value can encode to as a varint in Bincode format.
    #[doc(hidden)]
    const __VARINT_MAX_SIZE: Option<usize> = None;

    /// Exact total wire size of `slice` when every element is encoded as a varint in Bincode format.
    #[doc(hidden)]
    fn __varint_slice_len(slice: &[Self]) -> Option<usize>
    where
        Self: Sized,
    {
        let _ = slice;
        None
    }

    /// Encode a given type.
    ///
    /// # Errors
    ///
    /// Returns any error encountered during encoding.
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError>;
}

/// Helper trait to encode basic types into.
pub trait Encoder: Sealed + crate::error_path::BincodeErrorPathCovered<1> {
    /// The concrete [Writer] type
    type W: Writer;

    /// The concrete [Config] type
    type C: Config;

    /// Returns a mutable reference to the writer
    fn writer(&mut self) -> &mut Self::W;

    /// Returns a reference to the config
    ///
    /// # Errors
    ///
    /// Returns `EncodeError` if the encoding fails.
    fn config(&self) -> &Self::C;

    /// Encode a `u8` value.
    ///
    /// # Errors
    ///
    /// Returns `EncodeError` if the encoding fails.
    #[inline(always)]
    fn encode_u8(
        &mut self,
        val: u8,
    ) -> Result<(), EncodeError> {
        use crate::config::Format;
        match <Self::C as crate::config::InternalFormatConfig>::FORMAT {
            | Format::Bincode | Format::BincodeDeterministic => self.writer().write_u8(val),
            | Format::Cbor | Format::CborDeterministic => {
                cbor::encode_u8::<_, Self::C>(self.writer(), val)
            },
        }
    }

    /// Encode a `u16` value.
    ///
    /// # Errors
    ///
    /// Returns `EncodeError` if the encoding fails.
    #[inline(always)]
    fn encode_u16(
        &mut self,
        val: u16,
    ) -> Result<(), EncodeError> {
        use crate::config::Endianness;
        use crate::config::Format;
        use crate::config::IntEncoding;
        match <Self::C as crate::config::InternalFormatConfig>::FORMAT {
            | Format::Bincode | Format::BincodeDeterministic => {
                match <Self::C as crate::config::InternalIntEncodingConfig>::INT_ENCODING {
                    | IntEncoding::Variable => {
                        crate::varint::varint_encode_u16(
                            self.writer(),
                            <Self::C as crate::config::InternalEndianConfig>::ENDIAN,
                            val,
                        )
                    },
                    | IntEncoding::Fixed => {
                        match <Self::C as crate::config::InternalEndianConfig>::ENDIAN {
                            | Endianness::Big => self.writer().write_u16(val.to_be()),
                            | Endianness::Little => self.writer().write_u16(val.to_le()),
                        }
                    },
                }
            },
            | Format::Cbor | Format::CborDeterministic => {
                cbor::encode_u16::<_, Self::C>(self.writer(), val)
            },
        }
    }

    /// Encode a `u32` value.
    ///
    /// # Errors
    ///
    /// Returns `EncodeError` if the encoding fails.
    #[inline(always)]
    fn encode_u32(
        &mut self,
        val: u32,
    ) -> Result<(), EncodeError> {
        use crate::config::Endianness;
        use crate::config::Format;
        use crate::config::IntEncoding;
        match <Self::C as crate::config::InternalFormatConfig>::FORMAT {
            | Format::Bincode | Format::BincodeDeterministic => {
                match <Self::C as crate::config::InternalIntEncodingConfig>::INT_ENCODING {
                    | IntEncoding::Variable => {
                        crate::varint::varint_encode_u32(
                            self.writer(),
                            <Self::C as crate::config::InternalEndianConfig>::ENDIAN,
                            val,
                        )
                    },
                    | IntEncoding::Fixed => {
                        match <Self::C as crate::config::InternalEndianConfig>::ENDIAN {
                            | Endianness::Big => self.writer().write_u32(val.to_be()),
                            | Endianness::Little => self.writer().write_u32(val.to_le()),
                        }
                    },
                }
            },
            | Format::Cbor | Format::CborDeterministic => {
                cbor::encode_u32::<_, Self::C>(self.writer(), val)
            },
        }
    }

    /// Encode a `u64` value.
    ///
    /// # Errors
    ///
    /// Returns `EncodeError` if the encoding fails.
    #[inline(always)]
    fn encode_u64(
        &mut self,
        val: u64,
    ) -> Result<(), EncodeError> {
        use crate::config::Endianness;
        use crate::config::Format;
        use crate::config::IntEncoding;
        match <Self::C as crate::config::InternalFormatConfig>::FORMAT {
            | Format::Bincode | Format::BincodeDeterministic => {
                match <Self::C as crate::config::InternalIntEncodingConfig>::INT_ENCODING {
                    | IntEncoding::Variable => {
                        crate::varint::varint_encode_u64(
                            self.writer(),
                            <Self::C as crate::config::InternalEndianConfig>::ENDIAN,
                            val,
                        )
                    },
                    | IntEncoding::Fixed => {
                        match <Self::C as crate::config::InternalEndianConfig>::ENDIAN {
                            | Endianness::Big => self.writer().write_u64(val.to_be()),
                            | Endianness::Little => self.writer().write_u64(val.to_le()),
                        }
                    },
                }
            },
            | Format::Cbor | Format::CborDeterministic => {
                cbor::encode_u64::<_, Self::C>(self.writer(), val)
            },
        }
    }

    /// Encode a `u128` value.
    ///
    /// # Errors
    ///
    /// Returns `EncodeError` if the encoding fails.
    #[inline(always)]
    fn encode_u128(
        &mut self,
        val: u128,
    ) -> Result<(), EncodeError> {
        use crate::config::Endianness;
        use crate::config::Format;
        use crate::config::IntEncoding;
        match <Self::C as crate::config::InternalFormatConfig>::FORMAT {
            | Format::Bincode | Format::BincodeDeterministic => {
                match <Self::C as crate::config::InternalIntEncodingConfig>::INT_ENCODING {
                    | IntEncoding::Variable => {
                        crate::varint::varint_encode_u128(
                            self.writer(),
                            <Self::C as crate::config::InternalEndianConfig>::ENDIAN,
                            val,
                        )
                    },
                    | IntEncoding::Fixed => {
                        match <Self::C as crate::config::InternalEndianConfig>::ENDIAN {
                            | Endianness::Big => self.writer().write_u128(val.to_be()),
                            | Endianness::Little => self.writer().write_u128(val.to_le()),
                        }
                    },
                }
            },
            | Format::Cbor | Format::CborDeterministic => {
                cbor::encode_u128::<_, Self::C>(self.writer(), val)
            },
        }
    }

    /// Encode a `usize` value.
    ///
    /// # Errors
    ///
    /// Returns `EncodeError` if the encoding fails.
    #[inline(always)]
    fn encode_usize(
        &mut self,
        val: usize,
    ) -> Result<(), EncodeError> {
        use crate::config::Format;
        match <Self::C as crate::config::InternalFormatConfig>::FORMAT {
            | Format::Bincode | Format::BincodeDeterministic => {
                use crate::config::IntEncoding;
                match <Self::C as crate::config::InternalIntEncodingConfig>::INT_ENCODING {
                    | IntEncoding::Variable => {
                        crate::varint::varint_encode_usize(
                            self.writer(),
                            <Self::C as crate::config::InternalEndianConfig>::ENDIAN,
                            val,
                        )
                    },
                    | IntEncoding::Fixed => self.encode_u64(val as u64),
                }
            },
            | Format::Cbor | Format::CborDeterministic => {
                cbor::encode_u64::<_, Self::C>(self.writer(), val as u64)
            },
        }
    }

    /// Encode an `i8` value.
    ///
    /// # Errors
    ///
    /// Returns `EncodeError` if the encoding fails.
    #[inline(always)]
    fn encode_i8(
        &mut self,
        val: i8,
    ) -> Result<(), EncodeError> {
        use crate::config::Format;
        match <Self::C as crate::config::InternalFormatConfig>::FORMAT {
            | Format::Bincode | Format::BincodeDeterministic => self.writer().write_u8(val as u8),
            | Format::Cbor | Format::CborDeterministic => {
                cbor::encode_i8::<_, Self::C>(self.writer(), val)
            },
        }
    }

    /// Encode an `i16` value.
    ///
    /// # Errors
    ///
    /// Returns `EncodeError` if the encoding fails.
    #[inline(always)]
    fn encode_i16(
        &mut self,
        val: i16,
    ) -> Result<(), EncodeError> {
        use crate::config::Endianness;
        use crate::config::Format;
        use crate::config::IntEncoding;
        match <Self::C as crate::config::InternalFormatConfig>::FORMAT {
            | Format::Bincode | Format::BincodeDeterministic => {
                match <Self::C as crate::config::InternalIntEncodingConfig>::INT_ENCODING {
                    | IntEncoding::Variable => {
                        crate::varint::varint_encode_i16(
                            self.writer(),
                            <Self::C as crate::config::InternalEndianConfig>::ENDIAN,
                            val,
                        )
                    },
                    | IntEncoding::Fixed => {
                        match <Self::C as crate::config::InternalEndianConfig>::ENDIAN {
                            | Endianness::Big => self.writer().write_u16(val.to_be() as u16),
                            | Endianness::Little => self.writer().write_u16(val.to_le() as u16),
                        }
                    },
                }
            },
            | Format::Cbor | Format::CborDeterministic => {
                cbor::encode_i16::<_, Self::C>(self.writer(), val)
            },
        }
    }

    /// Encode an `i32` value.
    ///
    /// # Errors
    ///
    /// Returns `EncodeError` if the encoding fails.
    #[inline(always)]
    fn encode_i32(
        &mut self,
        val: i32,
    ) -> Result<(), EncodeError> {
        use crate::config::Endianness;
        use crate::config::Format;
        use crate::config::IntEncoding;
        match <Self::C as crate::config::InternalFormatConfig>::FORMAT {
            | Format::Bincode | Format::BincodeDeterministic => {
                match <Self::C as crate::config::InternalIntEncodingConfig>::INT_ENCODING {
                    | IntEncoding::Variable => {
                        crate::varint::varint_encode_i32(
                            self.writer(),
                            <Self::C as crate::config::InternalEndianConfig>::ENDIAN,
                            val,
                        )
                    },
                    | IntEncoding::Fixed => {
                        match <Self::C as crate::config::InternalEndianConfig>::ENDIAN {
                            | Endianness::Big => self.writer().write_u32(val.to_be() as u32),
                            | Endianness::Little => self.writer().write_u32(val.to_le() as u32),
                        }
                    },
                }
            },
            | Format::Cbor | Format::CborDeterministic => {
                cbor::encode_i32::<_, Self::C>(self.writer(), val)
            },
        }
    }

    /// Encode an `i64` value.
    ///
    /// # Errors
    ///
    /// Returns `EncodeError` if the encoding fails.
    #[inline(always)]
    fn encode_i64(
        &mut self,
        val: i64,
    ) -> Result<(), EncodeError> {
        use crate::config::Endianness;
        use crate::config::Format;
        use crate::config::IntEncoding;
        match <Self::C as crate::config::InternalFormatConfig>::FORMAT {
            | Format::Bincode | Format::BincodeDeterministic => {
                match <Self::C as crate::config::InternalIntEncodingConfig>::INT_ENCODING {
                    | IntEncoding::Variable => {
                        crate::varint::varint_encode_i64(
                            self.writer(),
                            <Self::C as crate::config::InternalEndianConfig>::ENDIAN,
                            val,
                        )
                    },
                    | IntEncoding::Fixed => {
                        match <Self::C as crate::config::InternalEndianConfig>::ENDIAN {
                            | Endianness::Big => self.writer().write_u64(val.to_be() as u64),
                            | Endianness::Little => self.writer().write_u64(val.to_le() as u64),
                        }
                    },
                }
            },
            | Format::Cbor | Format::CborDeterministic => {
                cbor::encode_i64::<_, Self::C>(self.writer(), val)
            },
        }
    }

    /// Encode an `i128` value.
    ///
    /// # Errors
    ///
    /// Returns `EncodeError` if the encoding fails.
    #[inline(always)]
    fn encode_i128(
        &mut self,
        val: i128,
    ) -> Result<(), EncodeError> {
        use crate::config::Endianness;
        use crate::config::Format;
        use crate::config::IntEncoding;
        match <Self::C as crate::config::InternalFormatConfig>::FORMAT {
            | Format::Bincode | Format::BincodeDeterministic => {
                match <Self::C as crate::config::InternalIntEncodingConfig>::INT_ENCODING {
                    | IntEncoding::Variable => {
                        crate::varint::varint_encode_i128(
                            self.writer(),
                            <Self::C as crate::config::InternalEndianConfig>::ENDIAN,
                            val,
                        )
                    },
                    | IntEncoding::Fixed => {
                        match <Self::C as crate::config::InternalEndianConfig>::ENDIAN {
                            | Endianness::Big => self.writer().write_u128(val.to_be() as u128),
                            | Endianness::Little => self.writer().write_u128(val.to_le() as u128),
                        }
                    },
                }
            },
            | Format::Cbor | Format::CborDeterministic => {
                cbor::encode_i128::<_, Self::C>(self.writer(), val)
            },
        }
    }

    /// Encode an `isize` value.
    ///
    /// # Errors
    ///
    /// Returns `EncodeError` if the encoding fails.
    #[inline(always)]
    fn encode_isize(
        &mut self,
        val: isize,
    ) -> Result<(), EncodeError> {
        use crate::config::Format;
        match <Self::C as crate::config::InternalFormatConfig>::FORMAT {
            | Format::Bincode | Format::BincodeDeterministic => {
                use crate::config::IntEncoding;
                match <Self::C as crate::config::InternalIntEncodingConfig>::INT_ENCODING {
                    | IntEncoding::Variable => {
                        crate::varint::varint_encode_isize(
                            self.writer(),
                            <Self::C as crate::config::InternalEndianConfig>::ENDIAN,
                            val,
                        )
                    },
                    | IntEncoding::Fixed => self.encode_i64(val as i64),
                }
            },
            | Format::Cbor | Format::CborDeterministic => {
                cbor::encode_i64::<_, Self::C>(self.writer(), val as i64)
            },
        }
    }

    /// Encode an `f32` value.
    ///
    /// # Errors
    ///
    /// Returns `EncodeError` if the encoding fails.
    #[inline(always)]
    fn encode_f32(
        &mut self,
        val: f32,
    ) -> Result<(), EncodeError> {
        use crate::config::Endianness;
        use crate::config::Format;
        match <Self::C as crate::config::InternalFormatConfig>::FORMAT {
            | Format::Bincode | Format::BincodeDeterministic => {
                match <Self::C as crate::config::InternalEndianConfig>::ENDIAN {
                    | Endianness::Big => self.writer().write_u32(val.to_bits().to_be()),
                    | Endianness::Little => self.writer().write_u32(val.to_bits().to_le()),
                }
            },
            | Format::Cbor | Format::CborDeterministic => {
                cbor::encode_f32::<_, Self::C>(self.writer(), val)
            },
        }
    }

    /// Encode an `f64` value.
    ///
    /// # Errors
    ///
    /// Returns `EncodeError` if the encoding fails.
    #[inline(always)]
    fn encode_f64(
        &mut self,
        val: f64,
    ) -> Result<(), EncodeError> {
        use crate::config::Endianness;
        use crate::config::Format;
        match <Self::C as crate::config::InternalFormatConfig>::FORMAT {
            | Format::Bincode | Format::BincodeDeterministic => {
                match <Self::C as crate::config::InternalEndianConfig>::ENDIAN {
                    | Endianness::Big => self.writer().write_u64(val.to_bits().to_be()),
                    | Endianness::Little => self.writer().write_u64(val.to_bits().to_le()),
                }
            },
            | Format::Cbor | Format::CborDeterministic => {
                cbor::encode_f64::<_, Self::C>(self.writer(), val)
            },
        }
    }

    /// Encode a `bool` value.
    ///
    /// # Errors
    ///
    /// Returns `EncodeError` if the encoding fails.
    #[inline(always)]
    fn encode_bool(
        &mut self,
        val: bool,
    ) -> Result<(), EncodeError> {
        use crate::config::Format;
        match <Self::C as crate::config::InternalFormatConfig>::FORMAT {
            | Format::Bincode | Format::BincodeDeterministic => self.encode_u8(u8::from(val)),
            | Format::Cbor | Format::CborDeterministic => {
                cbor::encode_bool::<_, Self::C>(self.writer(), val)
            },
        }
    }

    /// Encode a string.
    ///
    /// # Errors
    ///
    /// Returns `EncodeError` if the encoding fails.
    #[inline(always)]
    fn encode_str(
        &mut self,
        val: &str,
    ) -> Result<(), EncodeError> {
        use crate::config::Format;
        match <Self::C as crate::config::InternalFormatConfig>::FORMAT {
            | Format::Bincode | Format::BincodeDeterministic => {
                encode_bincode_bytes(self, val.as_bytes())
            },
            | Format::Cbor | Format::CborDeterministic => {
                cbor::encode_str::<_, Self::C>(self.writer(), val)
            },
        }
    }

    /// Encode the length of a slice.
    ///
    /// # Errors
    ///
    /// Returns `EncodeError` if the encoding fails.
    #[inline(always)]
    fn encode_slice_len(
        &mut self,
        len: usize,
    ) -> Result<(), EncodeError> {
        use crate::config::Format;
        match <Self::C as crate::config::InternalFormatConfig>::FORMAT {
            | Format::Bincode | Format::BincodeDeterministic => self.encode_u64(len as u64),
            | Format::Cbor | Format::CborDeterministic => {
                cbor::encode_slice_len::<_, Self::C>(self.writer(), len)
            },
        }
    }

    /// Encode the length of an array.
    ///
    /// # Errors
    ///
    /// Returns `EncodeError` if the encoding fails.
    #[inline(always)]
    fn encode_array_len(
        &mut self,
        len: usize,
    ) -> Result<(), EncodeError> {
        self.encode_slice_len(len)
    }

    /// Encode the length of a map.
    ///
    /// # Errors
    ///
    /// Returns `EncodeError` if the encoding fails.
    #[inline(always)]
    fn encode_map_len(
        &mut self,
        len: usize,
    ) -> Result<(), EncodeError> {
        use crate::config::Format;
        match <Self::C as crate::config::InternalFormatConfig>::FORMAT {
            | Format::Bincode | Format::BincodeDeterministic => self.encode_u64(len as u64),
            | Format::Cbor | Format::CborDeterministic => {
                cbor::encode_map_len::<_, Self::C>(self.writer(), len)
            },
        }
    }

    /// Encode a byte slice.
    ///
    /// # Errors
    ///
    /// Returns `EncodeError` if the encoding fails.
    #[inline(always)]
    fn encode_byte_slice(
        &mut self,
        val: &[u8],
    ) -> Result<(), EncodeError> {
        use crate::config::Format;
        match <Self::C as crate::config::InternalFormatConfig>::FORMAT {
            | Format::Bincode | Format::BincodeDeterministic => encode_bincode_bytes(self, val),
            | Format::Cbor | Format::CborDeterministic => {
                cbor::encode_byte_slice::<_, Self::C>(self.writer(), val)
            },
        }
    }

    /// Encode a struct header.
    ///
    /// # Errors
    ///
    /// Returns `EncodeError` if the encoding fails.
    #[inline(always)]
    fn encode_struct_header(
        &mut self,
        len: usize,
    ) -> Result<(), EncodeError> {
        use crate::config::Format;
        match <Self::C as crate::config::InternalFormatConfig>::FORMAT {
            | Format::Bincode | Format::BincodeDeterministic => Ok(()),
            | Format::Cbor | Format::CborDeterministic => self.encode_array_len(len),
        }
    }

    /// Encode the length of a byte slice.
    ///
    /// # Errors
    ///
    /// Returns `EncodeError` if the encoding fails.
    #[inline(always)]
    fn encode_byte_slice_len(
        &mut self,
        len: usize,
    ) -> Result<(), EncodeError> {
        use crate::config::Format;
        match <Self::C as crate::config::InternalFormatConfig>::FORMAT {
            | Format::Bincode | Format::BincodeDeterministic => self.encode_usize(len),
            | Format::Cbor | Format::CborDeterministic => {
                cbor::encode_byte_slice_len::<_, Self::C>(self.writer(), len as u64)
            },
        }
    }

    /// Encode an enum variant index.
    ///
    /// Variant indices are always encoded as a single `u8` for Bincode format,
    /// matching the decode side which uses `u8::decode()`.
    ///
    /// # Errors
    ///
    /// Returns `EncodeError` if the encoding fails.
    #[inline(always)]
    fn encode_variant_index(
        &mut self,
        idx: u32,
    ) -> Result<(), EncodeError> {
        use crate::config::Format;
        match <Self::C as crate::config::InternalFormatConfig>::FORMAT {
            | Format::Bincode | Format::BincodeDeterministic => self.encode_u32(idx),
            | Format::Cbor | Format::CborDeterministic => {
                cbor::encode_u32::<_, Self::C>(self.writer(), idx)
            },
        }
    }
}

impl<T> crate::error_path::BincodeErrorPathCovered<1> for &mut T where
    T: crate::error_path::BincodeErrorPathCovered<1>
{
}

impl<T> Encoder for &mut T
where
    T: Encoder,
{
    type C = T::C;
    type W = T::W;

    #[inline(always)]
    fn writer(&mut self) -> &mut Self::W {
        T::writer(self)
    }

    #[inline(always)]
    fn config(&self) -> &Self::C {
        T::config(self)
    }

    #[inline(always)]
    fn encode_u8(
        &mut self,
        val: u8,
    ) -> Result<(), EncodeError> {
        T::encode_u8(self, val)
    }

    #[inline(always)]
    fn encode_u16(
        &mut self,
        val: u16,
    ) -> Result<(), EncodeError> {
        T::encode_u16(self, val)
    }

    #[inline(always)]
    fn encode_u32(
        &mut self,
        val: u32,
    ) -> Result<(), EncodeError> {
        T::encode_u32(self, val)
    }

    #[inline(always)]
    fn encode_u64(
        &mut self,
        val: u64,
    ) -> Result<(), EncodeError> {
        T::encode_u64(self, val)
    }

    #[inline(always)]
    fn encode_u128(
        &mut self,
        val: u128,
    ) -> Result<(), EncodeError> {
        T::encode_u128(self, val)
    }

    #[inline(always)]
    fn encode_usize(
        &mut self,
        val: usize,
    ) -> Result<(), EncodeError> {
        T::encode_usize(self, val)
    }

    #[inline(always)]
    fn encode_i8(
        &mut self,
        val: i8,
    ) -> Result<(), EncodeError> {
        self.encode_u8(val as u8)
    }

    #[inline(always)]
    fn encode_i16(
        &mut self,
        val: i16,
    ) -> Result<(), EncodeError> {
        T::encode_i16(self, val)
    }

    #[inline(always)]
    fn encode_i32(
        &mut self,
        val: i32,
    ) -> Result<(), EncodeError> {
        T::encode_i32(self, val)
    }

    #[inline(always)]
    fn encode_i64(
        &mut self,
        val: i64,
    ) -> Result<(), EncodeError> {
        T::encode_i64(self, val)
    }

    #[inline(always)]
    fn encode_i128(
        &mut self,
        val: i128,
    ) -> Result<(), EncodeError> {
        T::encode_i128(self, val)
    }

    #[inline(always)]
    fn encode_isize(
        &mut self,
        val: isize,
    ) -> Result<(), EncodeError> {
        T::encode_isize(self, val)
    }

    #[inline(always)]
    fn encode_f32(
        &mut self,
        val: f32,
    ) -> Result<(), EncodeError> {
        T::encode_f32(self, val)
    }

    #[inline(always)]
    fn encode_f64(
        &mut self,
        val: f64,
    ) -> Result<(), EncodeError> {
        T::encode_f64(self, val)
    }

    #[inline(always)]
    fn encode_bool(
        &mut self,
        val: bool,
    ) -> Result<(), EncodeError> {
        T::encode_bool(self, val)
    }

    #[inline(always)]
    fn encode_str(
        &mut self,
        val: &str,
    ) -> Result<(), EncodeError> {
        T::encode_str(self, val)
    }

    #[inline(always)]
    fn encode_slice_len(
        &mut self,
        len: usize,
    ) -> Result<(), EncodeError> {
        T::encode_slice_len(self, len)
    }

    #[inline(always)]
    fn encode_array_len(
        &mut self,
        len: usize,
    ) -> Result<(), EncodeError> {
        T::encode_array_len(self, len)
    }

    #[inline(always)]
    fn encode_map_len(
        &mut self,
        len: usize,
    ) -> Result<(), EncodeError> {
        T::encode_map_len(self, len)
    }

    #[inline(always)]
    fn encode_variant_index(
        &mut self,
        idx: u32,
    ) -> Result<(), EncodeError> {
        T::encode_variant_index(self, idx)
    }

    #[inline(always)]
    fn encode_byte_slice(
        &mut self,
        val: &[u8],
    ) -> Result<(), EncodeError> {
        T::encode_byte_slice(self, val)
    }

    #[inline(always)]
    fn encode_struct_header(
        &mut self,
        len: usize,
    ) -> Result<(), EncodeError> {
        T::encode_struct_header(self, len)
    }
}

/// Single-bounds-check helper for encoding `&str` / `&[u8]` in bincode format.
#[inline(always)]
#[allow(
    unsafe_code,
    clippy::arithmetic_side_effects,
    clippy::cast_possible_truncation,
    clippy::too_many_lines
)]
fn encode_bincode_bytes<E: Encoder + ?Sized>(
    encoder: &mut E,
    bytes: &[u8],
) -> Result<(), EncodeError> {
    use crate::config::Endianness;
    use crate::config::IntEncoding;

    let len = bytes.len();
    match <E::C as crate::config::InternalIntEncodingConfig>::INT_ENCODING {
        | IntEncoding::Fixed => {
            if len == 0 {
                return encoder.writer().write_u64(0);
            }
            if let Some(total) = len.checked_add(8) {
                if encoder.writer().write_fixed_size_hint(total) {
                    return Ok(());
                }
                if let Some(res) = encoder.writer().as_mut_slice_for_unchecked(total) {
                    let ptr = res?;
                    let len_u64 = len as u64;
                    let raw = match <E::C as crate::config::InternalEndianConfig>::ENDIAN {
                        | Endianness::Little => len_u64.to_le(),
                        | Endianness::Big => len_u64.to_be(),
                    };
                    // SAFETY: `as_mut_slice_for_unchecked(total)` succeeded for `8 + len` bytes.
                    unsafe {
                        core::ptr::write_unaligned(ptr.cast::<u64>(), raw);
                        core::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr.add(8), len);
                        encoder.writer().advance_unchecked(total);
                    }
                    return Ok(());
                }
            }
        },
        | IntEncoding::Variable => {
            if len == 0 {
                return encoder.writer().write_u8(0);
            }
            let hdr = if crate::utils::is_likely!(len <= 250) {
                1usize
            } else if u16::try_from(len).is_ok() {
                3usize
            } else if u32::try_from(len).is_ok() {
                5usize
            } else {
                9usize
            };
            if let Some(total) = len.checked_add(hdr) {
                if encoder.writer().write_fixed_size_hint(total) {
                    return Ok(());
                }
                if let Some(res) = encoder.writer().as_mut_slice_for_unchecked(total) {
                    let ptr = res?;
                    let endian = <E::C as crate::config::InternalEndianConfig>::ENDIAN;
                    // SAFETY: `as_mut_slice_for_unchecked(total)` succeeded for `hdr + len` bytes.
                    unsafe {
                        match hdr {
                            | 1 => *ptr = len as u8,
                            | 3 => {
                                *ptr = 251;
                                let v = match endian {
                                    | Endianness::Little => (len as u16).to_le(),
                                    | Endianness::Big => (len as u16).to_be(),
                                };
                                core::ptr::write_unaligned(ptr.add(1).cast::<u16>(), v);
                            },
                            | 5 => {
                                *ptr = 252;
                                let v = match endian {
                                    | Endianness::Little => (len as u32).to_le(),
                                    | Endianness::Big => (len as u32).to_be(),
                                };
                                core::ptr::write_unaligned(ptr.add(1).cast::<u32>(), v);
                            },
                            | _ => {
                                *ptr = 253;
                                let v = match endian {
                                    | Endianness::Little => (len as u64).to_le(),
                                    | Endianness::Big => (len as u64).to_be(),
                                };
                                core::ptr::write_unaligned(ptr.add(1).cast::<u64>(), v);
                            },
                        }
                        core::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr.add(hdr), len);
                        encoder.writer().advance_unchecked(total);
                    }
                    return Ok(());
                }
            }
        },
    }
    encoder.encode_slice_len(len)?;
    encoder.writer().write(bytes)
}

/// Fast-path helper for derived `Encode` on POD structs (zero padding, native endian, no invalid bit patterns).
#[doc(hidden)]
#[inline(always)]
#[allow(unsafe_code)]
pub fn try_encode_pod<E: Encoder, T>(
    encoder: &mut E,
    val: &T,
    pod_fixed: bool,
    pod_varint: bool,
) -> Option<Result<(), EncodeError>> {
    let sz = core::mem::size_of::<T>();
    if !crate::utils::is_pod_bulk_copy::<E::C>(pod_fixed, pod_varint, sz) {
        return None;
    }
    if encoder.writer().write_fixed_size_hint(sz) {
        return Some(Ok(()));
    }
    // SAFETY: `is_pod_bulk_copy` verified `T` has no padding and matches wire format/endianness.
    let bytes =
        unsafe { core::slice::from_raw_parts(core::ptr::from_ref::<T>(val).cast::<u8>(), sz) };
    Some(encoder.writer().write(bytes))
}

/// Fast-path helper for derived `Encode` on fixed-wire-size structs.
/// Handles `SizeWriter` in O(1) and `SliceWriter`/`VecWriter` with a single bounds check.
#[doc(hidden)]
#[inline(always)]
#[allow(unsafe_code)]
pub fn try_encode_fixed<E: Encoder, F>(
    encoder: &mut E,
    fixed: Option<usize>,
    varint: Option<usize>,
    f: F,
) -> Option<Result<(), EncodeError>>
where
    F: FnOnce(&mut EncoderImpl<write::UncheckedSliceWriter, E::C>) -> Result<(), EncodeError>,
{
    let sz = crate::utils::fixed_wire_size::<E::C>(fixed, varint)?;
    if encoder.writer().write_fixed_size_hint(sz) {
        return Some(Ok(()));
    }
    if sz > 1
        && let Some(res) = encoder.writer().as_mut_slice_for_unchecked(sz)
    {
        let ptr = match res {
            | Ok(p) => p,
            | Err(e) => return Some(Err(e)),
        };
        // SAFETY: `as_mut_slice_for_unchecked(sz)` succeeded and `f` encodes
        // a fixed-size type of exactly `sz` bytes.
        let mut unchecked_enc = EncoderImpl::new(
            unsafe { write::UncheckedSliceWriter::new(ptr) },
            *encoder.config(),
        );
        if let Err(e) = f(&mut unchecked_enc) {
            return Some(Err(e));
        }
        // SAFETY: `f` succeeded and wrote `sz` bytes.
        unsafe { encoder.writer().advance_unchecked(sz) };
        return Some(Ok(()));
    }
    None
}

/// Minimum slice length for which chunked varint encoding pays for itself.
pub(crate) const VARINT_BATCH_MIN_LEN: usize = 64;

/// Encodes `slice` in chunks straight into the destination's spare capacity when elements have
/// a bounded varint wire size [`Encode::__VARINT_MAX_SIZE`].
#[inline(never)]
#[allow(unsafe_code)]
pub(crate) fn encode_varint_slice_chunked<T: Encode, E: Encoder>(
    slice: &[T],
    encoder: &mut E,
) -> Result<(), EncodeError> {
    const CHUNK_TARGET_BYTES: usize = 4608;
    const MAX_CHUNK_ELEM_SIZE: usize = 256;

    let Some(max_elem) =
        <T as Encode>::__VARINT_MAX_SIZE.filter(|&m| m > 0 && m <= MAX_CHUNK_ELEM_SIZE)
    else {
        for item in slice {
            item.encode(encoder)?;
        }
        return Ok(());
    };

    let chunk_elems = (CHUNK_TARGET_BYTES / max_elem).clamp(16, 512);

    #[cfg(debug_assertions)]
    let mut written = 0usize;

    let mut rest = slice;
    while !rest.is_empty() {
        let take = chunk_elems.min(rest.len());
        let Some((chunk, tail)) = rest.split_at_checked(take) else {
            break;
        };
        let Some(reserve_bytes) = take.checked_mul(max_elem) else {
            break;
        };
        let Some(Ok(ptr)) = encoder.writer().as_mut_slice_for_unchecked(reserve_bytes) else {
            break;
        };

        // SAFETY: `reserve_bytes = take * max_elem` bytes were reserved and `max_elem` bounds every element.
        let mut chunked = EncoderImpl::new(
            unsafe { write::UncheckedSliceWriter::new(ptr) },
            *encoder.config(),
        );
        for item in chunk {
            item.encode(&mut chunked)?;
        }
        // SAFETY: `chunked.writer().ptr` stays within `[ptr, ptr + reserve_bytes]`.
        let used = unsafe { chunked.writer().ptr.offset_from_unsigned(ptr) };
        // SAFETY: `used` bytes at `ptr` were initialized.
        unsafe { encoder.writer().advance_unchecked(used) };

        #[cfg(debug_assertions)]
        {
            written = written.saturating_add(used);
        }
        rest = tail;
    }

    #[cfg(debug_assertions)]
    if rest.is_empty()
        && let Some(expected) = <T as Encode>::__varint_slice_len(slice)
    {
        debug_assert_eq!(
            expected, written,
            "chunked varint encoding produced {written} bytes"
        );
    }

    for item in rest {
        item.encode(encoder)?;
    }
    Ok(())
}

/// Fast-path helper for derived `Encode` on structs with a bounded varint wire size.
#[doc(hidden)]
#[inline(always)]
#[allow(unsafe_code)]
pub fn try_encode_varint_bounded<E: Encoder, F>(
    encoder: &mut E,
    max_size: Option<usize>,
    f: F,
) -> Option<Result<(), EncodeError>>
where
    F: FnOnce(&mut EncoderImpl<write::UncheckedSliceWriter, E::C>) -> Result<(), EncodeError>,
{
    if !<E::W as write::Writer>::SUPPORTS_CONTIGUOUS_UNCHECKED
        || !matches!(
            <E::C as crate::config::InternalFormatConfig>::FORMAT,
            crate::config::Format::Bincode | crate::config::Format::BincodeDeterministic
        )
        || !matches!(
            <E::C as crate::config::InternalIntEncodingConfig>::INT_ENCODING,
            crate::config::IntEncoding::Variable
        )
    {
        return None;
    }
    let max_sz = max_size?;
    if max_sz <= 1 || max_sz > 4096 {
        return None;
    }
    let res = encoder.writer().as_mut_slice_for_unchecked(max_sz)?;
    let ptr = match res {
        | Ok(p) => p,
        | Err(e) => return Some(Err(e)),
    };
    // SAFETY: `as_mut_slice_for_unchecked(max_sz)` succeeded and `max_sz` bounds the encoded bytes.
    let mut unchecked_enc = EncoderImpl::new(
        unsafe { write::UncheckedSliceWriter::new(ptr) },
        *encoder.config(),
    );
    if let Err(e) = f(&mut unchecked_enc) {
        return Some(Err(e));
    }
    // SAFETY: `unchecked_enc.writer().ptr` stays within `[ptr, ptr + max_sz]`.
    let used = unsafe { unchecked_enc.writer().ptr.offset_from_unsigned(ptr) };
    // SAFETY: `used` bytes at `ptr` were initialized.
    unsafe { encoder.writer().advance_unchecked(used) };
    Some(Ok(()))
}

/// Encode the variant of the given option. Will not encode the option itself.
///
/// # Errors
///
/// Returns `EncodeError` if the encoding fails.
#[inline(always)]
pub(crate) fn encode_option_variant<E: Encoder, T>(
    encoder: &mut E,
    value: Option<&T>,
) -> Result<(), EncodeError> {
    E::assert_covered();
    match value {
        | None => 0u8.encode(encoder),
        | Some(_) => 1u8.encode(encoder),
    }
}

/// Encodes the length of any slice, container, etc into the given encoder
///
/// # Errors
///
/// Returns `EncodeError` if the encoding fails.
#[inline(always)]
pub(crate) fn encode_slice_len<E: Encoder>(
    encoder: &mut E,
    len: usize,
) -> Result<(), EncodeError> {
    E::assert_covered();
    encoder.encode_slice_len(len)
}
