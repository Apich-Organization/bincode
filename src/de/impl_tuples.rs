use super::BorrowDecode;
use super::BorrowDecoder;
use super::Decode;
use super::Decoder;
use crate::error::DecodeError;

macro_rules! impl_tuple {
    () => {};
    ($first:ident $(, $extra:ident)*) => {
        impl<'de, $first $(, $extra)*, Context> BorrowDecode<'de, Context> for ($first, $($extra, )*)
        where
            $first: BorrowDecode<'de, Context>,
        $(
            $extra : BorrowDecode<'de, Context>,
        )*
         {
             const __FIXED_SIZE_BINCODE_FIXED: Option<usize> = {
                 #[allow(unused_mut)]
                 let mut sz = <$first as BorrowDecode<'de, Context>>::__FIXED_SIZE_BINCODE_FIXED;
                 $(sz = crate::utils::add_fixed_size(sz, <$extra as BorrowDecode<'de, Context>>::__FIXED_SIZE_BINCODE_FIXED);)*
                 sz
             };
             const __FIXED_SIZE_BINCODE_VARINT: Option<usize> = {
                 #[allow(unused_mut)]
                 let mut sz = <$first as BorrowDecode<'de, Context>>::__FIXED_SIZE_BINCODE_VARINT;
                 $(sz = crate::utils::add_fixed_size(sz, <$extra as BorrowDecode<'de, Context>>::__FIXED_SIZE_BINCODE_VARINT);)*
                 sz
             };

             #[inline(always)]
            fn borrow_decode<BD: BorrowDecoder<'de, Context = Context>>(decoder: &mut BD) -> Result<Self, DecodeError> {
                if Self::decode_multi_field()
                    && let Some(res) = super::try_borrow_decode_fixed(
                        decoder,
                        Self::__FIXED_SIZE_BINCODE_FIXED,
                        Self::__FIXED_SIZE_BINCODE_VARINT,
                        |decoder| {
                            Ok((
                                $first::borrow_decode(decoder)?,
                                $($extra :: borrow_decode(decoder)?, )*
                            ))
                        },
                    )
                {
                    return res;
                }
                Ok((
                    $first::borrow_decode(decoder)?,
                    $($extra :: borrow_decode(decoder)?, )*
                ))
            }
        }

        impl<Context, $first $(, $extra)*> Decode<Context> for ($first, $($extra, )*)
        where
            $first: Decode<Context>,
        $(
            $extra : Decode<Context>,
        )*
        {
            const __FIXED_SIZE_BINCODE_FIXED: Option<usize> = {
                #[allow(unused_mut)]
                let mut sz = <$first as Decode<Context>>::__FIXED_SIZE_BINCODE_FIXED;
                $(sz = crate::utils::add_fixed_size(sz, <$extra as Decode<Context>>::__FIXED_SIZE_BINCODE_FIXED);)*
                sz
            };
            const __FIXED_SIZE_BINCODE_VARINT: Option<usize> = {
                #[allow(unused_mut)]
                let mut sz = <$first as Decode<Context>>::__FIXED_SIZE_BINCODE_VARINT;
                $(sz = crate::utils::add_fixed_size(sz, <$extra as Decode<Context>>::__FIXED_SIZE_BINCODE_VARINT);)*
                sz
            };

            #[inline(always)]
            fn decode<DE: Decoder<Context = Context>>(decoder: &mut DE) -> Result<Self, DecodeError> {
                if Self::decode_multi_field()
                    && let Some(res) = super::try_decode_fixed(
                        decoder,
                        Self::__FIXED_SIZE_BINCODE_FIXED,
                        Self::__FIXED_SIZE_BINCODE_VARINT,
                        |decoder| {
                            Ok((
                                $first::decode(decoder)?,
                                $($extra :: decode(decoder)?, )*
                            ))
                        },
                    )
                {
                    return res;
                }
                Ok((
                    $first::decode(decoder)?,
                    $($extra :: decode(decoder)?, )*
                ))
            }
        }
    }
}

trait TupleDecodeArityHint {
    fn decode_multi_field() -> bool;
}

impl<A> TupleDecodeArityHint for (A,) {
    #[inline(always)]
    fn decode_multi_field() -> bool {
        false
    }
}

macro_rules! impl_tuple_decode_arity_multi {
    ($($ty:ident),+) => {
        impl<$($ty),+> TupleDecodeArityHint for ($($ty,)+) {
            #[inline(always)]
            fn decode_multi_field() -> bool {
                true
            }
        }
    };
}

impl_tuple_decode_arity_multi!(A, B);
impl_tuple_decode_arity_multi!(A, B, C);
impl_tuple_decode_arity_multi!(A, B, C, D);
impl_tuple_decode_arity_multi!(A, B, C, D, E);
impl_tuple_decode_arity_multi!(A, B, C, D, E, F);
impl_tuple_decode_arity_multi!(A, B, C, D, E, F, G);
impl_tuple_decode_arity_multi!(A, B, C, D, E, F, G, H);
impl_tuple_decode_arity_multi!(A, B, C, D, E, F, G, H, I);
impl_tuple_decode_arity_multi!(A, B, C, D, E, F, G, H, I, J);
impl_tuple_decode_arity_multi!(A, B, C, D, E, F, G, H, I, J, K);
impl_tuple_decode_arity_multi!(A, B, C, D, E, F, G, H, I, J, K, L);
impl_tuple_decode_arity_multi!(A, B, C, D, E, F, G, H, I, J, K, L, M);
impl_tuple_decode_arity_multi!(A, B, C, D, E, F, G, H, I, J, K, L, M, N);
impl_tuple_decode_arity_multi!(A, B, C, D, E, F, G, H, I, J, K, L, M, N, O);
impl_tuple_decode_arity_multi!(A, B, C, D, E, F, G, H, I, J, K, L, M, N, O, P);

impl_tuple!(A);
impl_tuple!(A, B);
impl_tuple!(A, B, C);
impl_tuple!(A, B, C, D);
impl_tuple!(A, B, C, D, E);
impl_tuple!(A, B, C, D, E, F);
impl_tuple!(A, B, C, D, E, F, G);
impl_tuple!(A, B, C, D, E, F, G, H);
impl_tuple!(A, B, C, D, E, F, G, H, I);
impl_tuple!(A, B, C, D, E, F, G, H, I, J);
impl_tuple!(A, B, C, D, E, F, G, H, I, J, K);
impl_tuple!(A, B, C, D, E, F, G, H, I, J, K, L);
impl_tuple!(A, B, C, D, E, F, G, H, I, J, K, L, M);
impl_tuple!(A, B, C, D, E, F, G, H, I, J, K, L, M, N);
impl_tuple!(A, B, C, D, E, F, G, H, I, J, K, L, M, N, O);
impl_tuple!(A, B, C, D, E, F, G, H, I, J, K, L, M, N, O, P);
