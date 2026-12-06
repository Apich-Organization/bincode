#![allow(unsafe_code)]
use crate::BorrowDecode;
use crate::Config;
use crate::config::Endianness;
use crate::config::IntEncoding;
use crate::config::InternalEndianConfig;
use crate::config::InternalIntEncodingConfig;
use crate::config::internal::InternalFingerprintGuard;
use crate::de::BorrowDecoder;
use crate::de::Decode;
use crate::de::Decoder;
use crate::de::read::Reader;
use crate::enc::Encode;
use crate::enc::Encoder;
use crate::enc::write::SizeWriter;
use crate::enc::write::Writer;
use crate::enc::{
    self,
};
use crate::error::DecodeError;
use crate::error::EncodeError;
use crate::impl_borrow_decode;
use alloc::borrow::Cow;
use alloc::borrow::ToOwned;
use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::collections::BTreeSet;
use alloc::collections::BinaryHeap;
use alloc::collections::VecDeque;
use alloc::rc::Rc;
use alloc::string::String;
use alloc::vec::Vec;

#[cfg(target_has_atomic = "ptr")]
use alloc::sync::Arc;

/// A writer that writes into a `Vec<u8>`.
#[derive(Default)]
pub struct VecWriter {
    inner: Vec<u8>,
}

impl VecWriter {
    /// Create a new vec writer with the given capacity
    #[must_use]
    pub fn with_capacity(cap: usize) -> Self {
        Self {
            inner: Vec::with_capacity(cap),
        }
    }

    // May not be used in all feature combinations
    #[allow(dead_code)]
    pub(crate) fn collect(self) -> Vec<u8> {
        self.inner
    }
}

impl enc::write::Writer for VecWriter {
    const SUPPORTS_CONTIGUOUS_UNCHECKED: bool = true;

    #[inline(always)]
    fn write(
        &mut self,
        bytes: &[u8],
    ) -> Result<(), EncodeError> {
        self.inner.extend_from_slice(bytes);
        Ok(())
    }

    #[inline(always)]
    fn write_u8(
        &mut self,
        value: u8,
    ) -> Result<(), EncodeError> {
        self.inner.push(value);
        Ok(())
    }

    #[inline(always)]
    fn write_u16(
        &mut self,
        value: u16,
    ) -> Result<(), EncodeError> {
        self.inner.reserve(2);
        unsafe {
            let len = self.inner.len();
            core::ptr::write_unaligned(self.inner.as_mut_ptr().add(len).cast::<u16>(), value);
            self.inner.set_len(len + 2);
        }
        Ok(())
    }

    #[inline(always)]
    fn write_u32(
        &mut self,
        value: u32,
    ) -> Result<(), EncodeError> {
        self.inner.reserve(4);
        unsafe {
            let len = self.inner.len();
            core::ptr::write_unaligned(self.inner.as_mut_ptr().add(len).cast::<u32>(), value);
            self.inner.set_len(len + 4);
        }
        Ok(())
    }

    #[inline(always)]
    fn write_u64(
        &mut self,
        value: u64,
    ) -> Result<(), EncodeError> {
        self.inner.reserve(8);
        unsafe {
            let len = self.inner.len();
            core::ptr::write_unaligned(self.inner.as_mut_ptr().add(len).cast::<u64>(), value);
            self.inner.set_len(len + 8);
        }
        Ok(())
    }

    #[inline(always)]
    fn write_u128(
        &mut self,
        value: u128,
    ) -> Result<(), EncodeError> {
        self.inner.reserve(16);
        unsafe {
            let len = self.inner.len();
            core::ptr::write_unaligned(self.inner.as_mut_ptr().add(len).cast::<u128>(), value);
            self.inner.set_len(len + 16);
        }
        Ok(())
    }

    #[inline(always)]
    fn as_mut_slice_for_unchecked(
        &mut self,
        len: usize,
    ) -> Option<Result<*mut u8, EncodeError>> {
        self.inner.reserve(len);
        // SAFETY: reserve(len) ensures spare capacity of at least `len`.
        Some(Ok(unsafe { self.inner.as_mut_ptr().add(self.inner.len()) }))
    }

    #[inline(always)]
    unsafe fn advance_unchecked(
        &mut self,
        len: usize,
    ) {
        // SAFETY: caller reserved `len` and initialized all `len` bytes.
        unsafe { self.inner.set_len(self.inner.len() + len) };
    }

    #[inline(always)]
    fn write_tag_u16(
        &mut self,
        tag: u8,
        val: u16,
    ) -> Result<(), EncodeError> {
        self.inner.reserve(3);
        unsafe {
            let len = self.inner.len();
            let p = self.inner.as_mut_ptr().add(len);
            *p = tag;
            core::ptr::write_unaligned(p.add(1).cast::<u16>(), val);
            self.inner.set_len(len + 3);
        }
        Ok(())
    }

    #[inline(always)]
    fn write_tag_u32(
        &mut self,
        tag: u8,
        val: u32,
    ) -> Result<(), EncodeError> {
        self.inner.reserve(5);
        unsafe {
            let len = self.inner.len();
            let p = self.inner.as_mut_ptr().add(len);
            *p = tag;
            core::ptr::write_unaligned(p.add(1).cast::<u32>(), val);
            self.inner.set_len(len + 5);
        }
        Ok(())
    }

    #[inline(always)]
    fn write_tag_u64(
        &mut self,
        tag: u8,
        val: u64,
    ) -> Result<(), EncodeError> {
        self.inner.reserve(9);
        unsafe {
            let len = self.inner.len();
            let p = self.inner.as_mut_ptr().add(len);
            *p = tag;
            core::ptr::write_unaligned(p.add(1).cast::<u64>(), val);
            self.inner.set_len(len + 9);
        }
        Ok(())
    }

    #[inline(always)]
    fn write_tag_u16_be(
        &mut self,
        tag: u8,
        val: u16,
    ) -> Result<(), EncodeError> {
        self.write_tag_u16(tag, val.to_be())
    }

    #[inline(always)]
    fn write_tag_u32_be(
        &mut self,
        tag: u8,
        val: u32,
    ) -> Result<(), EncodeError> {
        self.write_tag_u32(tag, val.to_be())
    }

    #[inline(always)]
    fn write_tag_u64_be(
        &mut self,
        tag: u8,
        val: u64,
    ) -> Result<(), EncodeError> {
        self.write_tag_u64(tag, val.to_be())
    }
}

/// Encode the given value into a `Vec<u8>` with the given `Config`. See the [config] module for more information.
///
/// [config]: config/index.html
/// # Errors
///
/// Returns an `EncodeError` if the value cannot be encoded.
#[inline(always)]
#[cfg_attr(docsrs, doc(cfg(feature = "alloc")))]
pub fn encode_to_vec<E: enc::Encode, C: Config>(
    val: E,
    config: C,
) -> Result<Vec<u8>, EncodeError>
where
    C::Mode: crate::config::InternalFingerprintGuard<E, C>,
{
    let size = {
        let mut size_writer = enc::EncoderImpl::<_, C>::new(SizeWriter::default(), config);
        val.encode(&mut size_writer)?;
        size_writer.into_writer().bytes_written
    };
    // Include the 8-byte prefix size if fingerprinting is enabled, we could just do capacity + 8 to be safe
    // but the write below handles resizing anyway.
    let mut buf = Vec::<u8>::with_capacity(size + 8);
    {
        let mut writer = crate::enc::write::SliceWriter::from_uninit(buf.spare_capacity_mut());
        match C::Mode::encode_check(&config, &mut writer).and_then(|()| {
            let mut encoder = enc::EncoderImpl::<_, C>::new(writer, config);
            val.encode(&mut encoder)?;
            Ok(encoder.into_writer().bytes_written())
        }) {
            | Ok(written) => {
                // SAFETY: `SliceWriter::from_uninit` wrote `written` contiguous bytes into `buf`'s spare capacity.
                unsafe { buf.set_len(written) };
                return Ok(buf);
            },
            | Err(EncodeError::UnexpectedEnd) => {},
            | Err(e) => return Err(e),
        }
    }
    let mut writer = VecWriter::with_capacity(size + 8);
    C::Mode::encode_check(&config, &mut writer)?;
    let mut encoder = enc::EncoderImpl::<_, C>::new(writer, config);
    val.encode(&mut encoder)?;
    Ok(encoder.into_writer().inner)
}

impl<Context, T> Decode<Context> for BinaryHeap<T>
where
    T: Decode<Context> + Ord,
{
    #[inline(always)]
    fn decode<D: Decoder<Context = Context>>(decoder: &mut D) -> Result<Self, DecodeError> {
        Ok(Vec::<T>::decode(decoder)?.into())
    }
}
impl<'de, T, Context> BorrowDecode<'de, Context> for BinaryHeap<T>
where
    T: BorrowDecode<'de, Context> + Ord,
{
    #[inline(always)]
    fn borrow_decode<D: BorrowDecoder<'de, Context = Context>>(
        decoder: &mut D
    ) -> Result<Self, DecodeError> {
        Ok(Vec::<T>::borrow_decode(decoder)?.into())
    }
}

impl<T> Encode for BinaryHeap<T>
where
    T: Encode + Ord,
{
    #[inline(always)]
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        use crate::config::Format;
        let format = <E::C as crate::config::InternalFormatConfig>::FORMAT;
        if format == Format::CborDeterministic {
            crate::enc::cbor::encode_slice_deterministic::<E, _, _>(encoder, self.iter())
        } else if format == Format::BincodeDeterministic {
            crate::enc::deterministic::encode_slice_deterministic::<E, _, _>(encoder, self.iter())
        } else {
            self.as_slice().encode(encoder)
        }
    }
}

impl<Context, K, V> Decode<Context> for BTreeMap<K, V>
where
    K: Decode<Context> + Ord,
    V: Decode<Context>,
{
    #[inline(always)]
    fn decode<D: Decoder<Context = Context>>(decoder: &mut D) -> Result<Self, DecodeError> {
        let len = decoder.decode_map_len()?;
        let is_bincode = matches!(
            <D::C as crate::config::InternalFormatConfig>::FORMAT,
            crate::config::Format::Bincode | crate::config::Format::BincodeDeterministic
        );
        let is_deterministic = matches!(
            <D::C as crate::config::InternalFormatConfig>::FORMAT,
            crate::config::Format::BincodeDeterministic | crate::config::Format::CborDeterministic
        );
        if !is_bincode && len == usize::MAX {
            let mut map = Self::new();
            while decoder.reader().peek_u8() != Some(0xFF) {
                crate::de::claim_indefinite_item::<(K, V), _>(decoder)?;
                let key = K::decode(decoder)?;
                let value = V::decode(decoder)?;
                map.insert(key, value);
            }
            decoder.reader().read_u8()?; // consume 0xFF
            return Ok(map);
        }
        if len == 0 {
            return Ok(Self::new());
        }
        decoder.claim_container_read::<(K, V)>(len)?;

        let mut map = Self::new();
        for _ in 0..len {
            decoder.unclaim_bytes_read(core::mem::size_of::<(K, V)>());
            let key = K::decode(decoder)?;
            let value = V::decode(decoder)?;
            if is_deterministic {
                if map.insert(key, value).is_some() {
                    return crate::error::cold_decode_error_duplicate_map_key();
                }
            } else {
                map.insert(key, value);
            }
        }
        Ok(map)
    }
}
impl<'de, K, V, Context> BorrowDecode<'de, Context> for BTreeMap<K, V>
where
    K: BorrowDecode<'de, Context> + Ord,
    V: BorrowDecode<'de, Context>,
{
    #[inline(always)]
    fn borrow_decode<D: BorrowDecoder<'de, Context = Context>>(
        decoder: &mut D
    ) -> Result<Self, DecodeError> {
        let len = decoder.decode_map_len()?;
        let is_bincode = matches!(
            <D::C as crate::config::InternalFormatConfig>::FORMAT,
            crate::config::Format::Bincode | crate::config::Format::BincodeDeterministic
        );
        let is_deterministic = matches!(
            <D::C as crate::config::InternalFormatConfig>::FORMAT,
            crate::config::Format::BincodeDeterministic | crate::config::Format::CborDeterministic
        );
        if !is_bincode && len == usize::MAX {
            let mut map = Self::new();
            while decoder.reader().peek_u8() != Some(0xFF) {
                crate::de::claim_indefinite_item::<(K, V), _>(decoder)?;
                let key = K::borrow_decode(decoder)?;
                let value = V::borrow_decode(decoder)?;
                map.insert(key, value);
            }
            decoder.reader().read_u8()?; // consume 0xFF
            return Ok(map);
        }
        if len == 0 {
            return Ok(Self::new());
        }
        decoder.claim_container_read::<(K, V)>(len)?;

        let mut map = Self::new();
        for _ in 0..len {
            decoder.unclaim_bytes_read(core::mem::size_of::<(K, V)>());
            let key = K::borrow_decode(decoder)?;
            let value = V::borrow_decode(decoder)?;
            if is_deterministic {
                if map.insert(key, value).is_some() {
                    return crate::error::cold_decode_error_duplicate_map_key();
                }
            } else {
                map.insert(key, value);
            }
        }
        Ok(map)
    }
}

impl<K, V> Encode for BTreeMap<K, V>
where
    K: Encode + Ord,
    V: Encode,
{
    #[inline(always)]
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        use crate::config::Format;
        let format = <E::C as crate::config::InternalFormatConfig>::FORMAT;
        if format == Format::CborDeterministic {
            crate::enc::cbor::encode_map_deterministic::<E, _, _, _>(encoder, self.iter())
        } else if format == Format::BincodeDeterministic {
            #[cfg(feature = "alloc")]
            return crate::enc::deterministic::encode_map_deterministic::<E, _, _, _>(
                encoder,
                self.iter(),
            );
            #[cfg(not(feature = "alloc"))]
            return crate::error::cold_encode_error_other(
                "Deterministic encoding requires the 'alloc' feature",
            );
        } else {
            encoder.encode_map_len(self.len())?;
            if self.is_empty() {
                return Ok(());
            }
            if format == Format::Bincode
                && let Some(key_sz) = crate::utils::fixed_wire_size::<E::C>(
                    K::__FIXED_SIZE_BINCODE_FIXED,
                    K::__FIXED_SIZE_BINCODE_VARINT,
                )
                && let Some(val_sz) = crate::utils::fixed_wire_size::<E::C>(
                    V::__FIXED_SIZE_BINCODE_FIXED,
                    V::__FIXED_SIZE_BINCODE_VARINT,
                )
                && let Some(pair_sz) = key_sz.checked_add(val_sz)
                && let Some(total) = self.len().checked_mul(pair_sz)
            {
                if encoder.writer().write_fixed_size_hint(total) {
                    return Ok(());
                }
                if let Some(res) = encoder.writer().as_mut_slice_for_unchecked(total) {
                    let ptr = res?;
                    // SAFETY: `as_mut_slice_for_unchecked(total)` succeeded and each entry
                    // writes exactly `pair_sz` bytes.
                    let mut unchecked_enc = crate::enc::EncoderImpl::new(
                        unsafe { crate::enc::write::UncheckedSliceWriter::new(ptr) },
                        *encoder.config(),
                    );
                    for (key, val) in self {
                        key.encode(&mut unchecked_enc)?;
                        val.encode(&mut unchecked_enc)?;
                    }
                    // SAFETY: all `total` bytes were initialized by `unchecked_enc`.
                    unsafe { encoder.writer().advance_unchecked(total) };
                    return Ok(());
                }
            }
            for (key, val) in self {
                key.encode(encoder)?;
                val.encode(encoder)?;
            }
            Ok(())
        }
    }
}

impl<Context, T> Decode<Context> for BTreeSet<T>
where
    T: Decode<Context> + Ord,
{
    #[inline(always)]
    fn decode<D: Decoder<Context = Context>>(decoder: &mut D) -> Result<Self, DecodeError> {
        let len = decoder.decode_slice_len()?;
        let is_bincode = matches!(
            <D::C as crate::config::InternalFormatConfig>::FORMAT,
            crate::config::Format::Bincode | crate::config::Format::BincodeDeterministic
        );
        let is_deterministic = matches!(
            <D::C as crate::config::InternalFormatConfig>::FORMAT,
            crate::config::Format::BincodeDeterministic | crate::config::Format::CborDeterministic
        );
        if !is_bincode && len == usize::MAX {
            let mut map = Self::new();
            while decoder.reader().peek_u8() != Some(0xFF) {
                crate::de::claim_indefinite_item::<T, _>(decoder)?;
                let key = T::decode(decoder)?;
                map.insert(key);
            }
            decoder.reader().read_u8()?; // consume 0xFF
            return Ok(map);
        }
        if len == 0 {
            return Ok(Self::new());
        }
        decoder.claim_container_read::<T>(len)?;

        let mut map = Self::new();
        for _ in 0..len {
            decoder.unclaim_bytes_read(core::mem::size_of::<T>());
            let key = T::decode(decoder)?;
            if is_deterministic {
                if !map.insert(key) {
                    return crate::error::cold_decode_error_duplicate_map_key();
                }
            } else {
                map.insert(key);
            }
        }
        Ok(map)
    }
}
impl<'de, T, Context> BorrowDecode<'de, Context> for BTreeSet<T>
where
    T: BorrowDecode<'de, Context> + Ord,
{
    #[inline(always)]
    fn borrow_decode<D: BorrowDecoder<'de, Context = Context>>(
        decoder: &mut D
    ) -> Result<Self, DecodeError> {
        let len = decoder.decode_slice_len()?;
        let is_bincode = matches!(
            <D::C as crate::config::InternalFormatConfig>::FORMAT,
            crate::config::Format::Bincode | crate::config::Format::BincodeDeterministic
        );
        let is_deterministic = matches!(
            <D::C as crate::config::InternalFormatConfig>::FORMAT,
            crate::config::Format::BincodeDeterministic | crate::config::Format::CborDeterministic
        );
        if !is_bincode && len == usize::MAX {
            let mut map = Self::new();
            while decoder.reader().peek_u8() != Some(0xFF) {
                crate::de::claim_indefinite_item::<T, _>(decoder)?;
                let key = T::borrow_decode(decoder)?;
                map.insert(key);
            }
            decoder.reader().read_u8()?; // consume 0xFF
            return Ok(map);
        }
        if len == 0 {
            return Ok(Self::new());
        }
        decoder.claim_container_read::<T>(len)?;

        let mut map = Self::new();
        for _ in 0..len {
            decoder.unclaim_bytes_read(core::mem::size_of::<T>());
            let key = T::borrow_decode(decoder)?;
            if is_deterministic {
                if !map.insert(key) {
                    return crate::error::cold_decode_error_duplicate_map_key();
                }
            } else {
                map.insert(key);
            }
        }
        Ok(map)
    }
}

impl<T> Encode for BTreeSet<T>
where
    T: Encode + Ord,
{
    #[inline(always)]
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        use crate::config::Format;
        let format = <E::C as crate::config::InternalFormatConfig>::FORMAT;
        if format == Format::CborDeterministic {
            crate::enc::cbor::encode_slice_deterministic::<E, _, _>(encoder, self.iter())
        } else if format == Format::BincodeDeterministic {
            #[cfg(feature = "alloc")]
            return crate::enc::deterministic::encode_slice_deterministic::<E, _, _>(
                encoder,
                self.iter(),
            );
            #[cfg(not(feature = "alloc"))]
            return crate::error::cold_encode_error_other(
                "Deterministic encoding requires the 'alloc' feature",
            );
        } else {
            encoder.encode_slice_len(self.len())?;
            if self.is_empty() {
                return Ok(());
            }
            if format == Format::Bincode
                && let Some(elem_sz) = crate::utils::fixed_wire_size::<E::C>(
                    T::__FIXED_SIZE_BINCODE_FIXED,
                    T::__FIXED_SIZE_BINCODE_VARINT,
                )
                && let Some(total) = self.len().checked_mul(elem_sz)
            {
                if encoder.writer().write_fixed_size_hint(total) {
                    return Ok(());
                }
                if let Some(res) = encoder.writer().as_mut_slice_for_unchecked(total) {
                    let ptr = res?;
                    // SAFETY: `as_mut_slice_for_unchecked(total)` succeeded and each item
                    // writes exactly `elem_sz` bytes.
                    let mut unchecked_enc = crate::enc::EncoderImpl::new(
                        unsafe { crate::enc::write::UncheckedSliceWriter::new(ptr) },
                        *encoder.config(),
                    );
                    for item in self {
                        item.encode(&mut unchecked_enc)?;
                    }
                    // SAFETY: all `total` bytes were initialized by `unchecked_enc`.
                    unsafe { encoder.writer().advance_unchecked(total) };
                    return Ok(());
                }
            }
            for item in self {
                item.encode(encoder)?;
            }
            Ok(())
        }
    }
}

impl<Context, T> Decode<Context> for VecDeque<T>
where
    T: Decode<Context>,
{
    #[inline(always)]
    fn decode<D: Decoder<Context = Context>>(decoder: &mut D) -> Result<Self, DecodeError> {
        Ok(Vec::<T>::decode(decoder)?.into())
    }
}
impl<'de, T, Context> BorrowDecode<'de, Context> for VecDeque<T>
where
    T: BorrowDecode<'de, Context>,
{
    #[inline(always)]
    fn borrow_decode<D: BorrowDecoder<'de, Context = Context>>(
        decoder: &mut D
    ) -> Result<Self, DecodeError> {
        Ok(Vec::<T>::borrow_decode(decoder)?.into())
    }
}

impl<T> Encode for VecDeque<T>
where
    T: Encode,
{
    #[inline(always)]
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        let is_bincode = matches!(
            <E::C as crate::config::InternalFormatConfig>::FORMAT,
            crate::config::Format::Bincode | crate::config::Format::BincodeDeterministic
        );

        encoder.encode_slice_len(self.len())?;
        if self.is_empty() {
            return Ok(());
        }
        if crate::utils::is_pod_bulk_copy::<E::C>(
            T::__IS_POD_NATIVE_FIXED,
            T::__IS_POD_NATIVE_VARINT,
            core::mem::size_of::<T>(),
        ) {
            let slices: (&[T], &[T]) = self.as_slices();
            let total_bytes = (slices.0.len() + slices.1.len()) * core::mem::size_of::<T>();
            if encoder.writer().write_fixed_size_hint(total_bytes) {
                return Ok(());
            }
            // SAFETY: `is_pod_bulk_copy` verified `T` has no padding and matches wire format/endianness.
            unsafe {
                let s1 = core::slice::from_raw_parts(
                    slices.0.as_ptr().cast::<u8>(),
                    core::mem::size_of_val(slices.0),
                );
                let s2 = core::slice::from_raw_parts(
                    slices.1.as_ptr().cast::<u8>(),
                    core::mem::size_of_val(slices.1),
                );
                encoder.writer().write(s1)?;
                encoder.writer().write(s2)?;
            }
        } else if is_bincode
            && let Some(elem_size) = crate::utils::fixed_wire_size::<E::C>(
                T::__FIXED_SIZE_BINCODE_FIXED,
                T::__FIXED_SIZE_BINCODE_VARINT,
            )
            && let Some(total) = self.len().checked_mul(elem_size)
        {
            if encoder.writer().write_fixed_size_hint(total) {
                return Ok(());
            }
            if let Some(res) = encoder.writer().as_mut_slice_for_unchecked(total) {
                let ptr = res?;
                // SAFETY: `as_mut_slice_for_unchecked(total)` succeeded and each element
                // writes exactly `elem_size` bytes.
                let mut unchecked_enc = crate::enc::EncoderImpl::new(
                    unsafe { crate::enc::write::UncheckedSliceWriter::new(ptr) },
                    *encoder.config(),
                );
                for item in self {
                    item.encode(&mut unchecked_enc)?;
                }
                // SAFETY: all `total` bytes were initialized by `unchecked_enc`.
                unsafe { encoder.writer().advance_unchecked(total) };
                return Ok(());
            }
            for item in self {
                item.encode(encoder)?;
            }
        } else if is_bincode && matches!(E::C::INT_ENCODING, IntEncoding::Variable) {
            let slices: (&[T], &[T]) = self.as_slices();
            if <E::W as enc::write::Writer>::IS_SIZE_WRITER
                && let Some(len0) = <T as Encode>::__varint_slice_len(slices.0)
                && let Some(len1) = <T as Encode>::__varint_slice_len(slices.1)
                && let Some(total) = len0.checked_add(len1)
            {
                encoder.writer().write_fixed_size_hint(total);
                return Ok(());
            }
            if <E::W as enc::write::Writer>::SUPPORTS_CONTIGUOUS_UNCHECKED
                && <T as Encode>::__VARINT_MAX_SIZE.is_some()
                && self.len() >= crate::enc::VARINT_BATCH_MIN_LEN
            {
                let slices_arr: [&[T]; 2] = slices.into();
                for slice in slices_arr {
                    if slice.len() >= crate::enc::VARINT_BATCH_MIN_LEN {
                        crate::enc::encode_varint_slice_chunked(slice, encoder)?;
                    } else {
                        for item in slice {
                            item.encode(encoder)?;
                        }
                    }
                }
                return Ok(());
            }
            for item in self {
                item.encode(encoder)?;
            }
        } else {
            for item in self {
                item.encode(encoder)?;
            }
        }
        Ok(())
    }
}

struct VecWriteGuard<T> {
    vec: Vec<T>,
    ptr: *mut T,
    written: usize,
}

impl<T> VecWriteGuard<T> {
    #[inline(always)]
    #[allow(clippy::missing_const_for_fn)]
    fn new(mut vec: Vec<T>) -> Self {
        let ptr = vec.as_mut_ptr();
        Self { vec, ptr, written: 0 }
    }

    #[inline(always)]
    #[allow(clippy::missing_const_for_fn)]
    unsafe fn push_unchecked(
        &mut self,
        val: T,
    ) {
        // SAFETY: caller ensures `self.written < self.vec.capacity()`.
        unsafe { core::ptr::write(self.ptr.add(self.written), val) };
        self.written += 1;
    }

    #[inline(always)]
    fn finish(mut self) -> Vec<T> {
        // SAFETY: `self.written` elements were initialized into `self.vec`.
        unsafe { self.vec.set_len(self.written) };
        let vec = core::mem::take(&mut self.vec);
        core::mem::forget(self);
        vec
    }
}

impl<T> Drop for VecWriteGuard<T> {
    fn drop(&mut self) {
        // SAFETY: `self.written` elements were initialized before any early return or panic.
        unsafe { self.vec.set_len(self.written) };
    }
}

#[cold]
#[inline(never)]
fn decode_vec_cbor_indefinite<Context, T: Decode<Context>, D: Decoder<Context = Context>>(
    decoder: &mut D,
    is_u8: bool,
    major: u8,
) -> Result<Vec<T>, DecodeError> {
    let mut vec: Vec<T> = Vec::new();
    if is_u8 && major == 2 {
        while decoder.reader().peek_u8() != Some(0xFF) {
            let chunk_len = decoder.decode_byte_slice_len()?;
            if chunk_len == usize::MAX {
                return crate::error::cold_decode_error_invalid_cbor_info(31);
            }
            decoder.claim_bytes_read(chunk_len)?;
            let start = vec.len();
            // SAFETY: T is u8/i8 and reserve provides space for chunk_len bytes.
            // read_uninit initializes the entire chunk before set_len exposes it as T.
            unsafe {
                vec.reserve(chunk_len);
                let ptr = vec.as_mut_ptr().add(start).cast::<u8>();
                let slice = core::slice::from_raw_parts_mut(ptr.cast(), chunk_len);
                crate::de::read::read_uninit(decoder.reader(), slice)?;
                vec.set_len(start + chunk_len);
            }
        }
    } else {
        while decoder.reader().peek_u8() != Some(0xFF) {
            crate::de::claim_indefinite_item::<T, _>(decoder)?;
            vec.push(T::decode(decoder)?);
        }
    }
    decoder.reader().read_u8()?; // consume 0xFF
    Ok(vec)
}

#[cold]
#[inline(never)]
fn borrow_decode_vec_cbor_indefinite<
    'de,
    Context,
    T: BorrowDecode<'de, Context>,
    D: BorrowDecoder<'de, Context = Context>,
>(
    decoder: &mut D,
    is_u8: bool,
    major: u8,
) -> Result<Vec<T>, DecodeError> {
    let mut vec: Vec<T> = Vec::new();
    if is_u8 && major == 2 {
        while decoder.reader().peek_u8() != Some(0xFF) {
            let chunk_len = decoder.decode_byte_slice_len()?;
            if chunk_len == usize::MAX {
                return crate::error::cold_decode_error_invalid_cbor_info(31);
            }
            decoder.claim_bytes_read(chunk_len)?;
            let start = vec.len();
            // SAFETY: T is u8/i8 and reserve provides space for chunk_len bytes.
            // read_uninit initializes the entire chunk before set_len exposes it as T.
            unsafe {
                vec.reserve(chunk_len);
                let ptr = vec.as_mut_ptr().add(start).cast::<u8>();
                let slice = core::slice::from_raw_parts_mut(ptr.cast(), chunk_len);
                crate::de::read::read_uninit(decoder.reader(), slice)?;
                vec.set_len(start + chunk_len);
            }
        }
    } else {
        while decoder.reader().peek_u8() != Some(0xFF) {
            crate::de::claim_indefinite_item::<T, _>(decoder)?;
            vec.push(T::borrow_decode(decoder)?);
        }
    }
    decoder.reader().read_u8()?; // consume 0xFF
    Ok(vec)
}

#[cold]
#[inline(never)]
fn decode_string_cbor_indefinite<D: Decoder>(decoder: &mut D) -> Result<String, DecodeError> {
    let mut vec = Vec::<u8>::new();
    while decoder.reader().peek_u8() != Some(0xFF) {
        let chunk_len = decoder.decode_str_len()?;
        if chunk_len == usize::MAX {
            return crate::error::cold_decode_error_invalid_cbor_info(31);
        }
        decoder.claim_bytes_read(chunk_len)?;
        let start = vec.len();
        vec.reserve(chunk_len);
        // SAFETY: reserve provides space for chunk_len bytes, and read_uninit
        // initializes the entire chunk before set_len exposes it.
        unsafe {
            let ptr = vec.as_mut_ptr().add(start).cast();
            let slice = core::slice::from_raw_parts_mut(ptr, chunk_len);
            crate::de::read::read_uninit(decoder.reader(), slice)?;
            vec.set_len(start + chunk_len);
        }
        if let Err(e) = core::str::from_utf8(&vec[start..]) {
            return crate::error::cold_decode_error_utf8(e);
        }
    }
    decoder.reader().read_u8()?; // consume 0xFF
    String::from_utf8(vec)
        .map_err(|e| crate::error::cold_decode_error_utf8::<()>(e.utf8_error()).unwrap_err())
}

#[cold]
#[inline(never)]
fn string_from_utf8_slow(bytes: Vec<u8>) -> Result<String, DecodeError> {
    String::from_utf8(bytes)
        .map_err(|e| crate::error::cold_decode_error_utf8::<()>(e.utf8_error()).unwrap_err())
}

impl<Context, T> Decode<Context> for Vec<T>
where
    T: Decode<Context>,
{
    #[inline(always)]
    #[allow(clippy::too_many_lines)]
    fn decode<D: Decoder<Context = Context>>(decoder: &mut D) -> Result<Self, DecodeError> {
        let is_u8 = unty::type_equal::<T, u8>() || unty::type_equal::<T, i8>();
        let (major, len) = if is_u8 {
            decoder.decode_byte_slice_or_array_len()?
        } else {
            (4, decoder.decode_slice_len()?)
        };

        let is_bincode = matches!(
            <D::C as crate::config::InternalFormatConfig>::FORMAT,
            crate::config::Format::Bincode | crate::config::Format::BincodeDeterministic
        );
        if !is_bincode && crate::utils::is_unlikely!(len == usize::MAX) {
            return decode_vec_cbor_indefinite(decoder, is_u8, major);
        }
        if len == 0 {
            return Ok(Self::new());
        }

        decoder.claim_container_read::<T>(len)?;

        let is_fixed = matches!(D::C::INT_ENCODING, IntEncoding::Fixed);
        let is_native_endian = match D::C::ENDIAN {
            | Endianness::Little => cfg!(target_endian = "little"),
            | Endianness::Big => cfg!(target_endian = "big"),
        };

        if crate::utils::is_pod_bulk_copy::<D::C>(
            T::__IS_POD_NATIVE_FIXED,
            T::__IS_POD_NATIVE_VARINT,
            core::mem::size_of::<T>(),
        ) || (!is_bincode && is_u8 && major == 2)
        {
            let mut vec = Self::with_capacity(len);
            // SAFETY: the allocation holds len primitive values with no invalid bit patterns.
            // read_uninit initializes every byte before set_len exposes those values.
            unsafe {
                let bytes_to_read = len * core::mem::size_of::<T>();
                let ptr = vec.as_mut_ptr().cast::<u8>();
                let slice = core::slice::from_raw_parts_mut(ptr.cast(), bytes_to_read);
                crate::de::read::read_uninit(decoder.reader(), slice)?;
                vec.set_len(len);
            }
            Ok(vec)
        } else {
            if is_bincode
                && <D::C as crate::config::InternalLimitConfig>::LIMIT.is_none()
                && let Some(elem_size) = crate::utils::fixed_wire_size::<D::C>(
                    T::__FIXED_SIZE_BINCODE_FIXED,
                    T::__FIXED_SIZE_BINCODE_VARINT,
                )
                && let Some(total) = len.checked_mul(elem_size)
                && let Some(res) = decoder.reader().as_slice_for_unchecked(total)
            {
                let ptr = res?;
                let mut guard = VecWriteGuard::new(Self::with_capacity(len));
                let config = *decoder.config();
                // SAFETY: `as_slice_for_unchecked(total)` succeeded and each element
                // reads exactly `elem_size` bytes.
                let mut unchecked_dec = crate::de::UncheckedDecoder {
                    reader: unsafe { crate::de::read::UncheckedSliceReader::new(ptr) },
                    config,
                    context: decoder.context(),
                };
                for _ in 0..len {
                    // SAFETY: `guard` has capacity `len`.
                    unsafe { guard.push_unchecked(T::decode(&mut unchecked_dec)?) };
                }
                // SAFETY: all `len` elements succeeded, consuming `total` bytes.
                unsafe { decoder.reader().advance_unchecked(total) };
                return Ok(guard.finish());
            }

            let is_varint = matches!(D::C::INT_ENCODING, IntEncoding::Variable) && is_bincode;
            let mut vec = Self::with_capacity(len);
            let mut i = 0;

            if is_varint {
                let max_size = if unty::type_equal::<T, u16>() || unty::type_equal::<T, i16>() {
                    Some(3)
                } else if unty::type_equal::<T, u32>() || unty::type_equal::<T, i32>() {
                    Some(5)
                } else if unty::type_equal::<T, u128>() || unty::type_equal::<T, i128>() {
                    Some(17)
                } else if unty::type_equal::<T, u64>()
                    || unty::type_equal::<T, i64>()
                    || unty::type_equal::<T, usize>()
                    || unty::type_equal::<T, isize>()
                {
                    Some(9)
                } else {
                    None
                };

                if let Some(ms) = max_size {
                    // Try the "Ultimate Batch" peek first.
                    // This is extremely fast as it eliminates almost all overhead.
                    if let Some(bytes) = decoder
                        .reader()
                        .peek_read(len * ms)
                        .filter(|b| b.len() >= len * ms)
                    {
                        let mut reader = crate::de::read::SliceReader::new(bytes);
                        let endian = D::C::ENDIAN;

                        macro_rules! decode_mega {
                            ($decode_fn:ident, $type:ty) => {{
                                let v = unsafe { &mut *(&raw mut vec).cast::<Vec<$type>>() };
                                let ptr = v.as_mut_ptr();
                                for j in 0..len {
                                    // Architecture-specific prefetching for large batches
                                    if j.trailing_zeros() >= 3 && reader.remaining() > 64 {
                                        // SAFETY: `reader.remaining() > 64`, prefetch is a non-faulting hint.
                                        unsafe {
                                            crate::utils::prefetch_read(reader.as_ptr().add(64));
                                        }
                                    }

                                    unsafe {
                                        core::ptr::write(
                                            ptr.add(j),
                                            crate::varint::$decode_fn(&mut reader, endian)?,
                                        );
                                    }
                                }
                                unsafe {
                                    v.set_len(len);
                                }
                            }};
                        }

                        if unty::type_equal::<T, u64>() {
                            decode_mega!(varint_decode_u64, u64);
                        } else if unty::type_equal::<T, i64>() {
                            decode_mega!(varint_decode_i64, i64);
                        } else if unty::type_equal::<T, u32>() {
                            decode_mega!(varint_decode_u32, u32);
                        } else if unty::type_equal::<T, i32>() {
                            decode_mega!(varint_decode_i32, i32);
                        } else if unty::type_equal::<T, usize>() {
                            decode_mega!(varint_decode_usize, usize);
                        } else if unty::type_equal::<T, isize>() {
                            decode_mega!(varint_decode_isize, isize);
                        } else if unty::type_equal::<T, u16>() {
                            decode_mega!(varint_decode_u16, u16);
                        } else if unty::type_equal::<T, i16>() {
                            decode_mega!(varint_decode_i16, i16);
                        } else if unty::type_equal::<T, u128>() {
                            decode_mega!(varint_decode_u128, u128);
                        } else if unty::type_equal::<T, i128>() {
                            decode_mega!(varint_decode_i128, i128);
                        }

                        let consumed = bytes.len() - reader.remaining();
                        decoder.reader().consume(consumed);
                        if <D::C as crate::config::InternalLimitConfig>::LIMIT.is_some() {
                            // A varint element can occupy more bytes on the wire than its in-memory size
                            // (e.g. a `u32` takes 5), so `consumed` may exceed what was claimed.
                            decoder.unclaim_bytes_read(
                                (len * core::mem::size_of::<T>()).saturating_sub(consumed),
                            );
                        }
                        return Ok(vec);
                    }
                }
            }

            if is_native_endian
                && !is_fixed
                && is_bincode
                && (unty::type_equal::<T, u32>()
                    || unty::type_equal::<T, i32>()
                    || unty::type_equal::<T, u64>()
                    || unty::type_equal::<T, i64>()
                    || unty::type_equal::<T, usize>()
                    || unty::type_equal::<T, isize>())
                && let Some(bytes) = decoder.reader().peek_read(len).filter(|b| b.len() >= len)
            {
                let scan = crate::varint::simd::scan_single_byte_varints(bytes);
                let to_decode = scan.single_byte_count.min(len);
                if to_decode > 0 {
                    macro_rules! decode_simd {
                        ($type:ty, $cast:expr) => {{
                            let v = unsafe { &mut *(&raw mut vec).cast::<Vec<$type>>() };
                            let ptr = v.as_mut_ptr();
                            for j in 0..to_decode {
                                let b = bytes[j];
                                unsafe {
                                    core::ptr::write(ptr.add(j), $cast(b));
                                }
                            }
                            unsafe {
                                v.set_len(to_decode);
                            }
                        }};
                    }
                    if unty::type_equal::<T, u32>() {
                        decode_simd!(u32, u32::from);
                    } else if unty::type_equal::<T, i32>() {
                        decode_simd!(i32, |b: u8| i32::from(b >> 1) ^ (-i32::from(b & 1)));
                    } else if unty::type_equal::<T, u64>() {
                        decode_simd!(u64, u64::from);
                    } else if unty::type_equal::<T, i64>() {
                        decode_simd!(i64, |b: u8| i64::from(b >> 1) ^ (-i64::from(b & 1)));
                    } else if unty::type_equal::<T, usize>() {
                        decode_simd!(usize, usize::from);
                    } else if unty::type_equal::<T, isize>() {
                        decode_simd!(isize, |b: u8| {
                            isize::from(b >> 1) ^ (-isize::from(b & 1))
                        });
                    }

                    decoder.reader().consume(to_decode);
                    if <D::C as crate::config::InternalLimitConfig>::LIMIT.is_some() {
                        decoder.unclaim_bytes_read(to_decode * core::mem::size_of::<T>());
                    }
                    i = to_decode;
                }
            }

            let mut guard = VecWriteGuard::new(vec);
            guard.written = i;
            for _ in i..len {
                decoder.unclaim_bytes_read(core::mem::size_of::<T>());
                // SAFETY: `guard` was allocated with `Self::with_capacity(len)`.
                unsafe { guard.push_unchecked(T::decode(decoder)?) };
            }
            Ok(guard.finish())
        }
    }
}

impl<'de, T, Context> BorrowDecode<'de, Context> for Vec<T>
where
    T: BorrowDecode<'de, Context>,
{
    #[inline(always)]
    #[allow(clippy::too_many_lines)]
    fn borrow_decode<D: BorrowDecoder<'de, Context = Context>>(
        decoder: &mut D
    ) -> Result<Self, DecodeError> {
        let is_u8 = unty::type_equal::<T, u8>() || unty::type_equal::<T, i8>();
        let (major, len) = if is_u8 {
            decoder.decode_byte_slice_or_array_len()?
        } else {
            (4, decoder.decode_slice_len()?)
        };

        let is_bincode = matches!(
            <D::C as crate::config::InternalFormatConfig>::FORMAT,
            crate::config::Format::Bincode | crate::config::Format::BincodeDeterministic
        );
        if !is_bincode && crate::utils::is_unlikely!(len == usize::MAX) {
            return borrow_decode_vec_cbor_indefinite(decoder, is_u8, major);
        }
        if len == 0 {
            return Ok(Self::new());
        }

        decoder.claim_container_read::<T>(len)?;

        let is_fixed = matches!(D::C::INT_ENCODING, IntEncoding::Fixed);
        let is_native_endian = match D::C::ENDIAN {
            | Endianness::Little => cfg!(target_endian = "little"),
            | Endianness::Big => cfg!(target_endian = "big"),
        };

        if crate::utils::is_pod_bulk_copy::<D::C>(
            T::__IS_POD_NATIVE_FIXED,
            T::__IS_POD_NATIVE_VARINT,
            core::mem::size_of::<T>(),
        ) || (!is_bincode && is_u8 && major == 2)
        {
            let mut vec = Self::with_capacity(len);
            // SAFETY: the allocation holds len primitive values with no invalid bit patterns.
            // read_uninit initializes every byte before set_len exposes those values.
            unsafe {
                let bytes_to_read = len * core::mem::size_of::<T>();
                let ptr = vec.as_mut_ptr().cast::<u8>();
                let slice = core::slice::from_raw_parts_mut(ptr.cast(), bytes_to_read);
                crate::de::read::read_uninit(decoder.reader(), slice)?;
                vec.set_len(len);
            }
            Ok(vec)
        } else {
            if is_bincode
                && <D::C as crate::config::InternalLimitConfig>::LIMIT.is_none()
                && let Some(elem_size) = crate::utils::fixed_wire_size::<D::C>(
                    T::__FIXED_SIZE_BINCODE_FIXED,
                    T::__FIXED_SIZE_BINCODE_VARINT,
                )
                && let Some(total) = len.checked_mul(elem_size)
                && let Some(res) = decoder.reader().as_slice_for_unchecked(total)
            {
                let ptr = res?;
                let mut guard = VecWriteGuard::new(Self::with_capacity(len));
                let config = *decoder.config();
                // SAFETY: `as_slice_for_unchecked(total)` succeeded and each element
                // reads exactly `elem_size` bytes.
                let mut unchecked_dec = crate::de::UncheckedDecoder {
                    reader: unsafe { crate::de::read::UncheckedSliceReader::<'de>::new(ptr) },
                    config,
                    context: decoder.context(),
                };
                for _ in 0..len {
                    // SAFETY: `guard` has capacity `len`.
                    unsafe { guard.push_unchecked(T::borrow_decode(&mut unchecked_dec)?) };
                }
                // SAFETY: all `len` elements succeeded, consuming `total` bytes.
                unsafe { decoder.reader().advance_unchecked(total) };
                return Ok(guard.finish());
            }

            let is_varint = matches!(D::C::INT_ENCODING, IntEncoding::Variable) && is_bincode;
            let mut vec = Self::with_capacity(len);
            let mut i = 0;

            if is_varint {
                let max_size = if unty::type_equal::<T, u16>() || unty::type_equal::<T, i16>() {
                    Some(3)
                } else if unty::type_equal::<T, u32>() || unty::type_equal::<T, i32>() {
                    Some(5)
                } else if unty::type_equal::<T, u128>() || unty::type_equal::<T, i128>() {
                    Some(17)
                } else if unty::type_equal::<T, u64>()
                    || unty::type_equal::<T, i64>()
                    || unty::type_equal::<T, usize>()
                    || unty::type_equal::<T, isize>()
                {
                    Some(9)
                } else {
                    None
                };

                if let Some(ms) = max_size
                    && let Some(bytes) = decoder
                        .reader()
                        .peek_read(len * ms)
                        .filter(|b| b.len() >= len * ms)
                {
                    let mut reader = crate::de::read::SliceReader::new(bytes);
                    let endian = D::C::ENDIAN;

                    macro_rules! borrow_mega {
                        ($decode_fn:ident, $type:ty) => {{
                            let v = unsafe { &mut *(&raw mut vec).cast::<Vec<$type>>() };
                            let ptr = v.as_mut_ptr();
                            for j in 0..len {
                                // Architecture-specific prefetching for large batches
                                if j.trailing_zeros() >= 3 && reader.remaining() > 64 {
                                    // SAFETY: `reader.remaining() > 64`, prefetch is a non-faulting hint.
                                    unsafe {
                                        crate::utils::prefetch_read(reader.as_ptr().add(64));
                                    }
                                }
                                unsafe {
                                    core::ptr::write(
                                        ptr.add(j),
                                        crate::varint::$decode_fn(&mut reader, endian)?,
                                    );
                                }
                            }
                            unsafe {
                                v.set_len(len);
                            }
                        }};
                    }

                    if unty::type_equal::<T, u64>() {
                        borrow_mega!(varint_decode_u64, u64);
                    } else if unty::type_equal::<T, i64>() {
                        borrow_mega!(varint_decode_i64, i64);
                    } else if unty::type_equal::<T, u32>() {
                        borrow_mega!(varint_decode_u32, u32);
                    } else if unty::type_equal::<T, i32>() {
                        borrow_mega!(varint_decode_i32, i32);
                    } else if unty::type_equal::<T, usize>() {
                        borrow_mega!(varint_decode_usize, usize);
                    } else if unty::type_equal::<T, isize>() {
                        borrow_mega!(varint_decode_isize, isize);
                    } else if unty::type_equal::<T, u16>() {
                        borrow_mega!(varint_decode_u16, u16);
                    } else if unty::type_equal::<T, i16>() {
                        borrow_mega!(varint_decode_i16, i16);
                    } else if unty::type_equal::<T, u128>() {
                        borrow_mega!(varint_decode_u128, u128);
                    } else if unty::type_equal::<T, i128>() {
                        borrow_mega!(varint_decode_i128, i128);
                    }

                    let consumed = bytes.len() - reader.remaining();
                    decoder.reader().consume(consumed);
                    if <D::C as crate::config::InternalLimitConfig>::LIMIT.is_some() {
                        // A varint element can occupy more bytes on the wire than its in-memory size
                        // (e.g. a `u32` takes 5), so `consumed` may exceed what was claimed.
                        decoder.unclaim_bytes_read(
                            (len * core::mem::size_of::<T>()).saturating_sub(consumed),
                        );
                    }
                    return Ok(vec);
                }
            }

            if is_native_endian
                && !is_fixed
                && (unty::type_equal::<T, u32>()
                    || unty::type_equal::<T, i32>()
                    || unty::type_equal::<T, u64>()
                    || unty::type_equal::<T, i64>()
                    || unty::type_equal::<T, usize>()
                    || unty::type_equal::<T, isize>())
                && let Some(bytes) = decoder.reader().peek_read(len).filter(|b| b.len() >= len)
            {
                let scan = crate::varint::simd::scan_single_byte_varints(bytes);
                let to_decode = scan.single_byte_count.min(len);
                if to_decode > 0 {
                    macro_rules! borrow_simd {
                        ($type:ty, $cast:expr) => {{
                            let v = unsafe { &mut *(&raw mut vec).cast::<Vec<$type>>() };
                            let ptr = v.as_mut_ptr();
                            for j in 0..to_decode {
                                let b = bytes[j];
                                unsafe {
                                    core::ptr::write(ptr.add(j), $cast(b));
                                }
                            }
                            unsafe {
                                v.set_len(to_decode);
                            }
                        }};
                    }
                    if unty::type_equal::<T, u32>() {
                        borrow_simd!(u32, u32::from);
                    } else if unty::type_equal::<T, i32>() {
                        borrow_simd!(i32, |b: u8| i32::from(b >> 1) ^ (-i32::from(b & 1)));
                    } else if unty::type_equal::<T, u64>() {
                        borrow_simd!(u64, u64::from);
                    } else if unty::type_equal::<T, i64>() {
                        borrow_simd!(i64, |b: u8| i64::from(b >> 1) ^ (-i64::from(b & 1)));
                    } else if unty::type_equal::<T, usize>() {
                        borrow_simd!(usize, usize::from);
                    } else if unty::type_equal::<T, isize>() {
                        borrow_simd!(isize, |b: u8| {
                            isize::from(b >> 1) ^ (-isize::from(b & 1))
                        });
                    }

                    decoder.reader().consume(to_decode);
                    if <D::C as crate::config::InternalLimitConfig>::LIMIT.is_some() {
                        decoder.unclaim_bytes_read(to_decode * core::mem::size_of::<T>());
                    }
                    i = to_decode;
                }
            }

            let mut guard = VecWriteGuard::new(vec);
            guard.written = i;
            for _ in i..len {
                // SAFETY: `guard` was allocated with `Self::with_capacity(len)`.
                unsafe { guard.push_unchecked(T::borrow_decode(decoder)?) };
            }
            Ok(guard.finish())
        }
    }
}

impl<T> Encode for Vec<T>
where
    T: Encode,
{
    #[inline(always)]
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        let is_bincode = matches!(
            <E::C as crate::config::InternalFormatConfig>::FORMAT,
            crate::config::Format::Bincode | crate::config::Format::BincodeDeterministic
        );

        encoder.encode_slice_len(self.len())?;
        if self.is_empty() {
            return Ok(());
        }
        if crate::utils::is_pod_bulk_copy::<E::C>(
            T::__IS_POD_NATIVE_FIXED,
            T::__IS_POD_NATIVE_VARINT,
            core::mem::size_of::<T>(),
        ) {
            let bytes_to_copy = self.len() * core::mem::size_of::<T>();
            if encoder.writer().write_fixed_size_hint(bytes_to_copy) {
                return Ok(());
            }
            // SAFETY: `is_pod_bulk_copy` verified `T` has no padding and matches wire format/endianness.
            unsafe {
                let slice_ptr = self.as_ptr().cast::<u8>();
                let slice = core::slice::from_raw_parts(slice_ptr, bytes_to_copy);
                encoder.writer().write(slice)?;
            }
        } else if is_bincode
            && let Some(elem_size) = crate::utils::fixed_wire_size::<E::C>(
                T::__FIXED_SIZE_BINCODE_FIXED,
                T::__FIXED_SIZE_BINCODE_VARINT,
            )
            && let Some(total) = self.len().checked_mul(elem_size)
        {
            if encoder.writer().write_fixed_size_hint(total) {
                return Ok(());
            }
            if let Some(res) = encoder.writer().as_mut_slice_for_unchecked(total) {
                let ptr = res?;
                // SAFETY: `as_mut_slice_for_unchecked(total)` succeeded and each element
                // writes exactly `elem_size` bytes.
                let mut unchecked_enc = crate::enc::EncoderImpl::new(
                    unsafe { crate::enc::write::UncheckedSliceWriter::new(ptr) },
                    *encoder.config(),
                );
                for item in self {
                    item.encode(&mut unchecked_enc)?;
                }
                // SAFETY: all `total` bytes were initialized by `unchecked_enc`.
                unsafe { encoder.writer().advance_unchecked(total) };
                return Ok(());
            }
            for item in self {
                item.encode(encoder)?;
            }
        } else if is_bincode
            && matches!(
                <E::C as crate::config::InternalIntEncodingConfig>::INT_ENCODING,
                IntEncoding::Variable
            )
        {
            if <E::W as enc::write::Writer>::IS_SIZE_WRITER
                && let Some(total) = <T as Encode>::__varint_slice_len(self)
            {
                encoder.writer().write_fixed_size_hint(total);
                return Ok(());
            }
            if <E::W as enc::write::Writer>::SUPPORTS_CONTIGUOUS_UNCHECKED
                && <T as Encode>::__VARINT_MAX_SIZE.is_some()
                && self.len() >= crate::enc::VARINT_BATCH_MIN_LEN
            {
                return crate::enc::encode_varint_slice_chunked(self, encoder);
            }
            for item in self {
                item.encode(encoder)?;
            }
        } else {
            for item in self {
                item.encode(encoder)?;
            }
        }
        Ok(())
    }
}

impl<Context> Decode<Context> for String {
    #[inline(always)]
    fn decode<D: Decoder<Context = Context>>(decoder: &mut D) -> Result<Self, DecodeError> {
        let len = decoder.decode_str_len()?;
        let is_bincode = matches!(
            <D::C as crate::config::InternalFormatConfig>::FORMAT,
            crate::config::Format::Bincode | crate::config::Format::BincodeDeterministic
        );
        if !is_bincode && crate::utils::is_unlikely!(len == usize::MAX) {
            return decode_string_cbor_indefinite(decoder);
        }
        if len == 0 {
            return Ok(Self::new());
        }
        decoder.claim_container_read::<u8>(len)?;
        let mut bytes = Vec::with_capacity(len);
        crate::de::read::read_uninit(decoder.reader(), &mut bytes.spare_capacity_mut()[..len])?;
        // SAFETY: read_uninit initialized all len bytes in the vector's spare capacity.
        unsafe {
            bytes.set_len(len);
        }
        if crate::utils::is_likely!(crate::utils::is_ascii_fast(&bytes)) {
            // SAFETY: `is_ascii_fast(&bytes)` verified all bytes are `< 0x80`, which is valid UTF-8.
            Ok(unsafe { Self::from_utf8_unchecked(bytes) })
        } else {
            string_from_utf8_slow(bytes)
        }
    }
}
impl_borrow_decode!(String);

impl<Context> Decode<Context> for Box<str> {
    #[inline(always)]
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, DecodeError> {
        String::decode(decoder).map(String::into_boxed_str)
    }
}
impl_borrow_decode!(Box<str>);

impl Encode for String {
    #[inline(always)]
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        encoder.encode_str(self.as_str())
    }
}

// Heap-indirected smart pointers (`Box`, `Rc`, `Arc`) intentionally keep `__FIXED_SIZE_*` and
// `__VARINT_MAX_SIZE` as `None` to avoid compile-time const-eval cycles (`E0391`) on recursive types.
impl<Context, T> Decode<Context> for Box<T>
where
    T: Decode<Context>,
{
    #[inline(always)]
    fn decode<D: Decoder<Context = Context>>(decoder: &mut D) -> Result<Self, DecodeError> {
        let t = T::decode(decoder)?;
        Ok(Self::new(t))
    }
}
impl<'de, T, Context> BorrowDecode<'de, Context> for Box<T>
where
    T: BorrowDecode<'de, Context>,
{
    #[inline(always)]
    fn borrow_decode<D: BorrowDecoder<'de, Context = Context>>(
        decoder: &mut D
    ) -> Result<Self, DecodeError> {
        let t = T::borrow_decode(decoder)?;
        Ok(Self::new(t))
    }
}

impl<T> Encode for Box<T>
where
    T: Encode + ?Sized,
{
    #[inline(always)]
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        T::encode(self, encoder)
    }
}

impl<Context, T> Decode<Context> for Box<[T]>
where
    T: Decode<Context> + 'static,
{
    #[inline(always)]
    fn decode<D: Decoder<Context = Context>>(decoder: &mut D) -> Result<Self, DecodeError> {
        let vec = Vec::decode(decoder)?;
        Ok(vec.into_boxed_slice())
    }
}

impl<'de, T, Context> BorrowDecode<'de, Context> for Box<[T]>
where
    T: BorrowDecode<'de, Context> + 'de,
{
    #[inline(always)]
    fn borrow_decode<D: BorrowDecoder<'de, Context = Context>>(
        decoder: &mut D
    ) -> Result<Self, DecodeError> {
        let vec = Vec::borrow_decode(decoder)?;
        Ok(vec.into_boxed_slice())
    }
}

impl<Context, T> Decode<Context> for Cow<'_, T>
where
    T: ToOwned + ?Sized,
    <T as ToOwned>::Owned: Decode<Context>,
{
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> =
        <<T as ToOwned>::Owned as Decode<Context>>::__FIXED_SIZE_BINCODE_FIXED;
    const __FIXED_SIZE_BINCODE_VARINT: Option<usize> =
        <<T as ToOwned>::Owned as Decode<Context>>::__FIXED_SIZE_BINCODE_VARINT;

    #[inline(always)]
    fn decode<D: Decoder<Context = Context>>(decoder: &mut D) -> Result<Self, DecodeError> {
        let t = <T as ToOwned>::Owned::decode(decoder)?;
        Ok(Cow::Owned(t))
    }
}
impl<'cow, T, Context> BorrowDecode<'cow, Context> for Cow<'cow, T>
where
    T: ToOwned + ?Sized,
    &'cow T: BorrowDecode<'cow, Context>,
{
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> =
        <&'cow T as BorrowDecode<'cow, Context>>::__FIXED_SIZE_BINCODE_FIXED;
    const __FIXED_SIZE_BINCODE_VARINT: Option<usize> =
        <&'cow T as BorrowDecode<'cow, Context>>::__FIXED_SIZE_BINCODE_VARINT;

    #[inline(always)]
    fn borrow_decode<D: BorrowDecoder<'cow, Context = Context>>(
        decoder: &mut D
    ) -> Result<Self, DecodeError> {
        let t = <&T>::borrow_decode(decoder)?;
        Ok(Cow::Borrowed(t))
    }
}

impl<T> Encode for Cow<'_, T>
where
    T: ToOwned + ?Sized,
    for<'a> &'a T: Encode,
{
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> = <&T as Encode>::__FIXED_SIZE_BINCODE_FIXED;
    const __FIXED_SIZE_BINCODE_VARINT: Option<usize> = <&T as Encode>::__FIXED_SIZE_BINCODE_VARINT;
    const __VARINT_MAX_SIZE: Option<usize> = <&T as Encode>::__VARINT_MAX_SIZE;

    #[inline(always)]
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        self.as_ref().encode(encoder)
    }
}

#[test]
fn test_cow_round_trip() {
    let start = Cow::Borrowed("Foo");
    let encoded = crate::encode_to_vec(&start, crate::config::standard()).unwrap();
    let (end, _) =
        crate::borrow_decode_from_slice::<Cow<'_, str>, _>(&encoded, crate::config::standard())
            .unwrap();
    assert_eq!(start, end);
    let (end, _) =
        crate::decode_from_slice::<Cow<'_, str>, _>(&encoded, crate::config::standard()).unwrap();
    assert_eq!(start, end);
}

impl<Context, T> Decode<Context> for Rc<T>
where
    T: Decode<Context>,
{
    #[inline(always)]
    fn decode<D: Decoder<Context = Context>>(decoder: &mut D) -> Result<Self, DecodeError> {
        let t = T::decode(decoder)?;
        Ok(Self::new(t))
    }
}

impl<Context> Decode<Context> for Rc<str> {
    #[inline(always)]
    fn decode<D: Decoder<Context = Context>>(decoder: &mut D) -> Result<Self, DecodeError> {
        let string = String::decode(decoder)?;
        Ok(string.into())
    }
}

impl<'de, T, Context> BorrowDecode<'de, Context> for Rc<T>
where
    T: BorrowDecode<'de, Context>,
{
    #[inline(always)]
    fn borrow_decode<D: BorrowDecoder<'de, Context = Context>>(
        decoder: &mut D
    ) -> Result<Self, DecodeError> {
        let t = T::borrow_decode(decoder)?;
        Ok(Self::new(t))
    }
}

impl<'de, Context> BorrowDecode<'de, Context> for Rc<str> {
    #[inline(always)]
    fn borrow_decode<D: BorrowDecoder<'de, Context = Context>>(
        decoder: &mut D
    ) -> Result<Self, DecodeError> {
        let string = String::decode(decoder)?;
        Ok(string.into())
    }
}

impl<T> Encode for Rc<T>
where
    T: Encode + ?Sized,
{
    #[inline(always)]
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        T::encode(self, encoder)
    }
}

impl<Context, T> Decode<Context> for Rc<[T]>
where
    T: Decode<Context> + 'static,
{
    #[inline(always)]
    fn decode<D: Decoder<Context = Context>>(decoder: &mut D) -> Result<Self, DecodeError> {
        let vec = Vec::decode(decoder)?;
        Ok(vec.into())
    }
}

impl<'de, T, Context> BorrowDecode<'de, Context> for Rc<[T]>
where
    T: BorrowDecode<'de, Context> + 'de,
{
    #[inline(always)]
    fn borrow_decode<D: BorrowDecoder<'de, Context = Context>>(
        decoder: &mut D
    ) -> Result<Self, DecodeError> {
        let vec = Vec::borrow_decode(decoder)?;
        Ok(vec.into())
    }
}

#[cfg(target_has_atomic = "ptr")]
impl<Context, T> Decode<Context> for Arc<T>
where
    T: Decode<Context>,
{
    #[inline(always)]
    fn decode<D: Decoder<Context = Context>>(decoder: &mut D) -> Result<Self, DecodeError> {
        let t = T::decode(decoder)?;
        Ok(Self::new(t))
    }
}

#[cfg(target_has_atomic = "ptr")]
impl<Context> Decode<Context> for Arc<str> {
    #[inline(always)]
    fn decode<D: Decoder<Context = Context>>(decoder: &mut D) -> Result<Self, DecodeError> {
        let string = String::decode(decoder)?;
        Ok(string.into())
    }
}

#[cfg(target_has_atomic = "ptr")]
impl<'de, T, Context> BorrowDecode<'de, Context> for Arc<T>
where
    T: BorrowDecode<'de, Context>,
{
    #[inline(always)]
    fn borrow_decode<D: BorrowDecoder<'de, Context = Context>>(
        decoder: &mut D
    ) -> Result<Self, DecodeError> {
        let t = T::borrow_decode(decoder)?;
        Ok(Self::new(t))
    }
}

#[cfg(target_has_atomic = "ptr")]
impl<'de, Context> BorrowDecode<'de, Context> for Arc<str> {
    #[inline(always)]
    fn borrow_decode<D: BorrowDecoder<'de, Context = Context>>(
        decoder: &mut D
    ) -> Result<Self, DecodeError> {
        let string = String::decode(decoder)?;
        Ok(string.into())
    }
}

#[cfg(target_has_atomic = "ptr")]
impl<T> Encode for Arc<T>
where
    T: Encode + ?Sized,
{
    #[inline(always)]
    fn encode<E: Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), EncodeError> {
        T::encode(self, encoder)
    }
}

#[cfg(target_has_atomic = "ptr")]
impl<Context, T> Decode<Context> for Arc<[T]>
where
    T: Decode<Context> + 'static,
{
    #[inline(always)]
    fn decode<D: Decoder<Context = Context>>(decoder: &mut D) -> Result<Self, DecodeError> {
        let vec = Vec::decode(decoder)?;
        Ok(vec.into())
    }
}

#[cfg(target_has_atomic = "ptr")]
impl<'de, T, Context> BorrowDecode<'de, Context> for Arc<[T]>
where
    T: BorrowDecode<'de, Context> + 'de,
{
    #[inline(always)]
    fn borrow_decode<D: BorrowDecoder<'de, Context = Context>>(
        decoder: &mut D
    ) -> Result<Self, DecodeError> {
        let vec = Vec::borrow_decode(decoder)?;
        Ok(vec.into())
    }
}
