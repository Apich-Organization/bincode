use super::Encode;
use super::Encoder;
use crate::error::EncodeError;

macro_rules! impl_tuple_encode {
    ($($idx:tt $ty:ident),+ $(,)?) => {
        impl<$($ty),+> Encode for ($($ty,)+)
        where
            $($ty: Encode,)+
        {
            const __FIXED_SIZE_BINCODE_FIXED: Option<usize> = {
                let mut sz: Option<usize> = Some(0);
                $(sz = crate::utils::add_fixed_size(sz, <$ty as Encode>::__FIXED_SIZE_BINCODE_FIXED);)+
                sz
            };
            const __FIXED_SIZE_BINCODE_VARINT: Option<usize> = {
                let mut sz: Option<usize> = Some(0);
                $(sz = crate::utils::add_fixed_size(sz, <$ty as Encode>::__FIXED_SIZE_BINCODE_VARINT);)+
                sz
            };
            const __VARINT_MAX_SIZE: Option<usize> = {
                let mut sz: Option<usize> = Some(0);
                $(sz = crate::utils::add_fixed_size(sz, <$ty as Encode>::__VARINT_MAX_SIZE);)+
                sz
            };

            #[inline(always)]
            fn encode<_E: Encoder>(
                &self,
                encoder: &mut _E,
            ) -> Result<(), EncodeError> {
                $(self.$idx.encode(encoder)?;)+
                Ok(())
            }
        }
    };
}

impl_tuple_encode!(0 A);
impl_tuple_encode!(0 A, 1 B);
impl_tuple_encode!(0 A, 1 B, 2 C);
impl_tuple_encode!(0 A, 1 B, 2 C, 3 D);
impl_tuple_encode!(0 A, 1 B, 2 C, 3 D, 4 E);
impl_tuple_encode!(0 A, 1 B, 2 C, 3 D, 4 E, 5 F);
impl_tuple_encode!(0 A, 1 B, 2 C, 3 D, 4 E, 5 F, 6 G);
impl_tuple_encode!(0 A, 1 B, 2 C, 3 D, 4 E, 5 F, 6 G, 7 H);
impl_tuple_encode!(0 A, 1 B, 2 C, 3 D, 4 E, 5 F, 6 G, 7 H, 8 I);
impl_tuple_encode!(0 A, 1 B, 2 C, 3 D, 4 E, 5 F, 6 G, 7 H, 8 I, 9 J);
impl_tuple_encode!(0 A, 1 B, 2 C, 3 D, 4 E, 5 F, 6 G, 7 H, 8 I, 9 J, 10 K);
impl_tuple_encode!(0 A, 1 B, 2 C, 3 D, 4 E, 5 F, 6 G, 7 H, 8 I, 9 J, 10 K, 11 L);
impl_tuple_encode!(0 A, 1 B, 2 C, 3 D, 4 E, 5 F, 6 G, 7 H, 8 I, 9 J, 10 K, 11 L, 12 M);
impl_tuple_encode!(0 A, 1 B, 2 C, 3 D, 4 E, 5 F, 6 G, 7 H, 8 I, 9 J, 10 K, 11 L, 12 M, 13 N);
impl_tuple_encode!(0 A, 1 B, 2 C, 3 D, 4 E, 5 F, 6 G, 7 H, 8 I, 9 J, 10 K, 11 L, 12 M, 13 N, 14 O);
impl_tuple_encode!(0 A, 1 B, 2 C, 3 D, 4 E, 5 F, 6 G, 7 H, 8 I, 9 J, 10 K, 11 L, 12 M, 13 N, 14 O, 15 P);
