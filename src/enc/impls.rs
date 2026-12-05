#![allow(unsafe_code)]
use super::Encode;
use super::Encoder;
use super::write::Writer;
use crate::error::EncodeError;
use core::cell::Cell;
use core::cell::RefCell;
use core::cmp::Reverse;
use core::marker::PhantomData;
use core::num::NonZeroI8;
use core::num::NonZeroI16;
use core::num::NonZeroI32;
use core::num::NonZeroI64;
use core::num::NonZeroI128;
use core::num::NonZeroIsize;
use core::num::NonZeroU8;
use core::num::NonZeroU16;
use core::num::NonZeroU32;
use core::num::NonZeroU64;
use core::num::NonZeroU128;
use core::num::NonZeroUsize;
use core::num::Wrapping;
use core::ops::Bound;
use core::ops::Range;
use core::ops::RangeInclusive;
use core::time::Duration;

impl Encode for () {
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> = Some(0);
    const __FIXED_SIZE_BINCODE_VARINT: Option<usize> = Some(0);
    const __VARINT_MAX_SIZE: Option<usize> = Some(0);

    #[inline(always)]
    fn encode<E: Encoder>(
        &self,
        _: &mut E,
    ) -> Result<(), EncodeError> {
        Ok(())
    }
}

impl<T> Encode for PhantomData<T> {
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> = Some(0);
    const __FIXED_SIZE_BINCODE_VARINT: Option<usize> = Some(0);
    const __VARINT_MAX_SIZE: Option<usize> = Some(0);

    #[inline(always)]
    fn encode<E: Encoder>(
        &self,
        _: &mut E,
    ) -> Result<(), EncodeError> {
        Ok(())
    }
}

impl Encode for bool {
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> = Some(1);
    const __FIXED_SIZE_BINCODE_VARINT: Option<usize> = Some(1);
    const __VARINT_MAX_SIZE: Option<usize> = Some(1);

    #[inline(always)]
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        encoder.encode_bool(*self)
    }
}

impl Encode for u8 {
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> = Some(1);
    const __FIXED_SIZE_BINCODE_VARINT: Option<usize> = Some(1);
    const __IS_POD_NATIVE_FIXED: bool = true;
    const __IS_POD_NATIVE_VARINT: bool = true;
    const __VARINT_MAX_SIZE: Option<usize> = Some(1);

    #[inline(always)]
    fn __varint_slice_len(slice: &[Self]) -> Option<usize> {
        crate::varint::varint_slice_len(slice)
    }

    #[inline(always)]
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        encoder.encode_u8(*self)
    }
}

impl Encode for NonZeroU8 {
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> = Some(1);
    const __FIXED_SIZE_BINCODE_VARINT: Option<usize> = Some(1);
    const __VARINT_MAX_SIZE: Option<usize> = Some(1);

    #[inline(always)]
    fn __varint_slice_len(slice: &[Self]) -> Option<usize> {
        crate::varint::varint_slice_len(slice)
    }

    #[inline(always)]
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        self.get().encode(encoder)
    }
}

impl Encode for u16 {
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> = Some(2);
    const __IS_POD_NATIVE_FIXED: bool = true;
    const __VARINT_MAX_SIZE: Option<usize> = Some(3);

    #[inline(always)]
    fn __varint_slice_len(slice: &[Self]) -> Option<usize> {
        crate::varint::varint_slice_len(slice)
    }

    #[inline(always)]
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        encoder.encode_u16(*self)
    }
}

impl Encode for NonZeroU16 {
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> = Some(2);
    const __VARINT_MAX_SIZE: Option<usize> = Some(3);

    #[inline(always)]
    fn __varint_slice_len(slice: &[Self]) -> Option<usize> {
        crate::varint::varint_slice_len(slice)
    }

    #[inline(always)]
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        self.get().encode(encoder)
    }
}

impl Encode for u32 {
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> = Some(4);
    const __IS_POD_NATIVE_FIXED: bool = true;
    const __VARINT_MAX_SIZE: Option<usize> = Some(5);

    #[inline(always)]
    fn __varint_slice_len(slice: &[Self]) -> Option<usize> {
        crate::varint::varint_slice_len(slice)
    }

    #[inline(always)]
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        encoder.encode_u32(*self)
    }
}

impl Encode for NonZeroU32 {
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> = Some(4);
    const __VARINT_MAX_SIZE: Option<usize> = Some(5);

    #[inline(always)]
    fn __varint_slice_len(slice: &[Self]) -> Option<usize> {
        crate::varint::varint_slice_len(slice)
    }

    #[inline(always)]
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        self.get().encode(encoder)
    }
}

impl Encode for u64 {
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> = Some(8);
    const __IS_POD_NATIVE_FIXED: bool = true;
    const __VARINT_MAX_SIZE: Option<usize> = Some(9);

    #[inline(always)]
    fn __varint_slice_len(slice: &[Self]) -> Option<usize> {
        crate::varint::varint_slice_len(slice)
    }

    #[inline(always)]
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        encoder.encode_u64(*self)
    }
}

impl Encode for NonZeroU64 {
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> = Some(8);
    const __VARINT_MAX_SIZE: Option<usize> = Some(9);

    #[inline(always)]
    fn __varint_slice_len(slice: &[Self]) -> Option<usize> {
        crate::varint::varint_slice_len(slice)
    }

    #[inline(always)]
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        self.get().encode(encoder)
    }
}

impl Encode for u128 {
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> = Some(16);
    const __IS_POD_NATIVE_FIXED: bool = true;
    const __VARINT_MAX_SIZE: Option<usize> = Some(17);

    #[inline(always)]
    fn __varint_slice_len(slice: &[Self]) -> Option<usize> {
        crate::varint::varint_slice_len(slice)
    }

    #[inline(always)]
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        encoder.encode_u128(*self)
    }
}

impl Encode for NonZeroU128 {
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> = Some(16);
    const __VARINT_MAX_SIZE: Option<usize> = Some(17);

    #[inline(always)]
    fn __varint_slice_len(slice: &[Self]) -> Option<usize> {
        crate::varint::varint_slice_len(slice)
    }

    #[inline(always)]
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        self.get().encode(encoder)
    }
}

impl Encode for usize {
    const __FIXED_SIZE_BINCODE_FIXED: Option<Self> = Some(8);
    const __VARINT_MAX_SIZE: Option<Self> = Some(9);

    #[inline(always)]
    fn __varint_slice_len(slice: &[Self]) -> Option<usize> {
        crate::varint::varint_slice_len(slice)
    }

    #[inline(always)]
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        encoder.encode_usize(*self)
    }
}

impl Encode for NonZeroUsize {
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> = Some(8);
    const __VARINT_MAX_SIZE: Option<usize> = Some(9);

    #[inline(always)]
    fn __varint_slice_len(slice: &[Self]) -> Option<usize> {
        crate::varint::varint_slice_len(slice)
    }

    #[inline(always)]
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        self.get().encode(encoder)
    }
}

impl Encode for i8 {
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> = Some(1);
    const __FIXED_SIZE_BINCODE_VARINT: Option<usize> = Some(1);
    const __IS_POD_NATIVE_FIXED: bool = true;
    const __IS_POD_NATIVE_VARINT: bool = true;
    const __VARINT_MAX_SIZE: Option<usize> = Some(1);

    #[inline(always)]
    fn __varint_slice_len(slice: &[Self]) -> Option<usize> {
        crate::varint::varint_slice_len(slice)
    }

    #[inline(always)]
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        encoder.encode_i8(*self)
    }
}

impl Encode for NonZeroI8 {
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> = Some(1);
    const __FIXED_SIZE_BINCODE_VARINT: Option<usize> = Some(1);
    const __VARINT_MAX_SIZE: Option<usize> = Some(1);

    #[inline(always)]
    fn __varint_slice_len(slice: &[Self]) -> Option<usize> {
        crate::varint::varint_slice_len(slice)
    }

    #[inline(always)]
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        self.get().encode(encoder)
    }
}

impl Encode for i16 {
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> = Some(2);
    const __IS_POD_NATIVE_FIXED: bool = true;
    const __VARINT_MAX_SIZE: Option<usize> = Some(3);

    #[inline(always)]
    fn __varint_slice_len(slice: &[Self]) -> Option<usize> {
        crate::varint::varint_slice_len(slice)
    }

    #[inline(always)]
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        encoder.encode_i16(*self)
    }
}

impl Encode for NonZeroI16 {
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> = Some(2);
    const __VARINT_MAX_SIZE: Option<usize> = Some(3);

    #[inline(always)]
    fn __varint_slice_len(slice: &[Self]) -> Option<usize> {
        crate::varint::varint_slice_len(slice)
    }

    #[inline(always)]
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        self.get().encode(encoder)
    }
}

impl Encode for i32 {
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> = Some(4);
    const __IS_POD_NATIVE_FIXED: bool = true;
    const __VARINT_MAX_SIZE: Option<usize> = Some(5);

    #[inline(always)]
    fn __varint_slice_len(slice: &[Self]) -> Option<usize> {
        crate::varint::varint_slice_len(slice)
    }

    #[inline(always)]
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        encoder.encode_i32(*self)
    }
}

impl Encode for NonZeroI32 {
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> = Some(4);
    const __VARINT_MAX_SIZE: Option<usize> = Some(5);

    #[inline(always)]
    fn __varint_slice_len(slice: &[Self]) -> Option<usize> {
        crate::varint::varint_slice_len(slice)
    }

    #[inline(always)]
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        self.get().encode(encoder)
    }
}

impl Encode for i64 {
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> = Some(8);
    const __IS_POD_NATIVE_FIXED: bool = true;
    const __VARINT_MAX_SIZE: Option<usize> = Some(9);

    #[inline(always)]
    fn __varint_slice_len(slice: &[Self]) -> Option<usize> {
        crate::varint::varint_slice_len(slice)
    }

    #[inline(always)]
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        encoder.encode_i64(*self)
    }
}

impl Encode for NonZeroI64 {
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> = Some(8);
    const __VARINT_MAX_SIZE: Option<usize> = Some(9);

    #[inline(always)]
    fn __varint_slice_len(slice: &[Self]) -> Option<usize> {
        crate::varint::varint_slice_len(slice)
    }

    #[inline(always)]
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        self.get().encode(encoder)
    }
}

impl Encode for i128 {
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> = Some(16);
    const __IS_POD_NATIVE_FIXED: bool = true;
    const __VARINT_MAX_SIZE: Option<usize> = Some(17);

    #[inline(always)]
    fn __varint_slice_len(slice: &[Self]) -> Option<usize> {
        crate::varint::varint_slice_len(slice)
    }

    #[inline(always)]
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        encoder.encode_i128(*self)
    }
}

impl Encode for NonZeroI128 {
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> = Some(16);
    const __VARINT_MAX_SIZE: Option<usize> = Some(17);

    #[inline(always)]
    fn __varint_slice_len(slice: &[Self]) -> Option<usize> {
        crate::varint::varint_slice_len(slice)
    }

    #[inline(always)]
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        self.get().encode(encoder)
    }
}

impl Encode for isize {
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> = Some(8);
    const __VARINT_MAX_SIZE: Option<usize> = Some(9);

    #[inline(always)]
    fn __varint_slice_len(slice: &[Self]) -> Option<usize> {
        crate::varint::varint_slice_len(slice)
    }

    #[inline(always)]
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        encoder.encode_isize(*self)
    }
}

impl Encode for NonZeroIsize {
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> = Some(8);
    const __VARINT_MAX_SIZE: Option<usize> = Some(9);

    #[inline(always)]
    fn __varint_slice_len(slice: &[Self]) -> Option<usize> {
        crate::varint::varint_slice_len(slice)
    }

    #[inline(always)]
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        self.get().encode(encoder)
    }
}

impl Encode for f32 {
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> = Some(4);
    const __FIXED_SIZE_BINCODE_VARINT: Option<usize> = Some(4);
    const __IS_POD_NATIVE_FIXED: bool = true;
    const __IS_POD_NATIVE_VARINT: bool = true;
    const __VARINT_MAX_SIZE: Option<usize> = Some(4);

    #[inline(always)]
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        encoder.encode_f32(*self)
    }
}

impl Encode for f64 {
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> = Some(8);
    const __FIXED_SIZE_BINCODE_VARINT: Option<usize> = Some(8);
    const __IS_POD_NATIVE_FIXED: bool = true;
    const __IS_POD_NATIVE_VARINT: bool = true;
    const __VARINT_MAX_SIZE: Option<usize> = Some(8);

    #[inline(always)]
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        encoder.encode_f64(*self)
    }
}

impl<T: Encode> Encode for Wrapping<T> {
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> = T::__FIXED_SIZE_BINCODE_FIXED;
    const __FIXED_SIZE_BINCODE_VARINT: Option<usize> = T::__FIXED_SIZE_BINCODE_VARINT;
    const __VARINT_MAX_SIZE: Option<usize> = T::__VARINT_MAX_SIZE;

    #[inline(always)]
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        self.0.encode(encoder)
    }
}

impl<T: Encode> Encode for Reverse<T> {
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> = T::__FIXED_SIZE_BINCODE_FIXED;
    const __FIXED_SIZE_BINCODE_VARINT: Option<usize> = T::__FIXED_SIZE_BINCODE_VARINT;
    const __VARINT_MAX_SIZE: Option<usize> = T::__VARINT_MAX_SIZE;

    #[inline(always)]
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        self.0.encode(encoder)
    }
}

impl Encode for char {
    const __VARINT_MAX_SIZE: Option<usize> = Some(4);

    #[inline(always)]
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        encode_utf8(encoder.writer(), *self)
    }
}

impl<T> Encode for [T]
where
    T: Encode,
{
    #[inline(always)]
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        let is_u8 = unty::type_equal::<T, u8>() || unty::type_equal::<T, i8>();
        if is_u8 {
            // SAFETY: self is [T], and T is u8/i8, so it's safe to cast to [u8]
            let bytes =
                unsafe { core::slice::from_raw_parts(self.as_ptr().cast::<u8>(), self.len()) };
            return encoder.encode_byte_slice(bytes);
        }

        super::encode_slice_len(encoder, self.len())?;
        if self.is_empty() {
            return Ok(());
        }

        if crate::utils::is_pod_bulk_copy::<E::C>(
            T::__IS_POD_NATIVE_FIXED,
            T::__IS_POD_NATIVE_VARINT,
            core::mem::size_of::<T>(),
        ) {
            let bytes_to_copy = core::mem::size_of_val(self);
            if encoder.writer().write_fixed_size_hint(bytes_to_copy) {
                return Ok(());
            }
            // SAFETY: `is_pod_bulk_copy` verified `T` has no padding and matches wire format/endianness.
            unsafe {
                let slice_ptr = self.as_ptr().cast::<u8>();
                let slice = core::slice::from_raw_parts(slice_ptr, bytes_to_copy);
                encoder.writer().write(slice)?;
            }
            return Ok(());
        }

        if let Some(elem_size) = crate::utils::fixed_wire_size::<E::C>(
            T::__FIXED_SIZE_BINCODE_FIXED,
            T::__FIXED_SIZE_BINCODE_VARINT,
        ) && let Some(total) = self.len().checked_mul(elem_size)
        {
            if encoder.writer().write_fixed_size_hint(total) {
                return Ok(());
            }
            if let Some(res) = encoder.writer().as_mut_slice_for_unchecked(total) {
                let ptr = res?;
                // SAFETY: `as_mut_slice_for_unchecked(total)` succeeded, and each element
                // writes exactly `elem_size` bytes, so `total` bytes are initialized.
                let mut unchecked_enc = crate::enc::EncoderImpl::new(
                    unsafe { crate::enc::write::UncheckedSliceWriter::new(ptr) },
                    *encoder.config(),
                );
                for item in self {
                    item.encode(&mut unchecked_enc)?;
                }
                // SAFETY: all `total` bytes were written by `unchecked_enc`.
                unsafe { encoder.writer().advance_unchecked(total) };
                return Ok(());
            }
        } else if matches!(
            <E::C as crate::config::InternalFormatConfig>::FORMAT,
            crate::config::Format::Bincode | crate::config::Format::BincodeDeterministic
        ) && matches!(
            <E::C as crate::config::InternalIntEncodingConfig>::INT_ENCODING,
            crate::config::IntEncoding::Variable
        ) {
            if <E::W as Writer>::IS_SIZE_WRITER
                && let Some(total) = <T as Encode>::__varint_slice_len(self)
            {
                encoder.writer().write_fixed_size_hint(total);
                return Ok(());
            }
            if <E::W as Writer>::SUPPORTS_CONTIGUOUS_UNCHECKED
                && <T as Encode>::__VARINT_MAX_SIZE.is_some()
                && self.len() >= super::VARINT_BATCH_MIN_LEN
            {
                return super::encode_varint_slice_chunked(self, encoder);
            }
        }

        for item in self {
            item.encode(encoder)?;
        }
        Ok(())
    }
}

const TAG_CONT: u8 = 0b1000_0000;
const TAG_TWO_B: u8 = 0b1100_0000;
const TAG_THREE_B: u8 = 0b1110_0000;
const TAG_FOUR_B: u8 = 0b1111_0000;
const MAX_ONE_B: u32 = 0x80;
const MAX_TWO_B: u32 = 0x800;
const MAX_THREE_B: u32 = 0x10000;

#[inline(always)]
fn encode_utf8(
    writer: &mut impl Writer,
    c: char,
) -> Result<(), EncodeError> {
    let code = c as u32;

    if code < MAX_ONE_B {
        writer.write_u8(c as u8)
    } else if code < MAX_TWO_B {
        let mut buf = [0u8; 2];
        buf[0] = ((code >> 6) & 0x1F) as u8 | TAG_TWO_B;
        buf[1] = (code & 0x3F) as u8 | TAG_CONT;
        writer.write(&buf)
    } else if code < MAX_THREE_B {
        let mut buf = [0u8; 3];
        buf[0] = ((code >> 12) & 0x0F) as u8 | TAG_THREE_B;
        buf[1] = ((code >> 6) & 0x3F) as u8 | TAG_CONT;
        buf[2] = (code & 0x3F) as u8 | TAG_CONT;
        writer.write(&buf)
    } else {
        let mut buf = [0u8; 4];
        buf[0] = ((code >> 18) & 0x07) as u8 | TAG_FOUR_B;
        buf[1] = ((code >> 12) & 0x3F) as u8 | TAG_CONT;
        buf[2] = ((code >> 6) & 0x3F) as u8 | TAG_CONT;
        buf[3] = (code & 0x3F) as u8 | TAG_CONT;
        writer.write(&buf)
    }
}

impl Encode for str {
    #[inline(always)]
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        encoder.encode_str(self)
    }
}

impl<T, const N: usize> Encode for [T; N]
where
    T: Encode,
{
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> =
        crate::utils::mul_fixed_size(T::__FIXED_SIZE_BINCODE_FIXED, N);
    const __FIXED_SIZE_BINCODE_VARINT: Option<usize> =
        crate::utils::mul_fixed_size(T::__FIXED_SIZE_BINCODE_VARINT, N);
    const __IS_POD_NATIVE_FIXED: bool = T::__IS_POD_NATIVE_FIXED;
    const __IS_POD_NATIVE_VARINT: bool = T::__IS_POD_NATIVE_VARINT;
    const __VARINT_MAX_SIZE: Option<usize> = crate::utils::mul_fixed_size(T::__VARINT_MAX_SIZE, N);

    #[inline(always)]
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        let is_u8 = unty::type_equal::<T, u8>() || unty::type_equal::<T, i8>();
        let is_bincode = matches!(
            <E::C as crate::config::InternalFormatConfig>::FORMAT,
            crate::config::Format::Bincode | crate::config::Format::BincodeDeterministic
        );

        if is_u8 && !is_bincode {
            // SAFETY: self is [T; N], T is u8/i8, so it's safe to cast to [u8]
            let bytes = unsafe { core::slice::from_raw_parts(self.as_ptr().cast::<u8>(), N) };
            return encoder.encode_byte_slice(bytes);
        }

        if crate::utils::is_pod_bulk_copy::<E::C>(
            T::__IS_POD_NATIVE_FIXED,
            T::__IS_POD_NATIVE_VARINT,
            core::mem::size_of::<T>(),
        ) {
            let bytes_to_copy = N * core::mem::size_of::<T>();
            if encoder.writer().write_fixed_size_hint(bytes_to_copy) {
                return Ok(());
            }
            // SAFETY: `is_pod_bulk_copy` verified `T` has no padding and matches wire format/endianness.
            unsafe {
                let slice_ptr = self.as_ptr().cast::<u8>();
                let slice = core::slice::from_raw_parts(slice_ptr, bytes_to_copy);
                encoder.writer().write(slice)?;
            }
            return Ok(());
        }
        if !is_bincode {
            encoder.encode_array_len(N)?;
        } else if N > 0
            && let Some(elem_size) = crate::utils::fixed_wire_size::<E::C>(
                T::__FIXED_SIZE_BINCODE_FIXED,
                T::__FIXED_SIZE_BINCODE_VARINT,
            )
            && let Some(total) = N.checked_mul(elem_size)
        {
            if encoder.writer().write_fixed_size_hint(total) {
                return Ok(());
            }
            if let Some(res) = encoder.writer().as_mut_slice_for_unchecked(total) {
                let ptr = res?;
                // SAFETY: `as_mut_slice_for_unchecked(total)` succeeded, and each element
                // writes exactly `elem_size` bytes.
                let mut unchecked_enc = crate::enc::EncoderImpl::new(
                    unsafe { crate::enc::write::UncheckedSliceWriter::new(ptr) },
                    *encoder.config(),
                );
                for item in self {
                    item.encode(&mut unchecked_enc)?;
                }
                // SAFETY: all `total` bytes were written by `unchecked_enc`.
                unsafe { encoder.writer().advance_unchecked(total) };
                return Ok(());
            }
        } else if is_bincode
            && N > 0
            && matches!(
                <E::C as crate::config::InternalIntEncodingConfig>::INT_ENCODING,
                crate::config::IntEncoding::Variable
            )
        {
            if <E::W as Writer>::IS_SIZE_WRITER
                && let Some(total) = <T as Encode>::__varint_slice_len(self)
            {
                encoder.writer().write_fixed_size_hint(total);
                return Ok(());
            }
            if <E::W as Writer>::SUPPORTS_CONTIGUOUS_UNCHECKED
                && <T as Encode>::__VARINT_MAX_SIZE.is_some()
                && N >= super::VARINT_BATCH_MIN_LEN
            {
                return super::encode_varint_slice_chunked(self, encoder);
            }
        }
        for item in self {
            item.encode(encoder)?;
        }
        Ok(())
    }
}

impl<T> Encode for Option<T>
where
    T: Encode,
{
    const __VARINT_MAX_SIZE: Option<usize> =
        crate::utils::add_fixed_size(Some(1), T::__VARINT_MAX_SIZE);

    #[inline(always)]
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        match self {
            | None => 0u8.encode(encoder),
            | Some(val) => {
                if let Some(res) = super::try_encode_fixed(
                    encoder,
                    crate::utils::add_fixed_size(Some(1), T::__FIXED_SIZE_BINCODE_FIXED),
                    crate::utils::add_fixed_size(Some(1), T::__FIXED_SIZE_BINCODE_VARINT),
                    |encoder| {
                        1u8.encode(encoder)?;
                        val.encode(encoder)
                    },
                ) {
                    return res;
                }
                if let Some(res) =
                    super::try_encode_varint_bounded(encoder, Self::__VARINT_MAX_SIZE, |encoder| {
                        1u8.encode(encoder)?;
                        val.encode(encoder)
                    })
                {
                    return res;
                }
                1u8.encode(encoder)?;
                val.encode(encoder)
            },
        }
    }
}

impl<T, U> Encode for Result<T, U>
where
    T: Encode,
    U: Encode,
{
    const __VARINT_MAX_SIZE: Option<usize> = match (T::__VARINT_MAX_SIZE, U::__VARINT_MAX_SIZE) {
        | (Some(a), Some(b)) => {
            crate::utils::add_fixed_size(Some(1), Some(if a > b { a } else { b }))
        },
        | _ => None,
    };

    #[inline(always)]
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        match self {
            | Ok(val) => {
                if let Some(res) = super::try_encode_fixed(
                    encoder,
                    crate::utils::add_fixed_size(Some(4), T::__FIXED_SIZE_BINCODE_FIXED),
                    crate::utils::add_fixed_size(Some(1), T::__FIXED_SIZE_BINCODE_VARINT),
                    |encoder| {
                        0u32.encode(encoder)?;
                        val.encode(encoder)
                    },
                ) {
                    return res;
                }
                if let Some(res) = super::try_encode_varint_bounded(
                    encoder,
                    crate::utils::add_fixed_size(Some(1), T::__VARINT_MAX_SIZE),
                    |encoder| {
                        0u32.encode(encoder)?;
                        val.encode(encoder)
                    },
                ) {
                    return res;
                }
                encoder.encode_variant_index(0)?;
                val.encode(encoder)
            },
            | Err(err) => {
                if let Some(res) = super::try_encode_fixed(
                    encoder,
                    crate::utils::add_fixed_size(Some(4), U::__FIXED_SIZE_BINCODE_FIXED),
                    crate::utils::add_fixed_size(Some(1), U::__FIXED_SIZE_BINCODE_VARINT),
                    |encoder| {
                        1u32.encode(encoder)?;
                        err.encode(encoder)
                    },
                ) {
                    return res;
                }
                if let Some(res) = super::try_encode_varint_bounded(
                    encoder,
                    crate::utils::add_fixed_size(Some(1), U::__VARINT_MAX_SIZE),
                    |encoder| {
                        1u32.encode(encoder)?;
                        err.encode(encoder)
                    },
                ) {
                    return res;
                }
                encoder.encode_variant_index(1)?;
                err.encode(encoder)
            },
        }
    }
}

impl<T> Encode for Cell<T>
where
    T: Encode + Copy,
{
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> = T::__FIXED_SIZE_BINCODE_FIXED;
    const __FIXED_SIZE_BINCODE_VARINT: Option<usize> = T::__FIXED_SIZE_BINCODE_VARINT;
    const __VARINT_MAX_SIZE: Option<usize> = T::__VARINT_MAX_SIZE;

    #[inline(always)]
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        T::encode(&self.get(), encoder)
    }
}

impl<T> Encode for RefCell<T>
where
    T: Encode + ?Sized,
{
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> = T::__FIXED_SIZE_BINCODE_FIXED;
    const __FIXED_SIZE_BINCODE_VARINT: Option<usize> = T::__FIXED_SIZE_BINCODE_VARINT;
    const __VARINT_MAX_SIZE: Option<usize> = T::__VARINT_MAX_SIZE;

    #[inline(always)]
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        let borrow_guard = self.try_borrow().map_err(|e| {
            crate::error::cold_encode_error_ref_cell_already_borrowed::<()>(
                e,
                core::any::type_name::<Self>(),
            )
            .unwrap_err()
        })?;
        T::encode(&borrow_guard, encoder)
    }
}

impl Encode for Duration {
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> = Some(12);
    const __VARINT_MAX_SIZE: Option<usize> = Some(14);

    #[inline(always)]
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        if let Some(res) = super::try_encode_fixed(
            encoder,
            Self::__FIXED_SIZE_BINCODE_FIXED,
            Self::__FIXED_SIZE_BINCODE_VARINT,
            |encoder| {
                self.as_secs().encode(encoder)?;
                self.subsec_nanos().encode(encoder)
            },
        ) {
            return res;
        }
        if let Some(res) =
            super::try_encode_varint_bounded(encoder, Self::__VARINT_MAX_SIZE, |encoder| {
                self.as_secs().encode(encoder)?;
                self.subsec_nanos().encode(encoder)
            })
        {
            return res;
        }
        self.as_secs().encode(encoder)?;
        self.subsec_nanos().encode(encoder)?;
        Ok(())
    }
}

impl<T> Encode for Range<T>
where
    T: Encode,
{
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> =
        crate::utils::mul_fixed_size(T::__FIXED_SIZE_BINCODE_FIXED, 2);
    const __FIXED_SIZE_BINCODE_VARINT: Option<usize> =
        crate::utils::mul_fixed_size(T::__FIXED_SIZE_BINCODE_VARINT, 2);
    const __VARINT_MAX_SIZE: Option<usize> = crate::utils::mul_fixed_size(T::__VARINT_MAX_SIZE, 2);

    #[inline(always)]
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        if let Some(res) = super::try_encode_fixed(
            encoder,
            Self::__FIXED_SIZE_BINCODE_FIXED,
            Self::__FIXED_SIZE_BINCODE_VARINT,
            |encoder| {
                self.start.encode(encoder)?;
                self.end.encode(encoder)
            },
        ) {
            return res;
        }
        if let Some(res) =
            super::try_encode_varint_bounded(encoder, Self::__VARINT_MAX_SIZE, |encoder| {
                self.start.encode(encoder)?;
                self.end.encode(encoder)
            })
        {
            return res;
        }
        self.start.encode(encoder)?;
        self.end.encode(encoder)?;
        Ok(())
    }
}

impl<T> Encode for RangeInclusive<T>
where
    T: Encode,
{
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> =
        crate::utils::mul_fixed_size(T::__FIXED_SIZE_BINCODE_FIXED, 2);
    const __FIXED_SIZE_BINCODE_VARINT: Option<usize> =
        crate::utils::mul_fixed_size(T::__FIXED_SIZE_BINCODE_VARINT, 2);
    const __VARINT_MAX_SIZE: Option<usize> = crate::utils::mul_fixed_size(T::__VARINT_MAX_SIZE, 2);

    #[inline(always)]
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        if let Some(res) = super::try_encode_fixed(
            encoder,
            Self::__FIXED_SIZE_BINCODE_FIXED,
            Self::__FIXED_SIZE_BINCODE_VARINT,
            |encoder| {
                self.start().encode(encoder)?;
                self.end().encode(encoder)
            },
        ) {
            return res;
        }
        if let Some(res) =
            super::try_encode_varint_bounded(encoder, Self::__VARINT_MAX_SIZE, |encoder| {
                self.start().encode(encoder)?;
                self.end().encode(encoder)
            })
        {
            return res;
        }
        self.start().encode(encoder)?;
        self.end().encode(encoder)?;
        Ok(())
    }
}

impl<T> Encode for Bound<T>
where
    T: Encode,
{
    const __VARINT_MAX_SIZE: Option<usize> =
        crate::utils::add_fixed_size(Some(1), T::__VARINT_MAX_SIZE);

    #[inline(always)]
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        match self {
            | Self::Unbounded => {
                0u32.encode(encoder)?;
            },
            | Self::Included(val) => {
                if let Some(res) = super::try_encode_fixed(
                    encoder,
                    crate::utils::add_fixed_size(Some(4), T::__FIXED_SIZE_BINCODE_FIXED),
                    crate::utils::add_fixed_size(Some(1), T::__FIXED_SIZE_BINCODE_VARINT),
                    |encoder| {
                        1u32.encode(encoder)?;
                        val.encode(encoder)
                    },
                ) {
                    return res;
                }
                if let Some(res) =
                    super::try_encode_varint_bounded(encoder, Self::__VARINT_MAX_SIZE, |encoder| {
                        1u32.encode(encoder)?;
                        val.encode(encoder)
                    })
                {
                    return res;
                }
                1u32.encode(encoder)?;
                val.encode(encoder)?;
            },
            | Self::Excluded(val) => {
                if let Some(res) = super::try_encode_fixed(
                    encoder,
                    crate::utils::add_fixed_size(Some(4), T::__FIXED_SIZE_BINCODE_FIXED),
                    crate::utils::add_fixed_size(Some(1), T::__FIXED_SIZE_BINCODE_VARINT),
                    |encoder| {
                        2u32.encode(encoder)?;
                        val.encode(encoder)
                    },
                ) {
                    return res;
                }
                if let Some(res) =
                    super::try_encode_varint_bounded(encoder, Self::__VARINT_MAX_SIZE, |encoder| {
                        2u32.encode(encoder)?;
                        val.encode(encoder)
                    })
                {
                    return res;
                }
                2u32.encode(encoder)?;
                val.encode(encoder)?;
            },
        }
        Ok(())
    }
}

impl<T> Encode for &T
where
    T: Encode + ?Sized,
{
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> = T::__FIXED_SIZE_BINCODE_FIXED;
    const __FIXED_SIZE_BINCODE_VARINT: Option<usize> = T::__FIXED_SIZE_BINCODE_VARINT;
    const __VARINT_MAX_SIZE: Option<usize> = T::__VARINT_MAX_SIZE;

    #[inline(always)]
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        T::encode(self, encoder)
    }
}
