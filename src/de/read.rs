//! This module contains reader-based structs and traits.
//!
//! Because `std::io::Read` is only limited to `std` and not `core`, we provide 2 alternative readers.
//!
//! [`Reader`\] is a reader for sources that do not own their data. It is assumed that the reader's data is dropped after the `read` method is called. This reader is incapable of reading borrowed data, like `&str` and `&[u8]`.
//!
//! [`BorrowReader`\] is an extension of `Reader` that also allows returning borrowed data. A `BorrowReader` allows reading `&str` and `&[u8]`.
//!
//! Specifically the `Reader` trait is used by [`Decode`\] and the `BorrowReader` trait is used by [`BorrowDecode`\].
//!
//! [Decode]: ../trait.Decode.html
//! [BorrowDecode]: ../trait.BorrowDecode.html
#![allow(unsafe_code)]

use crate::error::DecodeError;
use core::mem::MaybeUninit;

/// Read into uninitialized storage without exposing uninitialized bytes to a safe reader.
/// On success, every byte in `destination` is initialized, even if `read` did not write it.
#[inline(always)]
pub(crate) fn read_uninit<R: Reader>(
    reader: &mut R,
    destination: &mut [MaybeUninit<u8>],
) -> Result<(), DecodeError> {
    reader.read_uninit(destination)
}

/// A reader for owned data. See the module documentation for more information.
pub trait Reader {
    /// Fill the given `bytes` argument with values. Exactly the length of the given slice must be filled, or else an error must be returned.
    /// The buffer is initialized, and implementations may inspect its contents before writing.
    ///
    /// # Errors
    ///
    /// Returns `DecodeError::UnexpectedEnd` if the reader does not have enough bytes.
    fn read(
        &mut self,
        bytes: &mut [u8],
    ) -> Result<(), DecodeError>;

    /// Read into uninitialized storage without exposing uninitialized bytes to a safe reader.
    /// On success, every byte in `destination` is initialized, even if `read` did not write it.
    ///
    /// # Errors
    ///
    /// Returns `DecodeError::UnexpectedEnd` if the reader does not have enough bytes.
    #[inline(always)]
    fn read_uninit(
        &mut self,
        destination: &mut [MaybeUninit<u8>],
    ) -> Result<(), DecodeError> {
        let len = destination.len();
        if let Some(source) = self.peek_read(len) {
            // Reader is safe to implement, so do not trust the returned slice's length for safety.
            let Some(source) = source.get(..len) else {
                return crate::error::cold_decode_error_unexpected_end(len - source.len());
            };
            // SAFETY: source contains len initialized bytes, and destination is a distinct, writable
            // slice of the same length. Copying into MaybeUninit storage initializes these bytes.
            unsafe {
                core::ptr::copy_nonoverlapping(
                    source.as_ptr(),
                    destination.as_mut_ptr().cast::<u8>(),
                    len,
                );
            }
            self.consume(len);
            Ok(())
        } else {
            destination.fill(MaybeUninit::new(0));
            // SAFETY: every byte was initialized above, and MaybeUninit<u8> has the layout of u8.
            let bytes = unsafe {
                core::slice::from_raw_parts_mut(destination.as_mut_ptr().cast::<u8>(), len)
            };
            self.read(bytes)
        }
    }

    /// Returns a raw pointer to at least `len` contiguous readable bytes if supported by this reader.
    ///
    /// # Errors
    ///
    /// Returns `DecodeError::UnexpectedEnd` if fewer than `len` bytes remain.
    #[doc(hidden)]
    #[inline(always)]
    fn as_slice_for_unchecked(
        &mut self,
        _len: usize,
    ) -> Option<Result<*const u8, DecodeError>> {
        None
    }

    /// Advances the reader by `len` bytes without bounds checking.
    ///
    /// # Safety
    ///
    /// The caller must have verified via `as_slice_for_unchecked(len)` that at least `len` bytes
    /// are available and have not been consumed since that check.
    #[doc(hidden)]
    #[inline(always)]
    unsafe fn advance_unchecked(
        &mut self,
        _len: usize,
    ) {
    }

    /// Returns the number of remaining readable bytes if known without reading or blocking.
    #[doc(hidden)]
    #[inline(always)]
    fn remaining_bytes(&self) -> Option<usize> {
        None
    }

    /// Read a single byte from the reader.
    ///
    /// # Errors
    ///
    /// Returns an error if the operation fails.
    #[inline(always)]
    fn read_u8(&mut self) -> Result<u8, DecodeError> {
        if let Some(buf) = self.peek_read(1).filter(|b| !b.is_empty()) {
            let val = buf[0];
            self.consume(1);
            Ok(val)
        } else {
            let mut byte = [0u8; 1];
            self.read(&mut byte)?;
            Ok(byte[0])
        }
    }

    /// Read a `u16` from the reader.
    ///
    /// # Errors
    ///
    /// Returns an error if the operation fails.
    #[inline(always)]
    fn read_u16(&mut self) -> Result<u16, DecodeError> {
        if let Some(buf) = self.peek_read(2).filter(|b| b.len() >= 2) {
            let val = unsafe { core::ptr::read_unaligned(buf.as_ptr().cast::<u16>()) };
            self.consume(2);
            Ok(val)
        } else {
            let mut bytes = [0u8; 2];
            self.read(&mut bytes)?;
            Ok(u16::from_ne_bytes(bytes))
        }
    }

    /// Read a `u32` from the reader.
    ///
    /// # Errors
    ///
    /// Returns an error if the operation fails.
    #[inline(always)]
    fn read_u32(&mut self) -> Result<u32, DecodeError> {
        if let Some(buf) = self.peek_read(4).filter(|b| b.len() >= 4) {
            let val = unsafe { core::ptr::read_unaligned(buf.as_ptr().cast::<u32>()) };
            self.consume(4);
            Ok(val)
        } else {
            let mut bytes = [0u8; 4];
            self.read(&mut bytes)?;
            Ok(u32::from_ne_bytes(bytes))
        }
    }

    /// Read a `u64` from the reader.
    ///
    /// # Errors
    ///
    /// Returns an error if the operation fails.
    #[inline(always)]
    fn read_u64(&mut self) -> Result<u64, DecodeError> {
        if let Some(buf) = self.peek_read(8).filter(|b| b.len() >= 8) {
            let val = unsafe { core::ptr::read_unaligned(buf.as_ptr().cast::<u64>()) };
            self.consume(8);
            Ok(val)
        } else {
            let mut bytes = [0u8; 8];
            self.read(&mut bytes)?;
            Ok(u64::from_ne_bytes(bytes))
        }
    }

    /// Read a `u128` from the reader.
    ///
    /// # Errors
    ///
    /// Returns an error if the operation fails.
    #[inline(always)]
    fn read_u128(&mut self) -> Result<u128, DecodeError> {
        if let Some(buf) = self.peek_read(16).filter(|b| b.len() >= 16) {
            let val = unsafe { core::ptr::read_unaligned(buf.as_ptr().cast::<u128>()) };
            self.consume(16);
            Ok(val)
        } else {
            let mut bytes = [0u8; 16];
            self.read(&mut bytes)?;
            Ok(u128::from_ne_bytes(bytes))
        }
    }

    /// If this reader wraps a buffer of any kind, this function lets callers access contents of
    /// the buffer without passing data through a buffer first.
    #[inline(always)]
    fn peek_read(
        &mut self,
        _: usize,
    ) -> Option<&[u8]> {
        None
    }

    /// If an implementation of `peek_read` is provided, an implementation of this function
    /// must be provided so that subsequent reads or peek-reads do not return the same bytes
    #[inline(always)]
    fn consume(
        &mut self,
        _: usize,
    ) {
    }

    /// Returns the next byte without consuming it.
    #[inline(always)]
    fn peek_u8(&mut self) -> Option<u8> {
        self.peek_read(1).and_then(|b| b.first().copied())
    }
}

impl<T> Reader for &mut T
where
    T: Reader,
{
    #[inline(always)]
    fn read(
        &mut self,
        bytes: &mut [u8],
    ) -> Result<(), DecodeError> {
        (**self).read(bytes)
    }

    #[inline(always)]
    fn peek_read(
        &mut self,
        n: usize,
    ) -> Option<&[u8]> {
        (**self).peek_read(n).filter(|b| b.len() >= n)
    }

    #[inline(always)]
    fn consume(
        &mut self,
        n: usize,
    ) {
        (*self).consume(n);
    }

    #[inline(always)]
    fn read_uninit(
        &mut self,
        destination: &mut [MaybeUninit<u8>],
    ) -> Result<(), DecodeError> {
        (**self).read_uninit(destination)
    }

    #[inline(always)]
    fn as_slice_for_unchecked(
        &mut self,
        len: usize,
    ) -> Option<Result<*const u8, DecodeError>> {
        (**self).as_slice_for_unchecked(len)
    }

    #[inline(always)]
    unsafe fn advance_unchecked(
        &mut self,
        len: usize,
    ) {
        // SAFETY: forwarded to inner reader with the same preconditions.
        unsafe { (**self).advance_unchecked(len) };
    }

    #[inline(always)]
    fn remaining_bytes(&self) -> Option<usize> {
        (**self).remaining_bytes()
    }

    #[inline(always)]
    fn read_u8(&mut self) -> Result<u8, DecodeError> {
        (**self).read_u8()
    }

    #[inline(always)]
    fn read_u16(&mut self) -> Result<u16, DecodeError> {
        (**self).read_u16()
    }

    #[inline(always)]
    fn read_u32(&mut self) -> Result<u32, DecodeError> {
        (**self).read_u32()
    }

    #[inline(always)]
    fn read_u64(&mut self) -> Result<u64, DecodeError> {
        (**self).read_u64()
    }

    #[inline(always)]
    fn read_u128(&mut self) -> Result<u128, DecodeError> {
        (**self).read_u128()
    }
}

/// A reader for borrowed data. Implementers of this must also implement the [`Reader`\] trait. See the module documentation for more information.
pub trait BorrowReader<'storage>: Reader {
    /// Read exactly `length` bytes and return a slice to this data. If not enough bytes could be read, an error should be returned.
    ///
    /// *note*: Exactly `length` bytes must be returned. If less bytes are returned, bincode may panic. If more bytes are returned, the excess bytes may be discarded.
    ///
    /// # Errors
    ///
    /// Returns `DecodeError::UnexpectedEnd` if the reader does not have enough bytes.
    fn take_bytes(
        &mut self,
        length: usize,
    ) -> Result<&'storage [u8], DecodeError>;
}

/// A reader type for `&[u8]` slices. Implements both [`Reader`\] and [`BorrowReader`\], and thus can be used for borrowed data.
pub struct SliceReader<'storage> {
    cur: *const u8,
    end: *const u8,
    _marker: core::marker::PhantomData<&'storage [u8]>,
}

// SAFETY: `SliceReader` only holds shared access to `'storage [u8]`.
unsafe impl Send for SliceReader<'_> {}
// SAFETY: `SliceReader` only holds shared access to `'storage [u8]`.
unsafe impl Sync for SliceReader<'_> {}

impl<'storage> SliceReader<'storage> {
    /// Constructs a slice reader
    #[inline(always)]
    #[must_use]
    pub const fn new(bytes: &'storage [u8]) -> Self {
        let cur = bytes.as_ptr();
        // SAFETY: `cur.add(bytes.len())` is within or one past the end of `bytes`.
        let end = unsafe { cur.add(bytes.len()) };
        Self {
            cur,
            end,
            _marker: core::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub(crate) const fn remaining(&self) -> usize {
        // SAFETY: `self.cur <= self.end` is maintained as a struct invariant within the same slice.
        unsafe { self.end.offset_from_unsigned(self.cur) }
    }

    #[cfg(feature = "alloc")]
    #[inline(always)]
    pub(crate) const fn as_ptr(&self) -> *const u8 {
        self.cur
    }
}

impl<'storage> Reader for SliceReader<'storage> {
    #[inline(always)]
    fn read(
        &mut self,
        bytes: &mut [u8],
    ) -> Result<(), DecodeError> {
        let rem = self.remaining();
        if crate::utils::is_unlikely!(bytes.len() > rem) {
            return crate::error::cold_decode_error_unexpected_end(bytes.len() - rem);
        }
        // SAFETY: `bytes.len() <= self.remaining()` is checked above.
        unsafe {
            core::ptr::copy_nonoverlapping(self.cur, bytes.as_mut_ptr(), bytes.len());
            self.cur = self.cur.add(bytes.len());
        }

        Ok(())
    }

    #[inline(always)]
    fn read_uninit(
        &mut self,
        destination: &mut [MaybeUninit<u8>],
    ) -> Result<(), DecodeError> {
        let len = destination.len();
        let rem = self.remaining();
        if crate::utils::is_unlikely!(len > rem) {
            return crate::error::cold_decode_error_unexpected_end(len - rem);
        }
        // SAFETY: `len <= self.remaining()` is checked above.
        unsafe {
            core::ptr::copy_nonoverlapping(self.cur, destination.as_mut_ptr().cast::<u8>(), len);
            self.cur = self.cur.add(len);
        }
        Ok(())
    }

    #[inline(always)]
    fn as_slice_for_unchecked(
        &mut self,
        len: usize,
    ) -> Option<Result<*const u8, DecodeError>> {
        let rem = self.remaining();
        if crate::utils::is_unlikely!(len > rem) {
            Some(crate::error::cold_decode_error_unexpected_end(len - rem))
        } else {
            Some(Ok(self.cur))
        }
    }

    #[inline(always)]
    unsafe fn advance_unchecked(
        &mut self,
        len: usize,
    ) {
        // SAFETY: caller verified `len <= self.remaining()` via `as_slice_for_unchecked`.
        self.cur = unsafe { self.cur.add(len) };
    }

    #[inline(always)]
    fn remaining_bytes(&self) -> Option<usize> {
        Some(self.remaining())
    }

    #[inline(always)]
    fn peek_read(
        &mut self,
        n: usize,
    ) -> Option<&'storage [u8]> {
        if n <= self.remaining() {
            // SAFETY: `n <= self.remaining()`.
            Some(unsafe { core::slice::from_raw_parts(self.cur, n) })
        } else {
            None
        }
    }

    #[inline(always)]
    fn consume(
        &mut self,
        n: usize,
    ) {
        let rem = self.remaining();
        if n >= rem {
            self.cur = self.end;
        } else {
            // SAFETY: `n < rem`.
            self.cur = unsafe { self.cur.add(n) };
        }
    }

    #[inline(always)]
    fn peek_u8(&mut self) -> Option<u8> {
        if self.cur < self.end {
            // SAFETY: `self.cur < self.end`.
            Some(unsafe { *self.cur })
        } else {
            None
        }
    }

    #[inline(always)]
    fn read_u8(&mut self) -> Result<u8, DecodeError> {
        if crate::utils::is_unlikely!(self.cur >= self.end) {
            return crate::error::cold_decode_error_unexpected_end(1);
        }
        // SAFETY: `self.cur < self.end`.
        let byte = unsafe { *self.cur };
        self.cur = unsafe { self.cur.add(1) };
        Ok(byte)
    }

    #[inline(always)]
    fn read_u16(&mut self) -> Result<u16, DecodeError> {
        let rem = self.remaining();
        if crate::utils::is_unlikely!(rem < 2) {
            return crate::error::cold_decode_error_unexpected_end(2 - rem);
        }
        // SAFETY: `rem >= 2`.
        let val = unsafe { core::ptr::read_unaligned(self.cur.cast::<u16>()) };
        self.cur = unsafe { self.cur.add(2) };
        Ok(val)
    }

    #[inline(always)]
    fn read_u32(&mut self) -> Result<u32, DecodeError> {
        let rem = self.remaining();
        if crate::utils::is_unlikely!(rem < 4) {
            return crate::error::cold_decode_error_unexpected_end(4 - rem);
        }
        // SAFETY: `rem >= 4`.
        let val = unsafe { core::ptr::read_unaligned(self.cur.cast::<u32>()) };
        self.cur = unsafe { self.cur.add(4) };
        Ok(val)
    }

    #[inline(always)]
    fn read_u64(&mut self) -> Result<u64, DecodeError> {
        let rem = self.remaining();
        if crate::utils::is_unlikely!(rem < 8) {
            return crate::error::cold_decode_error_unexpected_end(8 - rem);
        }
        // SAFETY: `rem >= 8`.
        let val = unsafe { core::ptr::read_unaligned(self.cur.cast::<u64>()) };
        self.cur = unsafe { self.cur.add(8) };
        Ok(val)
    }

    #[inline(always)]
    fn read_u128(&mut self) -> Result<u128, DecodeError> {
        let rem = self.remaining();
        if crate::utils::is_unlikely!(rem < 16) {
            return crate::error::cold_decode_error_unexpected_end(16 - rem);
        }
        // SAFETY: `rem >= 16`.
        let val = unsafe { core::ptr::read_unaligned(self.cur.cast::<u128>()) };
        self.cur = unsafe { self.cur.add(16) };
        Ok(val)
    }
}

impl<'storage> BorrowReader<'storage> for SliceReader<'storage> {
    #[inline(always)]
    fn take_bytes(
        &mut self,
        length: usize,
    ) -> Result<&'storage [u8], DecodeError> {
        let rem = self.remaining();
        if crate::utils::is_unlikely!(length > rem) {
            return crate::error::cold_decode_error_unexpected_end(length - rem);
        }
        // SAFETY: `length <= self.remaining()` is checked above.
        unsafe {
            let read_slice = core::slice::from_raw_parts(self.cur, length);
            self.cur = self.cur.add(length);
            Ok(read_slice)
        }
    }
}

/// A reader over a pre-validated `*const u8` pointer with zero bounds checks.
#[doc(hidden)]
pub struct UncheckedSliceReader<'storage> {
    pub(crate) ptr: *const u8,
    _marker: core::marker::PhantomData<&'storage [u8]>,
}

impl UncheckedSliceReader<'_> {
    /// Constructs an unchecked slice reader from a pointer known to have enough readable bytes.
    ///
    /// # Safety
    ///
    /// The caller must ensure `ptr` is valid for reading at least as many bytes as all subsequent
    /// decode operations on this reader will consume, for the `'storage` lifetime.
    #[inline(always)]
    #[must_use]
    pub(crate) const unsafe fn new(ptr: *const u8) -> Self {
        Self {
            ptr,
            _marker: core::marker::PhantomData,
        }
    }
}

impl Reader for UncheckedSliceReader<'_> {
    #[inline(always)]
    fn read(
        &mut self,
        bytes: &mut [u8],
    ) -> Result<(), DecodeError> {
        // SAFETY: caller guaranteed enough readable bytes for all reads on this reader.
        unsafe {
            core::ptr::copy_nonoverlapping(self.ptr, bytes.as_mut_ptr(), bytes.len());
            self.ptr = self.ptr.add(bytes.len());
        }
        Ok(())
    }

    #[inline(always)]
    fn read_uninit(
        &mut self,
        destination: &mut [MaybeUninit<u8>],
    ) -> Result<(), DecodeError> {
        // SAFETY: caller guaranteed enough readable bytes for all reads on this reader.
        unsafe {
            core::ptr::copy_nonoverlapping(
                self.ptr,
                destination.as_mut_ptr().cast::<u8>(),
                destination.len(),
            );
            self.ptr = self.ptr.add(destination.len());
        }
        Ok(())
    }

    #[inline(always)]
    fn read_u8(&mut self) -> Result<u8, DecodeError> {
        // SAFETY: caller guaranteed enough readable bytes for all reads on this reader.
        unsafe {
            let val = *self.ptr;
            self.ptr = self.ptr.add(1);
            Ok(val)
        }
    }

    #[inline(always)]
    fn read_u16(&mut self) -> Result<u16, DecodeError> {
        // SAFETY: caller guaranteed enough readable bytes for all reads on this reader.
        unsafe {
            let val = core::ptr::read_unaligned(self.ptr.cast::<u16>());
            self.ptr = self.ptr.add(2);
            Ok(val)
        }
    }

    #[inline(always)]
    fn read_u32(&mut self) -> Result<u32, DecodeError> {
        // SAFETY: caller guaranteed enough readable bytes for all reads on this reader.
        unsafe {
            let val = core::ptr::read_unaligned(self.ptr.cast::<u32>());
            self.ptr = self.ptr.add(4);
            Ok(val)
        }
    }

    #[inline(always)]
    fn read_u64(&mut self) -> Result<u64, DecodeError> {
        // SAFETY: caller guaranteed enough readable bytes for all reads on this reader.
        unsafe {
            let val = core::ptr::read_unaligned(self.ptr.cast::<u64>());
            self.ptr = self.ptr.add(8);
            Ok(val)
        }
    }

    #[inline(always)]
    fn read_u128(&mut self) -> Result<u128, DecodeError> {
        // SAFETY: caller guaranteed enough readable bytes for all reads on this reader.
        unsafe {
            let val = core::ptr::read_unaligned(self.ptr.cast::<u128>());
            self.ptr = self.ptr.add(16);
            Ok(val)
        }
    }
}

impl<'storage> BorrowReader<'storage> for UncheckedSliceReader<'storage> {
    #[inline(always)]
    fn take_bytes(
        &mut self,
        length: usize,
    ) -> Result<&'storage [u8], DecodeError> {
        // SAFETY: caller guaranteed enough readable bytes for the `'storage` lifetime.
        unsafe {
            let slice = core::slice::from_raw_parts(self.ptr, length);
            self.ptr = self.ptr.add(length);
            Ok(slice)
        }
    }
}
