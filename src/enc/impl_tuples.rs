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
                if Self::encode_multi_field() {
                    if let Some(res) = super::try_encode_fixed(
                        encoder,
                        Self::__FIXED_SIZE_BINCODE_FIXED,
                        Self::__FIXED_SIZE_BINCODE_VARINT,
                        |encoder| {
                            $(self.$idx.encode(encoder)?;)+
                            Ok(())
                        },
                    ) {
                        return res;
                    }
                    if let Some(res) = super::try_encode_varint_bounded(
                        encoder,
                        Self::__VARINT_MAX_SIZE,
                        |encoder| {
                            $(self.$idx.encode(encoder)?;)+
                            Ok(())
                        },
                    ) {
                        return res;
                    }
                }
                $(self.$idx.encode(encoder)?;)+
                Ok(())
            }
        }
    };
}

trait TupleArityHint {
    fn encode_multi_field() -> bool;
}

impl<A> TupleArityHint for (A,) {
    #[inline(always)]
    fn encode_multi_field() -> bool {
        false
    }
}

macro_rules! impl_tuple_arity_multi {
    ($($ty:ident),+) => {
        impl<$($ty),+> TupleArityHint for ($($ty,)+) {
            #[inline(always)]
            fn encode_multi_field() -> bool {
                true
            }
        }
    };
}

impl_tuple_arity_multi!(A, B);
impl_tuple_arity_multi!(A, B, C);
impl_tuple_arity_multi!(A, B, C, D);
impl_tuple_arity_multi!(A, B, C, D, E);
impl_tuple_arity_multi!(A, B, C, D, E, F);
impl_tuple_arity_multi!(A, B, C, D, E, F, G);
impl_tuple_arity_multi!(A, B, C, D, E, F, G, H);
impl_tuple_arity_multi!(A, B, C, D, E, F, G, H, I);
impl_tuple_arity_multi!(A, B, C, D, E, F, G, H, I, J);
impl_tuple_arity_multi!(A, B, C, D, E, F, G, H, I, J, K);
impl_tuple_arity_multi!(A, B, C, D, E, F, G, H, I, J, K, L);
impl_tuple_arity_multi!(A, B, C, D, E, F, G, H, I, J, K, L, M);
impl_tuple_arity_multi!(A, B, C, D, E, F, G, H, I, J, K, L, M, N);
impl_tuple_arity_multi!(A, B, C, D, E, F, G, H, I, J, K, L, M, N, O);
impl_tuple_arity_multi!(A, B, C, D, E, F, G, H, I, J, K, L, M, N, O, P);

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
