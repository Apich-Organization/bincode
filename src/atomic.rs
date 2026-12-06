use crate::de::Decode;
use crate::enc::Encode;
use crate::impl_borrow_decode;
use core::sync::atomic::Ordering;

#[cfg(target_has_atomic = "ptr")]
use core::sync::atomic::AtomicIsize;
#[cfg(target_has_atomic = "ptr")]
use core::sync::atomic::AtomicUsize;

#[cfg(target_has_atomic = "8")]
use core::sync::atomic::AtomicBool;
#[cfg(target_has_atomic = "8")]
use core::sync::atomic::AtomicI8;
#[cfg(target_has_atomic = "8")]
use core::sync::atomic::AtomicU8;

#[cfg(target_has_atomic = "16")]
use core::sync::atomic::AtomicI16;
#[cfg(target_has_atomic = "16")]
use core::sync::atomic::AtomicU16;

#[cfg(target_has_atomic = "32")]
use core::sync::atomic::AtomicI32;
#[cfg(target_has_atomic = "32")]
use core::sync::atomic::AtomicU32;

#[cfg(target_has_atomic = "64")]
use core::sync::atomic::AtomicI64;
#[cfg(target_has_atomic = "64")]
use core::sync::atomic::AtomicU64;

#[cfg(target_has_atomic = "8")]
impl Encode for AtomicBool {
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> =
        <bool as crate::enc::Encode>::__FIXED_SIZE_BINCODE_FIXED;
    const __FIXED_SIZE_BINCODE_VARINT: Option<usize> =
        <bool as crate::enc::Encode>::__FIXED_SIZE_BINCODE_VARINT;
    const __VARINT_MAX_SIZE: Option<usize> = <bool as crate::enc::Encode>::__VARINT_MAX_SIZE;

    #[inline(always)]
    fn encode<E: crate::enc::Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), crate::error::EncodeError> {
        self.load(Ordering::SeqCst).encode(encoder)
    }
}

#[cfg(target_has_atomic = "8")]
impl<Context> Decode<Context> for AtomicBool {
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> =
        <bool as Decode<Context>>::__FIXED_SIZE_BINCODE_FIXED;
    const __FIXED_SIZE_BINCODE_VARINT: Option<usize> =
        <bool as Decode<Context>>::__FIXED_SIZE_BINCODE_VARINT;

    #[inline(always)]
    fn decode<D: crate::de::Decoder>(decoder: &mut D) -> Result<Self, crate::error::DecodeError> {
        Ok(Self::new(Decode::decode(decoder)?))
    }
}
#[cfg(target_has_atomic = "8")]
impl_borrow_decode!(AtomicBool);

#[cfg(target_has_atomic = "8")]
impl Encode for AtomicU8 {
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> =
        <u8 as crate::enc::Encode>::__FIXED_SIZE_BINCODE_FIXED;
    const __FIXED_SIZE_BINCODE_VARINT: Option<usize> =
        <u8 as crate::enc::Encode>::__FIXED_SIZE_BINCODE_VARINT;
    const __VARINT_MAX_SIZE: Option<usize> = <u8 as crate::enc::Encode>::__VARINT_MAX_SIZE;

    #[inline(always)]
    fn encode<E: crate::enc::Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), crate::error::EncodeError> {
        self.load(Ordering::SeqCst).encode(encoder)
    }
}

#[cfg(target_has_atomic = "8")]
impl<Context> Decode<Context> for AtomicU8 {
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> =
        <u8 as Decode<Context>>::__FIXED_SIZE_BINCODE_FIXED;
    const __FIXED_SIZE_BINCODE_VARINT: Option<usize> =
        <u8 as Decode<Context>>::__FIXED_SIZE_BINCODE_VARINT;

    #[inline(always)]
    fn decode<D: crate::de::Decoder>(decoder: &mut D) -> Result<Self, crate::error::DecodeError> {
        Ok(Self::new(Decode::decode(decoder)?))
    }
}
#[cfg(target_has_atomic = "8")]
impl_borrow_decode!(AtomicU8);

#[cfg(target_has_atomic = "16")]
impl Encode for AtomicU16 {
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> =
        <u16 as crate::enc::Encode>::__FIXED_SIZE_BINCODE_FIXED;
    const __VARINT_MAX_SIZE: Option<usize> = <u16 as crate::enc::Encode>::__VARINT_MAX_SIZE;

    #[inline(always)]
    fn encode<E: crate::enc::Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), crate::error::EncodeError> {
        self.load(Ordering::SeqCst).encode(encoder)
    }
}

#[cfg(target_has_atomic = "16")]
impl<Context> Decode<Context> for AtomicU16 {
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> =
        <u16 as Decode<Context>>::__FIXED_SIZE_BINCODE_FIXED;

    #[inline(always)]
    fn decode<D: crate::de::Decoder>(decoder: &mut D) -> Result<Self, crate::error::DecodeError> {
        Ok(Self::new(Decode::decode(decoder)?))
    }
}
#[cfg(target_has_atomic = "16")]
impl_borrow_decode!(AtomicU16);

#[cfg(target_has_atomic = "32")]
impl Encode for AtomicU32 {
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> =
        <u32 as crate::enc::Encode>::__FIXED_SIZE_BINCODE_FIXED;
    const __VARINT_MAX_SIZE: Option<usize> = <u32 as crate::enc::Encode>::__VARINT_MAX_SIZE;

    #[inline(always)]
    fn encode<E: crate::enc::Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), crate::error::EncodeError> {
        self.load(Ordering::SeqCst).encode(encoder)
    }
}

#[cfg(target_has_atomic = "32")]
impl<Context> Decode<Context> for AtomicU32 {
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> =
        <u32 as Decode<Context>>::__FIXED_SIZE_BINCODE_FIXED;

    #[inline(always)]
    fn decode<D: crate::de::Decoder>(decoder: &mut D) -> Result<Self, crate::error::DecodeError> {
        Ok(Self::new(Decode::decode(decoder)?))
    }
}
#[cfg(target_has_atomic = "32")]
impl_borrow_decode!(AtomicU32);

#[cfg(target_has_atomic = "64")]
impl Encode for AtomicU64 {
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> =
        <u64 as crate::enc::Encode>::__FIXED_SIZE_BINCODE_FIXED;
    const __VARINT_MAX_SIZE: Option<usize> = <u64 as crate::enc::Encode>::__VARINT_MAX_SIZE;

    #[inline(always)]
    fn encode<E: crate::enc::Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), crate::error::EncodeError> {
        self.load(Ordering::SeqCst).encode(encoder)
    }
}

#[cfg(target_has_atomic = "64")]
impl<Context> Decode<Context> for AtomicU64 {
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> =
        <u64 as Decode<Context>>::__FIXED_SIZE_BINCODE_FIXED;

    #[inline(always)]
    fn decode<D: crate::de::Decoder>(decoder: &mut D) -> Result<Self, crate::error::DecodeError> {
        Ok(Self::new(Decode::decode(decoder)?))
    }
}
#[cfg(target_has_atomic = "64")]
impl_borrow_decode!(AtomicU64);

#[cfg(target_has_atomic = "ptr")]
impl Encode for AtomicUsize {
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> =
        <usize as crate::enc::Encode>::__FIXED_SIZE_BINCODE_FIXED;
    const __VARINT_MAX_SIZE: Option<usize> = <usize as crate::enc::Encode>::__VARINT_MAX_SIZE;

    #[inline(always)]
    fn encode<E: crate::enc::Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), crate::error::EncodeError> {
        self.load(Ordering::SeqCst).encode(encoder)
    }
}

#[cfg(target_has_atomic = "ptr")]
impl<Context> Decode<Context> for AtomicUsize {
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> =
        <usize as Decode<Context>>::__FIXED_SIZE_BINCODE_FIXED;

    #[inline(always)]
    fn decode<D: crate::de::Decoder>(decoder: &mut D) -> Result<Self, crate::error::DecodeError> {
        Ok(Self::new(Decode::decode(decoder)?))
    }
}
#[cfg(target_has_atomic = "ptr")]
impl_borrow_decode!(AtomicUsize);

#[cfg(target_has_atomic = "8")]
impl Encode for AtomicI8 {
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> =
        <i8 as crate::enc::Encode>::__FIXED_SIZE_BINCODE_FIXED;
    const __FIXED_SIZE_BINCODE_VARINT: Option<usize> =
        <i8 as crate::enc::Encode>::__FIXED_SIZE_BINCODE_VARINT;
    const __VARINT_MAX_SIZE: Option<usize> = <i8 as crate::enc::Encode>::__VARINT_MAX_SIZE;

    #[inline(always)]
    fn encode<E: crate::enc::Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), crate::error::EncodeError> {
        self.load(Ordering::SeqCst).encode(encoder)
    }
}

#[cfg(target_has_atomic = "8")]
impl<Context> Decode<Context> for AtomicI8 {
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> =
        <i8 as Decode<Context>>::__FIXED_SIZE_BINCODE_FIXED;
    const __FIXED_SIZE_BINCODE_VARINT: Option<usize> =
        <i8 as Decode<Context>>::__FIXED_SIZE_BINCODE_VARINT;

    #[inline(always)]
    fn decode<D: crate::de::Decoder>(decoder: &mut D) -> Result<Self, crate::error::DecodeError> {
        Ok(Self::new(Decode::decode(decoder)?))
    }
}
#[cfg(target_has_atomic = "8")]
impl_borrow_decode!(AtomicI8);

#[cfg(target_has_atomic = "16")]
impl Encode for AtomicI16 {
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> =
        <i16 as crate::enc::Encode>::__FIXED_SIZE_BINCODE_FIXED;
    const __VARINT_MAX_SIZE: Option<usize> = <i16 as crate::enc::Encode>::__VARINT_MAX_SIZE;

    #[inline(always)]
    fn encode<E: crate::enc::Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), crate::error::EncodeError> {
        self.load(Ordering::SeqCst).encode(encoder)
    }
}

#[cfg(target_has_atomic = "16")]
impl<Context> Decode<Context> for AtomicI16 {
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> =
        <i16 as Decode<Context>>::__FIXED_SIZE_BINCODE_FIXED;

    #[inline(always)]
    fn decode<D: crate::de::Decoder>(decoder: &mut D) -> Result<Self, crate::error::DecodeError> {
        Ok(Self::new(Decode::decode(decoder)?))
    }
}
#[cfg(target_has_atomic = "16")]
impl_borrow_decode!(AtomicI16);

#[cfg(target_has_atomic = "32")]
impl Encode for AtomicI32 {
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> =
        <i32 as crate::enc::Encode>::__FIXED_SIZE_BINCODE_FIXED;
    const __VARINT_MAX_SIZE: Option<usize> = <i32 as crate::enc::Encode>::__VARINT_MAX_SIZE;

    #[inline(always)]
    fn encode<E: crate::enc::Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), crate::error::EncodeError> {
        self.load(Ordering::SeqCst).encode(encoder)
    }
}

#[cfg(target_has_atomic = "32")]
impl<Context> Decode<Context> for AtomicI32 {
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> =
        <i32 as Decode<Context>>::__FIXED_SIZE_BINCODE_FIXED;

    #[inline(always)]
    fn decode<D: crate::de::Decoder>(decoder: &mut D) -> Result<Self, crate::error::DecodeError> {
        Ok(Self::new(Decode::decode(decoder)?))
    }
}
#[cfg(target_has_atomic = "32")]
impl_borrow_decode!(AtomicI32);

#[cfg(target_has_atomic = "64")]
impl Encode for AtomicI64 {
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> =
        <i64 as crate::enc::Encode>::__FIXED_SIZE_BINCODE_FIXED;
    const __VARINT_MAX_SIZE: Option<usize> = <i64 as crate::enc::Encode>::__VARINT_MAX_SIZE;

    #[inline(always)]
    fn encode<E: crate::enc::Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), crate::error::EncodeError> {
        self.load(Ordering::SeqCst).encode(encoder)
    }
}

#[cfg(target_has_atomic = "64")]
impl<Context> Decode<Context> for AtomicI64 {
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> =
        <i64 as Decode<Context>>::__FIXED_SIZE_BINCODE_FIXED;

    #[inline(always)]
    fn decode<D: crate::de::Decoder>(decoder: &mut D) -> Result<Self, crate::error::DecodeError> {
        Ok(Self::new(Decode::decode(decoder)?))
    }
}
#[cfg(target_has_atomic = "64")]
impl_borrow_decode!(AtomicI64);

#[cfg(target_has_atomic = "ptr")]
impl Encode for AtomicIsize {
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> =
        <isize as crate::enc::Encode>::__FIXED_SIZE_BINCODE_FIXED;
    const __VARINT_MAX_SIZE: Option<usize> = <isize as crate::enc::Encode>::__VARINT_MAX_SIZE;

    #[inline(always)]
    fn encode<E: crate::enc::Encoder>(
        &self,
        encoder: &mut E,
    ) -> Result<(), crate::error::EncodeError> {
        self.load(Ordering::SeqCst).encode(encoder)
    }
}

#[cfg(target_has_atomic = "ptr")]
impl<Context> Decode<Context> for AtomicIsize {
    const __FIXED_SIZE_BINCODE_FIXED: Option<usize> =
        <isize as Decode<Context>>::__FIXED_SIZE_BINCODE_FIXED;

    #[inline(always)]
    fn decode<D: crate::de::Decoder>(decoder: &mut D) -> Result<Self, crate::error::DecodeError> {
        Ok(Self::new(Decode::decode(decoder)?))
    }
}
#[cfg(target_has_atomic = "ptr")]
impl_borrow_decode!(AtomicIsize);
