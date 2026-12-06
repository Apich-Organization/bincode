//! This module contains writer-based structs and traits.
//!
//! Because `std::io::Write` is only limited to `std` and not `core`, we provide our own [Writer].
#![allow(unsafe_code)]

use crate::error::EncodeError;

#[cfg(feature = "alloc")]
impl Writer for crate::alloc::vec::Vec<u8> {
    const SUPPORTS_CONTIGUOUS_UNCHECKED: bool = true;

    #[inline(always)]
    fn write(
        &mut self,
        bytes: &[u8],
    ) -> Result<(), EncodeError> {
        self.extend_from_slice(bytes);
        Ok(())
    }

    #[inline(always)]
    fn write_u8(
        &mut self,
        value: u8,
    ) -> Result<(), EncodeError> {
        self.push(value);
        Ok(())
    }

    #[inline(always)]
    fn write_u16(
        &mut self,
        value: u16,
    ) -> Result<(), EncodeError> {
        self.reserve(2);
        unsafe {
            let len = self.len();
            core::ptr::write_unaligned(self.as_mut_ptr().add(len).cast::<u16>(), value);
            self.set_len(len + 2);
        }
        Ok(())
    }

    #[inline(always)]
    fn write_u32(
        &mut self,
        value: u32,
    ) -> Result<(), EncodeError> {
        self.reserve(4);
        unsafe {
            let len = self.len();
            core::ptr::write_unaligned(self.as_mut_ptr().add(len).cast::<u32>(), value);
            self.set_len(len + 4);
        }
        Ok(())
    }

    #[inline(always)]
    fn write_u64(
        &mut self,
        value: u64,
    ) -> Result<(), EncodeError> {
        self.reserve(8);
        unsafe {
            let len = self.len();
            core::ptr::write_unaligned(self.as_mut_ptr().add(len).cast::<u64>(), value);
            self.set_len(len + 8);
        }
        Ok(())
    }

    #[inline(always)]
    fn write_u128(
        &mut self,
        value: u128,
    ) -> Result<(), EncodeError> {
        self.reserve(16);
        unsafe {
            let len = self.len();
            core::ptr::write_unaligned(self.as_mut_ptr().add(len).cast::<u128>(), value);
            self.set_len(len + 16);
        }
        Ok(())
    }

    #[inline(always)]
    fn as_mut_slice_for_unchecked(
        &mut self,
        len: usize,
    ) -> Option<Result<*mut u8, EncodeError>> {
        self.reserve(len);
        // SAFETY: reserve(len) ensures spare capacity of at least `len`.
        Some(Ok(unsafe { self.as_mut_ptr().add(self.len()) }))
    }

    #[inline(always)]
    unsafe fn advance_unchecked(
        &mut self,
        len: usize,
    ) {
        // SAFETY: caller reserved `len` and initialized all `len` bytes.
        unsafe { self.set_len(self.len() + len) };
    }

    #[inline(always)]
    fn write_tag_u16(
        &mut self,
        tag: u8,
        val: u16,
    ) -> Result<(), EncodeError> {
        self.reserve(3);
        unsafe {
            let len = self.len();
            let p = self.as_mut_ptr().add(len);
            *p = tag;
            core::ptr::write_unaligned(p.add(1).cast::<u16>(), val);
            self.set_len(len + 3);
        }
        Ok(())
    }

    #[inline(always)]
    fn write_tag_u32(
        &mut self,
        tag: u8,
        val: u32,
    ) -> Result<(), EncodeError> {
        self.reserve(5);
        unsafe {
            let len = self.len();
            let p = self.as_mut_ptr().add(len);
            *p = tag;
            core::ptr::write_unaligned(p.add(1).cast::<u32>(), val);
            self.set_len(len + 5);
        }
        Ok(())
    }

    #[inline(always)]
    fn write_tag_u64(
        &mut self,
        tag: u8,
        val: u64,
    ) -> Result<(), EncodeError> {
        self.reserve(9);
        unsafe {
            let len = self.len();
            let p = self.as_mut_ptr().add(len);
            *p = tag;
            core::ptr::write_unaligned(p.add(1).cast::<u64>(), val);
            self.set_len(len + 9);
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

/// Trait that indicates that a struct can be used as a destination to encode data too. This is used by [Encode]
///
/// [Encode]: ../trait.Encode.html
pub trait Writer {
    /// Write `bytes` to the underlying writer. Exactly `bytes.len()` bytes must be written, or else an error should be returned.
    ///
    /// # Errors
    ///
    /// Returns `EncodeError::UnexpectedEnd` if the writer does not have enough space.
    fn write(
        &mut self,
        bytes: &[u8],
    ) -> Result<(), EncodeError>;

    /// Write a single byte to the underlying writer.
    ///
    /// # Errors
    ///
    /// Returns `EncodeError::UnexpectedEnd` if the writer does not have enough space.
    #[inline(always)]
    fn write_u8(
        &mut self,
        value: u8,
    ) -> Result<(), EncodeError> {
        self.write(&[value])
    }

    /// Write a `u16` to the underlying writer.
    ///
    /// # Errors
    ///
    /// Returns `EncodeError::UnexpectedEnd` if the writer does not have enough space.
    #[inline(always)]
    fn write_u16(
        &mut self,
        value: u16,
    ) -> Result<(), EncodeError> {
        self.write(&value.to_ne_bytes())
    }

    /// Write a `u32` to the underlying writer.
    ///
    /// # Errors
    ///
    /// Returns `EncodeError::UnexpectedEnd` if the writer does not have enough space.
    #[inline(always)]
    fn write_u32(
        &mut self,
        value: u32,
    ) -> Result<(), EncodeError> {
        self.write(&value.to_ne_bytes())
    }

    /// Write a `u64` to the underlying writer.
    ///
    /// # Errors
    ///
    /// Returns `EncodeError::UnexpectedEnd` if the writer does not have enough space.
    #[inline(always)]
    fn write_u64(
        &mut self,
        value: u64,
    ) -> Result<(), EncodeError> {
        self.write(&value.to_ne_bytes())
    }

    /// Write a `u128` to the underlying writer.
    ///
    /// # Errors
    ///
    /// Returns `EncodeError::UnexpectedEnd` if the writer does not have enough space.
    #[inline(always)]
    fn write_u128(
        &mut self,
        value: u128,
    ) -> Result<(), EncodeError> {
        self.write(&value.to_ne_bytes())
    }

    /// `true` when [`Writer::as_mut_slice_for_unchecked`] can hand out a contiguous region of
    /// writable bytes for this writer.
    #[doc(hidden)]
    const SUPPORTS_CONTIGUOUS_UNCHECKED: bool = false;

    /// `true` when this writer is [`SizeWriter`] (counts bytes without storing payload).
    #[doc(hidden)]
    const IS_SIZE_WRITER: bool = false;

    /// Returns a raw pointer to at least `len` contiguous writable bytes if supported by this writer.
    ///
    /// # Errors
    ///
    /// Returns `EncodeError::UnexpectedEnd` if the writer does not have enough space.
    #[doc(hidden)]
    #[inline(always)]
    fn as_mut_slice_for_unchecked(
        &mut self,
        _len: usize,
    ) -> Option<Result<*mut u8, EncodeError>> {
        None
    }

    /// Advances the writer by `len` bytes after writing via `as_mut_slice_for_unchecked`.
    ///
    /// # Safety
    ///
    /// The caller must have obtained a pointer via `as_mut_slice_for_unchecked(len)` and
    /// initialized all `len` bytes.
    #[doc(hidden)]
    #[inline(always)]
    unsafe fn advance_unchecked(
        &mut self,
        _len: usize,
    ) {
    }

    /// Fast path for [`SizeWriter`] to account for `len` bytes in O(1).
    /// Returns `true` if the writer handled the entire write by updating its byte count.
    #[doc(hidden)]
    #[inline(always)]
    fn write_fixed_size_hint(
        &mut self,
        _len: usize,
    ) -> bool {
        false
    }

    /// Writes a 1-byte tag followed by a raw `u16` (3 bytes total).
    ///
    /// # Errors
    ///
    /// Returns `EncodeError::UnexpectedEnd` if the writer does not have enough space.
    #[doc(hidden)]
    #[inline(always)]
    fn write_tag_u16(
        &mut self,
        tag: u8,
        val: u16,
    ) -> Result<(), EncodeError> {
        let bytes = val.to_ne_bytes();
        self.write(&[tag, bytes[0], bytes[1]])
    }

    /// Writes a 1-byte tag followed by a raw `u32` (5 bytes total).
    ///
    /// # Errors
    ///
    /// Returns `EncodeError::UnexpectedEnd` if the writer does not have enough space.
    #[doc(hidden)]
    #[inline(always)]
    fn write_tag_u32(
        &mut self,
        tag: u8,
        val: u32,
    ) -> Result<(), EncodeError> {
        let bytes = val.to_ne_bytes();
        self.write(&[tag, bytes[0], bytes[1], bytes[2], bytes[3]])
    }

    /// Writes a 1-byte tag followed by a raw `u64` (9 bytes total).
    ///
    /// # Errors
    ///
    /// Returns `EncodeError::UnexpectedEnd` if the writer does not have enough space.
    #[doc(hidden)]
    #[inline(always)]
    fn write_tag_u64(
        &mut self,
        tag: u8,
        val: u64,
    ) -> Result<(), EncodeError> {
        let bytes = val.to_ne_bytes();
        self.write(&[
            tag, bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
        ])
    }

    /// Writes a 1-byte tag followed by a big-endian `u16` (3 bytes total).
    ///
    /// # Errors
    ///
    /// Returns `EncodeError::UnexpectedEnd` if the writer does not have enough space.
    #[doc(hidden)]
    #[inline(always)]
    fn write_tag_u16_be(
        &mut self,
        tag: u8,
        val: u16,
    ) -> Result<(), EncodeError> {
        self.write_tag_u16(tag, val.to_be())
    }

    /// Writes a 1-byte tag followed by a big-endian `u32` (5 bytes total).
    ///
    /// # Errors
    ///
    /// Returns `EncodeError::UnexpectedEnd` if the writer does not have enough space.
    #[doc(hidden)]
    #[inline(always)]
    fn write_tag_u32_be(
        &mut self,
        tag: u8,
        val: u32,
    ) -> Result<(), EncodeError> {
        self.write_tag_u32(tag, val.to_be())
    }

    /// Writes a 1-byte tag followed by a big-endian `u64` (9 bytes total).
    ///
    /// # Errors
    ///
    /// Returns `EncodeError::UnexpectedEnd` if the writer does not have enough space.
    #[doc(hidden)]
    #[inline(always)]
    fn write_tag_u64_be(
        &mut self,
        tag: u8,
        val: u64,
    ) -> Result<(), EncodeError> {
        self.write_tag_u64(tag, val.to_be())
    }
}

impl<T: Writer> Writer for &mut T {
    #[inline(always)]
    fn write(
        &mut self,
        bytes: &[u8],
    ) -> Result<(), EncodeError> {
        (**self).write(bytes)
    }

    #[inline(always)]
    fn write_u8(
        &mut self,
        value: u8,
    ) -> Result<(), EncodeError> {
        (**self).write_u8(value)
    }

    #[inline(always)]
    fn write_u16(
        &mut self,
        value: u16,
    ) -> Result<(), EncodeError> {
        (**self).write_u16(value)
    }

    #[inline(always)]
    fn write_u32(
        &mut self,
        value: u32,
    ) -> Result<(), EncodeError> {
        (**self).write_u32(value)
    }

    #[inline(always)]
    fn write_u64(
        &mut self,
        value: u64,
    ) -> Result<(), EncodeError> {
        (**self).write_u64(value)
    }

    #[inline(always)]
    fn write_u128(
        &mut self,
        value: u128,
    ) -> Result<(), EncodeError> {
        (**self).write_u128(value)
    }

    #[inline(always)]
    fn as_mut_slice_for_unchecked(
        &mut self,
        len: usize,
    ) -> Option<Result<*mut u8, EncodeError>> {
        (**self).as_mut_slice_for_unchecked(len)
    }

    #[inline(always)]
    unsafe fn advance_unchecked(
        &mut self,
        len: usize,
    ) {
        // SAFETY: forwarded to inner writer with the same preconditions.
        unsafe { (**self).advance_unchecked(len) };
    }

    #[inline(always)]
    fn write_fixed_size_hint(
        &mut self,
        len: usize,
    ) -> bool {
        (**self).write_fixed_size_hint(len)
    }

    #[inline(always)]
    fn write_tag_u16(
        &mut self,
        tag: u8,
        val: u16,
    ) -> Result<(), EncodeError> {
        (**self).write_tag_u16(tag, val)
    }

    #[inline(always)]
    fn write_tag_u32(
        &mut self,
        tag: u8,
        val: u32,
    ) -> Result<(), EncodeError> {
        (**self).write_tag_u32(tag, val)
    }

    #[inline(always)]
    fn write_tag_u64(
        &mut self,
        tag: u8,
        val: u64,
    ) -> Result<(), EncodeError> {
        (**self).write_tag_u64(tag, val)
    }

    #[inline(always)]
    fn write_tag_u16_be(
        &mut self,
        tag: u8,
        val: u16,
    ) -> Result<(), EncodeError> {
        (**self).write_tag_u16_be(tag, val)
    }

    #[inline(always)]
    fn write_tag_u32_be(
        &mut self,
        tag: u8,
        val: u32,
    ) -> Result<(), EncodeError> {
        (**self).write_tag_u32_be(tag, val)
    }

    #[inline(always)]
    fn write_tag_u64_be(
        &mut self,
        tag: u8,
        val: u64,
    ) -> Result<(), EncodeError> {
        (**self).write_tag_u64_be(tag, val)
    }
}

/// A helper struct that implements `Writer` for a `&[u8]` slice.
///
/// ```
/// use bincode_next::enc::write::SliceWriter;
/// use bincode_next::enc::write::Writer;
///
/// let destination = &mut [0u8; 100];
/// let mut writer = SliceWriter::new(destination);
/// writer.write(&[1, 2, 3, 4, 5]).unwrap();
///
/// assert_eq!(writer.bytes_written(), 5);
/// assert_eq!(destination[0..6], [1, 2, 3, 4, 5, 0]);
/// ```
pub struct SliceWriter<'storage> {
    cur: *mut u8,
    end: *mut u8,
    start: *mut u8,
    _marker: core::marker::PhantomData<&'storage mut [u8]>,
}

// SAFETY: `SliceWriter` holds exclusive access to `&'storage mut [u8]`.
unsafe impl Send for SliceWriter<'_> {}
// SAFETY: `SliceWriter` holds exclusive access to `&'storage mut [u8]`.
unsafe impl Sync for SliceWriter<'_> {}

impl<'storage> SliceWriter<'storage> {
    /// Create a new instance of `SliceWriter` with the given byte array.
    #[inline(always)]
    pub const fn new(bytes: &'storage mut [u8]) -> Self {
        let start = bytes.as_mut_ptr();
        // SAFETY: `start.add(bytes.len())` is within or one past the end of `bytes`.
        let end = unsafe { start.add(bytes.len()) };
        Self {
            cur: start,
            end,
            start,
            _marker: core::marker::PhantomData,
        }
    }

    /// Create a new `SliceWriter` over uninitialized `MaybeUninit<u8>` spare capacity.
    #[cfg(feature = "alloc")]
    #[inline(always)]
    pub(crate) const fn from_uninit(bytes: &'storage mut [core::mem::MaybeUninit<u8>]) -> Self {
        let start = bytes.as_mut_ptr().cast::<u8>();
        // SAFETY: `start.add(bytes.len())` is within or one past the end of `bytes`.
        let end = unsafe { start.add(bytes.len()) };
        Self {
            cur: start,
            end,
            start,
            _marker: core::marker::PhantomData,
        }
    }

    #[inline(always)]
    const fn remaining(&self) -> usize {
        // SAFETY: `self.cur <= self.end` is maintained as a struct invariant within the same slice.
        unsafe { self.end.offset_from_unsigned(self.cur) }
    }

    /// Return the amount of bytes written so far.
    #[inline(always)]
    #[must_use]
    pub const fn bytes_written(&self) -> usize {
        // SAFETY: `self.start <= self.cur` is maintained as a struct invariant within the same slice.
        unsafe { self.cur.offset_from_unsigned(self.start) }
    }
}

impl Writer for SliceWriter<'_> {
    #[inline(always)]
    fn write(
        &mut self,
        bytes: &[u8],
    ) -> Result<(), EncodeError> {
        if crate::utils::is_unlikely!(bytes.len() > self.remaining()) {
            return crate::error::cold_encode_error_unexpected_end();
        }
        // SAFETY: `bytes.len() <= self.remaining()` is checked above.
        unsafe {
            core::ptr::copy_nonoverlapping(bytes.as_ptr(), self.cur, bytes.len());
            self.cur = self.cur.add(bytes.len());
        }

        Ok(())
    }

    #[inline(always)]
    fn write_u8(
        &mut self,
        value: u8,
    ) -> Result<(), EncodeError> {
        if crate::utils::is_unlikely!(self.cur >= self.end) {
            return crate::error::cold_encode_error_unexpected_end();
        }
        // SAFETY: `self.cur < self.end` is checked above.
        unsafe {
            *self.cur = value;
            self.cur = self.cur.add(1);
        }

        Ok(())
    }

    #[inline(always)]
    fn write_u16(
        &mut self,
        value: u16,
    ) -> Result<(), EncodeError> {
        if crate::utils::is_unlikely!(self.remaining() < 2) {
            return crate::error::cold_encode_error_unexpected_end();
        }
        // SAFETY: `self.remaining() >= 2` is checked above.
        unsafe {
            core::ptr::write_unaligned(self.cur.cast::<u16>(), value);
            self.cur = self.cur.add(2);
        }

        Ok(())
    }

    #[inline(always)]
    fn write_u32(
        &mut self,
        value: u32,
    ) -> Result<(), EncodeError> {
        if crate::utils::is_unlikely!(self.remaining() < 4) {
            return crate::error::cold_encode_error_unexpected_end();
        }
        // SAFETY: `self.remaining() >= 4` is checked above.
        unsafe {
            core::ptr::write_unaligned(self.cur.cast::<u32>(), value);
            self.cur = self.cur.add(4);
        }

        Ok(())
    }

    #[inline(always)]
    fn write_u64(
        &mut self,
        value: u64,
    ) -> Result<(), EncodeError> {
        if crate::utils::is_unlikely!(self.remaining() < 8) {
            return crate::error::cold_encode_error_unexpected_end();
        }
        // SAFETY: `self.remaining() >= 8` is checked above.
        unsafe {
            core::ptr::write_unaligned(self.cur.cast::<u64>(), value);
            self.cur = self.cur.add(8);
        }

        Ok(())
    }

    #[inline(always)]
    fn write_u128(
        &mut self,
        value: u128,
    ) -> Result<(), EncodeError> {
        if crate::utils::is_unlikely!(self.remaining() < 16) {
            return crate::error::cold_encode_error_unexpected_end();
        }
        // SAFETY: `self.remaining() >= 16` is checked above.
        unsafe {
            core::ptr::write_unaligned(self.cur.cast::<u128>(), value);
            self.cur = self.cur.add(16);
        }

        Ok(())
    }

    #[inline(always)]
    fn as_mut_slice_for_unchecked(
        &mut self,
        len: usize,
    ) -> Option<Result<*mut u8, EncodeError>> {
        if crate::utils::is_unlikely!(len > self.remaining()) {
            Some(crate::error::cold_encode_error_unexpected_end())
        } else {
            Some(Ok(self.cur))
        }
    }

    #[inline(always)]
    unsafe fn advance_unchecked(
        &mut self,
        len: usize,
    ) {
        // SAFETY: caller verified `len <= self.remaining()` via `as_mut_slice_for_unchecked`.
        self.cur = unsafe { self.cur.add(len) };
    }

    #[inline(always)]
    fn write_tag_u16(
        &mut self,
        tag: u8,
        val: u16,
    ) -> Result<(), EncodeError> {
        if crate::utils::is_unlikely!(self.remaining() < 3) {
            return crate::error::cold_encode_error_unexpected_end();
        }
        // SAFETY: `self.remaining() >= 3` is checked above.
        unsafe {
            *self.cur = tag;
            core::ptr::write_unaligned(self.cur.add(1).cast::<u16>(), val);
            self.cur = self.cur.add(3);
        }
        Ok(())
    }

    #[inline(always)]
    fn write_tag_u32(
        &mut self,
        tag: u8,
        val: u32,
    ) -> Result<(), EncodeError> {
        if crate::utils::is_unlikely!(self.remaining() < 5) {
            return crate::error::cold_encode_error_unexpected_end();
        }
        // SAFETY: `self.remaining() >= 5` is checked above.
        unsafe {
            *self.cur = tag;
            core::ptr::write_unaligned(self.cur.add(1).cast::<u32>(), val);
            self.cur = self.cur.add(5);
        }
        Ok(())
    }

    #[inline(always)]
    fn write_tag_u64(
        &mut self,
        tag: u8,
        val: u64,
    ) -> Result<(), EncodeError> {
        if crate::utils::is_unlikely!(self.remaining() < 9) {
            return crate::error::cold_encode_error_unexpected_end();
        }
        // SAFETY: `self.remaining() >= 9` is checked above.
        unsafe {
            *self.cur = tag;
            core::ptr::write_unaligned(self.cur.add(1).cast::<u64>(), val);
            self.cur = self.cur.add(9);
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

/// A writer over a pre-validated `*mut u8` pointer with zero bounds checks.
#[doc(hidden)]
pub struct UncheckedSliceWriter {
    pub(crate) ptr: *mut u8,
}

impl UncheckedSliceWriter {
    /// Constructs an unchecked slice writer from a pointer known to have enough writable bytes.
    ///
    /// # Safety
    ///
    /// The caller must ensure `ptr` is valid for writing at least as many bytes as all subsequent
    /// encode operations on this writer will produce.
    #[inline(always)]
    #[must_use]
    pub(crate) const unsafe fn new(ptr: *mut u8) -> Self {
        Self { ptr }
    }
}

impl Writer for UncheckedSliceWriter {
    #[inline(always)]
    fn write(
        &mut self,
        bytes: &[u8],
    ) -> Result<(), EncodeError> {
        // SAFETY: caller guaranteed enough writable bytes for all writes on this writer.
        unsafe {
            core::ptr::copy_nonoverlapping(bytes.as_ptr(), self.ptr, bytes.len());
            self.ptr = self.ptr.add(bytes.len());
        }
        Ok(())
    }

    #[inline(always)]
    fn write_u8(
        &mut self,
        value: u8,
    ) -> Result<(), EncodeError> {
        // SAFETY: caller guaranteed enough writable bytes for all writes on this writer.
        unsafe {
            *self.ptr = value;
            self.ptr = self.ptr.add(1);
        }
        Ok(())
    }

    #[inline(always)]
    fn write_u16(
        &mut self,
        value: u16,
    ) -> Result<(), EncodeError> {
        // SAFETY: caller guaranteed enough writable bytes for all writes on this writer.
        unsafe {
            core::ptr::write_unaligned(self.ptr.cast::<u16>(), value);
            self.ptr = self.ptr.add(2);
        }
        Ok(())
    }

    #[inline(always)]
    fn write_u32(
        &mut self,
        value: u32,
    ) -> Result<(), EncodeError> {
        // SAFETY: caller guaranteed enough writable bytes for all writes on this writer.
        unsafe {
            core::ptr::write_unaligned(self.ptr.cast::<u32>(), value);
            self.ptr = self.ptr.add(4);
        }
        Ok(())
    }

    #[inline(always)]
    fn write_u64(
        &mut self,
        value: u64,
    ) -> Result<(), EncodeError> {
        // SAFETY: caller guaranteed enough writable bytes for all writes on this writer.
        unsafe {
            core::ptr::write_unaligned(self.ptr.cast::<u64>(), value);
            self.ptr = self.ptr.add(8);
        }
        Ok(())
    }

    #[inline(always)]
    fn write_u128(
        &mut self,
        value: u128,
    ) -> Result<(), EncodeError> {
        // SAFETY: caller guaranteed enough writable bytes for all writes on this writer.
        unsafe {
            core::ptr::write_unaligned(self.ptr.cast::<u128>(), value);
            self.ptr = self.ptr.add(16);
        }
        Ok(())
    }

    #[inline(always)]
    fn write_tag_u16(
        &mut self,
        tag: u8,
        val: u16,
    ) -> Result<(), EncodeError> {
        // SAFETY: caller guaranteed enough writable bytes for all writes on this writer.
        unsafe {
            *self.ptr = tag;
            core::ptr::write_unaligned(self.ptr.add(1).cast::<u16>(), val);
            self.ptr = self.ptr.add(3);
        }
        Ok(())
    }

    #[inline(always)]
    fn write_tag_u32(
        &mut self,
        tag: u8,
        val: u32,
    ) -> Result<(), EncodeError> {
        // SAFETY: caller guaranteed enough writable bytes for all writes on this writer.
        unsafe {
            *self.ptr = tag;
            core::ptr::write_unaligned(self.ptr.add(1).cast::<u32>(), val);
            self.ptr = self.ptr.add(5);
        }
        Ok(())
    }

    #[inline(always)]
    fn write_tag_u64(
        &mut self,
        tag: u8,
        val: u64,
    ) -> Result<(), EncodeError> {
        // SAFETY: caller guaranteed enough writable bytes for all writes on this writer.
        unsafe {
            *self.ptr = tag;
            core::ptr::write_unaligned(self.ptr.add(1).cast::<u64>(), val);
            self.ptr = self.ptr.add(9);
        }
        Ok(())
    }
}

/// A writer that counts how many bytes were written. This is useful for e.g. pre-allocating buffers before writing to them.
#[derive(Default)]
pub struct SizeWriter {
    /// the amount of bytes that were written so far
    pub bytes_written: usize,
}
impl Writer for SizeWriter {
    const IS_SIZE_WRITER: bool = true;

    #[inline(always)]
    fn write(
        &mut self,
        bytes: &[u8],
    ) -> Result<(), EncodeError> {
        self.bytes_written += bytes.len();

        Ok(())
    }

    #[inline(always)]
    fn write_u8(
        &mut self,
        _: u8,
    ) -> Result<(), EncodeError> {
        self.bytes_written += 1;

        Ok(())
    }

    #[inline(always)]
    fn write_u16(
        &mut self,
        _: u16,
    ) -> Result<(), EncodeError> {
        self.bytes_written += 2;

        Ok(())
    }

    #[inline(always)]
    fn write_u32(
        &mut self,
        _: u32,
    ) -> Result<(), EncodeError> {
        self.bytes_written += 4;

        Ok(())
    }

    #[inline(always)]
    fn write_u64(
        &mut self,
        _: u64,
    ) -> Result<(), EncodeError> {
        self.bytes_written += 8;

        Ok(())
    }

    #[inline(always)]
    fn write_u128(
        &mut self,
        _: u128,
    ) -> Result<(), EncodeError> {
        self.bytes_written += 16;

        Ok(())
    }

    #[inline(always)]
    fn write_fixed_size_hint(
        &mut self,
        len: usize,
    ) -> bool {
        self.bytes_written += len;
        true
    }

    #[inline(always)]
    fn write_tag_u16(
        &mut self,
        _: u8,
        _: u16,
    ) -> Result<(), EncodeError> {
        self.bytes_written += 3;
        Ok(())
    }

    #[inline(always)]
    fn write_tag_u32(
        &mut self,
        _: u8,
        _: u32,
    ) -> Result<(), EncodeError> {
        self.bytes_written += 5;
        Ok(())
    }

    #[inline(always)]
    fn write_tag_u64(
        &mut self,
        _: u8,
        _: u64,
    ) -> Result<(), EncodeError> {
        self.bytes_written += 9;
        Ok(())
    }

    #[inline(always)]
    fn write_tag_u16_be(
        &mut self,
        _: u8,
        _: u16,
    ) -> Result<(), EncodeError> {
        self.bytes_written += 3;
        Ok(())
    }

    #[inline(always)]
    fn write_tag_u32_be(
        &mut self,
        _: u8,
        _: u32,
    ) -> Result<(), EncodeError> {
        self.bytes_written += 5;
        Ok(())
    }

    #[inline(always)]
    fn write_tag_u64_be(
        &mut self,
        _: u8,
        _: u64,
    ) -> Result<(), EncodeError> {
        self.bytes_written += 9;
        Ok(())
    }
}
