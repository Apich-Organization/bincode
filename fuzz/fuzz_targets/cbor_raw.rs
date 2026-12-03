//! Raw-bytes decoding for the CBOR, CBOR Sequence, and COSE format families.
//!
//! Complements `cbor` (structured documents) with raw-bytes fuzzing of every
//! primitive, container, dynamic `CborValue`, CBOR tags, CBOR sequences, and
//! COSE message/key types under every CBOR option combination.
#![no_main]
use bincode_next::cbor::decode_cbor_sequence;
use bincode_next::cbor::CborTag;
use bincode_next::cbor::CborValue;
use bincode_next::cbor::CoseEncrypt;
use bincode_next::cbor::CoseEncrypt0;
use bincode_next::cbor::CoseKey;
use bincode_next::cbor::CoseKeySet;
use bincode_next::cbor::CoseMac;
use bincode_next::cbor::CoseMac0;
use bincode_next::cbor::CoseMessage;
use bincode_next::cbor::CoseSign;
use bincode_next::cbor::CoseSign1;
use bincode_next::cbor::EmbeddedCbor;
use bincode_next::cbor::SelfDescribedCbor;
use libfuzzer_sys::fuzz_target;
use std::collections::BTreeMap;
use std::collections::BTreeSet;

#[macro_use]
#[path = "../common/mod.rs"]
mod common;
use common::Kind;
use common::Msg;

macro_rules! run {
    ($rest:expr, $base:expr) => {{
        check_types!(
            $rest,
            $base,
            true,
            [
                Vec<u8>,
                Vec<u32>,
                Vec<i64>,
                Vec<u128>,
                Vec<f64>,
                Vec<Vec<u8>>,
                Vec<String>,
                BTreeMap<String, Vec<i32>>,
                BTreeSet<Vec<u8>>,
                Option<Vec<i64>>,
                Result<Vec<u16>, String>,
                String,
                Kind,
                Msg,
                CborValue,
                CborTag<CborValue>,
                SelfDescribedCbor<CborValue>,
                EmbeddedCbor,
                CoseMessage,
                CoseSign1,
                CoseSign,
                CoseEncrypt0,
                CoseEncrypt,
                CoseMac0,
                CoseMac,
                CoseKey,
                CoseKeySet,
            ]
        );
        let _ = decode_cbor_sequence::<CborValue, _>($rest, $base.with_limit::<65536>());
    }};
}

fuzz_target!(|data: &[u8]| {
    let Some((&sel, rest)) = data.split_first() else {
        return;
    };
    use bincode_next::config::standard;
    match sel % 4 {
        | 0 => run!(rest, standard().with_cbor_format()),
        | 1 => run!(rest, standard().with_deterministic_cbor()),
        // (det, preferred-serialization, canonical NaN, normalise -0, allow indefinite, strict tags)
        | 2 => {
            run!(
                rest,
                standard().with_cbor_options::<0, true, true, true, true, false>()
            )
        },
        | _ => {
            run!(
                rest,
                standard().with_cbor_options::<2, true, true, true, false, true>()
            )
        },
    }
});
