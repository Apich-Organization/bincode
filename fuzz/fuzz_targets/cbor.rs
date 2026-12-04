#![no_main]
use arbitrary::Arbitrary;
use arbitrary::Unstructured;
use bincode_next::cbor::decode_cbor_sequence;
use bincode_next::cbor::encode_cbor_sequence;
use bincode_next::cbor::CborSequenceIter;
use bincode_next::cbor::CborTag;
use bincode_next::cbor::CborValue;
use bincode_next::cbor::CoseEncrypt;
use bincode_next::cbor::CoseEncrypt0;
use bincode_next::cbor::CoseKey;
use bincode_next::cbor::CoseKeySet;
use bincode_next::cbor::CoseMac;
use bincode_next::cbor::CoseMac0;
use bincode_next::cbor::CoseMessage;
use bincode_next::cbor::CoseRecipient;
use bincode_next::cbor::CoseSign;
use bincode_next::cbor::CoseSign1;
use bincode_next::cbor::CoseSignature;
use bincode_next::cbor::EmbeddedCbor;
use bincode_next::cbor::EncStructure;
use bincode_next::cbor::HeaderLabel;
use bincode_next::cbor::HeaderMap;
use bincode_next::cbor::MacStructure;
use bincode_next::cbor::ProtectedHeader;
use bincode_next::cbor::SelfDescribedCbor;
use bincode_next::cbor::SigStructure;
use bincode_next::config::standard;
use libfuzzer_sys::fuzz_target;
use std::collections::BTreeMap;
use std::collections::BTreeSet;

#[derive(bincode_next::Decode, bincode_next::Encode, PartialEq, Debug, Arbitrary)]
struct Doc {
    a: u64,
    b: i64,
    c: String,
    d: Vec<u8>,
    e: Option<f64>,
    f: BTreeMap<String, Vec<i32>>,
    u128_v: u128,
    i128_v: i128,
    f32_v: f32,
    flag: bool,
    set: BTreeSet<String>,
    tag: CborTag<u64>,
    sd: SelfDescribedCbor<String>,
    emb: EmbeddedCbor,
}

fn same_f64(
    x: f64,
    y: f64,
) -> bool {
    (x.is_nan() && y.is_nan()) || x.to_bits() == y.to_bits()
}

fn same_f32(
    x: f32,
    y: f32,
) -> bool {
    (x.is_nan() && y.is_nan()) || x.to_bits() == y.to_bits()
}

fn same(
    x: &Doc,
    y: &Doc,
) -> bool {
    let e_ok = match (x.e, y.e) {
        | (Some(p), Some(q)) => same_f64(p, q),
        | (None, None) => true,
        | _ => false,
    };
    e_ok && same_f32(x.f32_v, y.f32_v)
        && x.a == y.a
        && x.b == y.b
        && x.c == y.c
        && x.d == y.d
        && x.f == y.f
        && x.u128_v == y.u128_v
        && x.i128_v == y.i128_v
        && x.flag == y.flag
        && x.set == y.set
        && x.tag == y.tag
        && x.sd == y.sd
        && x.emb == y.emb
}

fn arbitrary_cbor_value(
    u: &mut Unstructured<'_>,
    depth: usize,
) -> arbitrary::Result<CborValue> {
    let max_choice = if depth >= 3 { 8 } else { 11 };
    match u.int_in_range(0..=max_choice)? {
        | 0 => Ok(CborValue::Unsigned(u64::arbitrary(u)?)),
        | 1 => Ok(CborValue::Negative(u64::arbitrary(u)?)),
        | 2 => Ok(CborValue::Bytes(Vec::<u8>::arbitrary(u)?)),
        | 3 => Ok(CborValue::Text(String::arbitrary(u)?)),
        | 4 => Ok(CborValue::Bool(bool::arbitrary(u)?)),
        | 5 => Ok(CborValue::Null),
        | 6 => Ok(CborValue::Undefined),
        | 7 => {
            let s = u8::arbitrary(u)?;
            let valid = if !(20..32).contains(&s) {
                s
            } else {
                0
            };
            Ok(CborValue::Simple(valid))
        },
        | 8 => {
            let f = f64::arbitrary(u)?;
            // Avoid -0.0 when testing canonical equality on NaN/0
            Ok(CborValue::Float(if f.is_nan() { f64::NAN } else { f }))
        },
        | 9 => {
            let len = u.int_in_range(0..=4)?;
            let mut arr = Vec::with_capacity(len);
            for _ in 0..len {
                arr.push(arbitrary_cbor_value(u, depth + 1)?);
            }
            Ok(CborValue::Array(arr))
        },
        | 10 => {
            let len = u.int_in_range(0..=4)?;
            let mut map = Vec::with_capacity(len);
            for _ in 0..len {
                let k = arbitrary_cbor_value(u, depth + 1)?;
                let v = arbitrary_cbor_value(u, depth + 1)?;
                map.push((k, v));
            }
            Ok(CborValue::Map(map))
        },
        | _ => {
            Ok(CborValue::Tag(
                u64::arbitrary(u)?,
                Box::new(arbitrary_cbor_value(u, depth + 1)?),
            ))
        },
    }
}

fn arbitrary_header_map(u: &mut Unstructured<'_>) -> arbitrary::Result<HeaderMap> {
    let len = u.int_in_range(0..=4)?;
    let mut map = HeaderMap::new();
    for _ in 0..len {
        let label = if bool::arbitrary(u)? {
            HeaderLabel::Int(i64::arbitrary(u)?)
        } else {
            HeaderLabel::Text(String::arbitrary(u)?)
        };
        let val = arbitrary_cbor_value(u, 2)?;
        map.insert(label, val);
    }
    Ok(map)
}

fn fuzz_cose(u: &mut Unstructured<'_>) -> arbitrary::Result<()> {
    let prot_map = arbitrary_header_map(u)?;
    let protected = ProtectedHeader::from_map(&prot_map).expect("protected header");
    let _ = protected.to_map().expect("protected header decode");
    let unprotected = arbitrary_header_map(u)?;
    let payload = Option::<Vec<u8>>::arbitrary(u)?;
    let sig = Vec::<u8>::arbitrary(u)?;

    let sign1 = CoseSign1 {
        protected: protected.clone(),
        unprotected: unprotected.clone(),
        payload: payload.clone(),
        signature: sig.clone(),
    };
    let s1_bytes = sign1.to_tagged_bytes().expect("sign1 encode");
    let s1_back = CoseSign1::from_tagged_bytes(&s1_bytes).unwrap();
    assert_eq!(s1_back.to_tagged_bytes().unwrap(), s1_bytes);
    let msg: CoseMessage =
        bincode_next::decode_from_slice(&s1_bytes, standard().with_cbor_format())
            .unwrap()
            .0;
    assert_eq!(
        bincode_next::encode_to_vec(&msg, standard().with_cbor_format()).unwrap(),
        s1_bytes
    );

    let sign = CoseSign {
        protected: protected.clone(),
        unprotected: unprotected.clone(),
        payload: payload.clone(),
        signatures: vec![CoseSignature {
            protected: protected.clone(),
            unprotected: unprotected.clone(),
            signature: sig.clone(),
        }],
    };
    let sign_bytes = sign.to_tagged_bytes().unwrap();
    let sign_back = CoseSign::from_tagged_bytes(&sign_bytes).unwrap();
    assert_eq!(sign_back.to_tagged_bytes().unwrap(), sign_bytes);

    let enc0 = CoseEncrypt0 {
        protected: protected.clone(),
        unprotected: unprotected.clone(),
        ciphertext: payload.clone(),
    };
    let enc0_bytes = enc0.to_tagged_bytes().unwrap();
    let enc0_back = CoseEncrypt0::from_tagged_bytes(&enc0_bytes).unwrap();
    assert_eq!(enc0_back.to_tagged_bytes().unwrap(), enc0_bytes);

    let enc = CoseEncrypt {
        protected: protected.clone(),
        unprotected: unprotected.clone(),
        ciphertext: payload.clone(),
        recipients: vec![CoseRecipient {
            protected: ProtectedHeader::empty(),
            unprotected: unprotected.clone(),
            ciphertext: None,
            recipients: Vec::new(),
        }],
    };
    let enc_bytes = enc.to_tagged_bytes().unwrap();
    let enc_back = CoseEncrypt::from_tagged_bytes(&enc_bytes).unwrap();
    assert_eq!(enc_back.to_tagged_bytes().unwrap(), enc_bytes);

    let mac0 = CoseMac0 {
        protected: protected.clone(),
        unprotected: unprotected.clone(),
        payload: payload.clone(),
        tag: sig.clone(),
    };
    let mac0_bytes = mac0.to_tagged_bytes().unwrap();
    let mac0_back = CoseMac0::from_tagged_bytes(&mac0_bytes).unwrap();
    assert_eq!(mac0_back.to_tagged_bytes().unwrap(), mac0_bytes);

    let mac = CoseMac {
        protected: protected.clone(),
        unprotected,
        payload,
        tag: sig,
        recipients: Vec::new(),
    };
    let mac_bytes = mac.to_tagged_bytes().unwrap();
    let mac_back = CoseMac::from_tagged_bytes(&mac_bytes).unwrap();
    assert_eq!(mac_back.to_tagged_bytes().unwrap(), mac_bytes);

    let key = CoseKey { params: prot_map };
    let ks = CoseKeySet(vec![key]);
    let ks_bytes = bincode_next::encode_to_vec(&ks, standard().with_cbor_format()).unwrap();
    let (ks_back, n): (CoseKeySet, _) =
        bincode_next::decode_from_slice(&ks_bytes, standard().with_cbor_format()).unwrap();
    assert_eq!(n, ks_bytes.len());
    assert_eq!(
        bincode_next::encode_to_vec(&ks_back, standard().with_cbor_format()).unwrap(),
        ks_bytes
    );

    let _ = SigStructure {
        context: "Signature1",
        body_protected: &protected.raw,
        sign_protected: None,
        external_aad: b"",
        payload: b"aad",
    }
    .to_bytes()
    .unwrap();
    let _ = EncStructure {
        context: "Encrypt0",
        protected: &protected.raw,
        external_aad: b"",
    }
    .to_bytes()
    .unwrap();
    let _ = MacStructure {
        context: "MAC0",
        protected: &protected.raw,
        external_aad: b"",
        payload: b"aad",
    }
    .to_bytes()
    .unwrap();

    Ok(())
}

#[macro_use]
#[path = "../common/mod.rs"]
mod common;

fuzz_target!(|data: &[u8]| {
    // Option matrix: limit monotonicity, fixed-point re-encoding and self-delimiting decode.
    {
        check_types!(data, standard().with_cbor_format(), true, [Doc]);
        check_types!(data, standard().with_deterministic_cbor(), true, [Doc]);
        check_types!(
            data,
            standard().with_cbor_options::<0, true, true, true, true, false>(),
            true,
            [Doc]
        );
        check_types!(
            data,
            standard().with_cbor_options::<2, true, true, true, false, true>(),
            true,
            [Doc]
        );
    }

    // Deterministic CBOR must not depend on map insertion order.
    {
        let mut u = Unstructured::new(data);
        if let Ok(entries) = u.arbitrary::<Vec<(String, u32)>>() {
            let fwd: std::collections::HashMap<String, u32> = entries.iter().cloned().collect();
            let rev: std::collections::HashMap<String, u32> =
                entries.iter().rev().cloned().collect();
            if fwd == rev {
                let det = standard().with_deterministic_cbor();
                assert_eq!(
                    bincode_next::encode_to_vec(&fwd, det).unwrap(),
                    bincode_next::encode_to_vec(&rev, det).unwrap()
                );
            }
        }
    }

    let cbor = standard().with_cbor_format().with_limit::<8192>();
    let det = standard().with_deterministic_cbor().with_limit::<8192>();

    // 1. Arbitrary bytes must never panic; whatever decodes must round-trip.
    macro_rules! decode_roundtrip {
        ($cfg:expr) => {
            if let Ok((v, _)) = bincode_next::decode_from_slice::<Doc, _>(data, $cfg) {
                let enc = bincode_next::encode_to_vec(&v, $cfg).expect("re-encode");
                let (v2, n): (Doc, _) =
                    bincode_next::decode_from_slice(&enc, $cfg).expect("re-decode");
                assert!(same(&v, &v2));
                assert_eq!(n, enc.len());
            }
        };
    }
    decode_roundtrip!(cbor);
    decode_roundtrip!(det);

    // 2. Structured Doc round-trip and deterministic stability.
    let mut u = Unstructured::new(data);
    if let Ok(doc) = u.arbitrary::<Doc>() {
        let enc = bincode_next::encode_to_vec(&doc, det).unwrap();
        let (back, n): (Doc, _) = bincode_next::decode_from_slice(&enc, det).unwrap();
        assert!(same(&doc, &back));
        assert_eq!(n, enc.len());
        assert_eq!(enc, bincode_next::encode_to_vec(&back, det).unwrap());
    }

    // 3. CborValue, CBOR Sequences (RFC 8742), and COSE (RFC 9052).
    let mut u2 = Unstructured::new(data);
    if let Ok(val) = arbitrary_cbor_value(&mut u2, 0) {
        let enc = bincode_next::encode_to_vec(&val, cbor).unwrap();
        let (back, n): (CborValue, _) = bincode_next::decode_from_slice(&enc, cbor).unwrap();
        assert_eq!(n, enc.len());
        let enc2 = bincode_next::encode_to_vec(&back, cbor).unwrap();
        assert_eq!(enc, enc2);

        let seq = [val.clone(), CborValue::Unsigned(7), CborValue::Null];
        let seq_bytes = encode_cbor_sequence(&seq, cbor).unwrap();
        let dec_seq: Vec<CborValue> = decode_cbor_sequence(&seq_bytes, cbor).unwrap();
        assert_eq!(dec_seq.len(), 3);
        let streamed: Result<Vec<CborValue>, _> = CborSequenceIter::new(&seq_bytes, cbor).collect();
        assert_eq!(streamed.unwrap().len(), 3);
    }

    let mut u3 = Unstructured::new(data);
    let _ = fuzz_cose(&mut u3);
});
