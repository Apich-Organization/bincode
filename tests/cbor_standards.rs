#![cfg(all(feature = "std", feature = "derive"))]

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
use bincode_next::cbor::HeaderMap;
use bincode_next::cbor::KEY_ALG;
use bincode_next::cbor::KEY_KTY;
use bincode_next::cbor::MacStructure;
use bincode_next::cbor::ProtectedHeader;
use bincode_next::cbor::SelfDescribedCbor;
use bincode_next::cbor::SigStructure;
use bincode_next::cbor::TAG_COSE_SIGN1;
use bincode_next::cbor::TAG_SELF_DESCRIBED_CBOR;
use bincode_next::cbor::decode_cbor_sequence;
use bincode_next::cbor::encode_cbor_sequence;
use bincode_next::config;
use bincode_next::decode_from_slice;
use bincode_next::encode_to_vec;
use bincode_next::error::DecodeError;
use std::collections::BTreeMap;
use std::collections::HashMap;

#[test]
fn rfc8949_bignum_bounds_and_min_max() {
    let cfg = config::standard().with_cbor_format();

    let max_bytes = encode_to_vec(i128::MAX, cfg).unwrap();
    let (dec_max, _): (i128, _) = decode_from_slice(&max_bytes, cfg).unwrap();
    assert_eq!(dec_max, i128::MAX);

    let min_bytes = encode_to_vec(i128::MIN, cfg).unwrap();
    let (dec_min, _): (i128, _) = decode_from_slice(&min_bytes, cfg).unwrap();
    assert_eq!(dec_min, i128::MIN);

    // Tag 2 with 2^127 (0x80 followed by 15 zero bytes) overflows i128::MAX
    let mut overflow_pos = vec![0xC2, 0x50, 0x80];
    overflow_pos.extend_from_slice(&[0u8; 15]);
    assert!(decode_from_slice::<i128, _>(&overflow_pos, cfg).is_err());

    // Tag 3 with 2^127 (-1 - 2^127 < i128::MIN) overflows i128::MIN
    let mut overflow_neg = vec![0xC3, 0x50, 0x80];
    overflow_neg.extend_from_slice(&[0u8; 15]);
    assert!(decode_from_slice::<i128, _>(&overflow_neg, cfg).is_err());
}

#[test]
fn rfc8949_indefinite_strings_and_nested_rejection() {
    let cfg = config::standard().with_cbor_format();

    // RFC 8949 §3.2.3: (_ "strea", "ming") -> 0x7f 0x65 "strea" 0x64 "ming" 0xff
    let mut indef_str = vec![0x7F, 0x65];
    indef_str.extend_from_slice(b"strea");
    indef_str.push(0x64);
    indef_str.extend_from_slice(b"ming");
    indef_str.push(0xFF);
    let (s, n): (String, usize) = decode_from_slice(&indef_str, cfg).unwrap();
    assert_eq!(s, "streaming");
    assert_eq!(n, indef_str.len());

    // Nested indefinite text string chunk MUST be rejected: 0x7f 0x7f ...
    let nested_str = [0x7F, 0x7F, 0x61, b'a', 0xFF, 0xFF];
    assert!(decode_from_slice::<String, _>(&nested_str, cfg).is_err());

    // Nested indefinite byte string chunk MUST be rejected: 0x5f 0x5f ...
    let nested_bytes = [0x5F, 0x5F, 0x41, 0x01, 0xFF, 0xFF];
    assert!(decode_from_slice::<Vec<u8>, _>(&nested_bytes, cfg).is_err());

    // Invalid UTF-8 inside a chunk MUST be rejected
    let bad_utf8_str = [0x7F, 0x61, 0xFF, 0xFF];
    assert!(decode_from_slice::<String, _>(&bad_utf8_str, cfg).is_err());
}

#[test]
fn rfc8949_deterministic_validation_rejects_non_canonical() {
    let det = config::standard().with_deterministic_cbor();
    let lax = config::standard().with_cbor_format();

    // Non-minimal integer: 1 encoded as 0x18 0x01 (instead of 0x01)
    let non_min_int = [0x18, 0x01];
    assert_eq!(decode_from_slice::<u64, _>(&non_min_int, lax).unwrap().0, 1);
    assert!(decode_from_slice::<u64, _>(&non_min_int, det).is_err());

    // Non-minimal 16-bit integer: 200 encoded as 0x19 0x00 0xC8
    let non_min_u16 = [0x19, 0x00, 0xC8];
    assert_eq!(
        decode_from_slice::<u64, _>(&non_min_u16, lax).unwrap().0,
        200
    );
    assert!(decode_from_slice::<u64, _>(&non_min_u16, det).is_err());

    // Non-preferred float: 1.0 encoded as f32 (0xFA 0x3F 0x80 0x00 0x00) instead of f16 (0xF9 0x3C 0x00)
    let non_pref_f32 = [0xFA, 0x3F, 0x80, 0x00, 0x00];
    assert_eq!(
        decode_from_slice::<f32, _>(&non_pref_f32, lax).unwrap().0,
        1.0
    );
    assert!(decode_from_slice::<f32, _>(&non_pref_f32, det).is_err());

    // Non-canonical NaN (0xF9 0x7E 0x01 instead of 0xF9 0x7E 0x00)
    let non_canon_nan = [0xF9, 0x7E, 0x01];
    assert!(
        decode_from_slice::<f32, _>(&non_canon_nan, lax)
            .unwrap()
            .0
            .is_nan()
    );
    assert!(decode_from_slice::<f32, _>(&non_canon_nan, det).is_err());

    // Indefinite length array MUST be rejected in deterministic mode
    let indef_arr = [0x9F, 0x01, 0xFF];
    assert!(decode_from_slice::<Vec<u8>, _>(&indef_arr, det).is_err());

    // Duplicate map key MUST be rejected in deterministic mode
    let dup_map = [0xA2, 0x01, 0x02, 0x01, 0x03];
    assert!(matches!(
        decode_from_slice::<BTreeMap<u8, u8>, _>(&dup_map, det),
        Err(DecodeError::DuplicateMapKey)
    ));
    assert!(matches!(
        decode_from_slice::<HashMap<u8, u8>, _>(&dup_map, det),
        Err(DecodeError::DuplicateMapKey)
    ));

    // Unsorted map keys in CborValue MUST be rejected in deterministic mode
    // Key -1 (0x20) before Key 10 (0x0A) violates RFC 8949 §4.2.1
    let unsorted_map = [0xA2, 0x20, 0x01, 0x0A, 0x02];
    assert!(decode_from_slice::<CborValue, _>(&unsorted_map, lax).is_ok());
    assert!(decode_from_slice::<CborValue, _>(&unsorted_map, det).is_err());

    // Reserved 2-byte simple value < 32 (0xF8 0x14) MUST be rejected
    let reserved_simple = [0xF8, 0x14];
    assert!(decode_from_slice::<CborValue, _>(&reserved_simple, lax).is_err());
}

#[test]
fn cbor_tags_and_value_roundtrip() {
    let cfg = config::standard().with_cbor_format();
    let det = config::standard().with_deterministic_cbor();

    let sd = SelfDescribedCbor("hello".to_string());
    let enc = encode_to_vec(&sd, cfg).unwrap();
    // Tag 55799 = 0xD9 0xD9 0xF7
    assert_eq!(&enc[..3], &[0xD9, 0xD9, 0xF7]);
    let (dec, _): (SelfDescribedCbor<String>, _) = decode_from_slice(&enc, cfg).unwrap();
    assert_eq!(dec, sd);

    let embedded = EmbeddedCbor(vec![0x82, 0x01, 0x02]);
    let enc_emb = encode_to_vec(&embedded, cfg).unwrap();
    assert_eq!(enc_emb[0], 0xD8);
    assert_eq!(enc_emb[1], 24);
    let (dec_emb, _): (EmbeddedCbor, _) = decode_from_slice(&enc_emb, cfg).unwrap();
    assert_eq!(dec_emb, embedded);

    let tagged = CborTag::new(TAG_SELF_DESCRIBED_CBOR, 42u32);
    let enc_tag = encode_to_vec(tagged, cfg).unwrap();
    let (dec_tag, _): (CborTag<u32>, _) = decode_from_slice(&enc_tag, cfg).unwrap();
    assert_eq!(dec_tag, tagged);

    let val = CborValue::Map(vec![
        (CborValue::from_i64(-1), CborValue::Null),
        (CborValue::Unsigned(10), CborValue::Undefined),
        (
            CborValue::Text("arr".into()),
            CborValue::Array(vec![
                CborValue::Bool(true),
                CborValue::Bytes(vec![1, 2, 3]),
                CborValue::Float(1.5),
                CborValue::Simple(16),
                CborValue::Tag(99, Box::new(CborValue::Simple(32))),
            ]),
        ),
    ]);
    let enc_val = encode_to_vec(&val, det).unwrap();
    let (dec_val, n): (CborValue, _) = decode_from_slice(&enc_val, det).unwrap();
    assert_eq!(n, enc_val.len());
    // In deterministic mode, 10 (0x0A) sorts before -1 (0x20) before "arr" (0x63...)
    let entries = dec_val.as_map().unwrap();
    assert_eq!(entries[0].0, CborValue::Unsigned(10));
    assert_eq!(entries[1].0, CborValue::Negative(0));
    assert_eq!(entries[2].0, CborValue::Text("arr".into()));
}

#[test]
fn rfc8742_cbor_sequences() {
    let cfg = config::standard().with_cbor_format();
    let items = vec![1u32, 2, 300, 70000];
    let seq_bytes = encode_cbor_sequence(&items, cfg).unwrap();
    // No array header byte; starts directly with 0x01
    assert_eq!(seq_bytes[0], 0x01);
    let decoded: Vec<u32> = decode_cbor_sequence(&seq_bytes, cfg).unwrap();
    assert_eq!(decoded, items);

    let empty: Vec<u32> = decode_cbor_sequence(&[], cfg).unwrap();
    assert!(empty.is_empty());

    let streamed: Result<Vec<u32>, _> = CborSequenceIter::new(&seq_bytes, cfg).collect();
    assert_eq!(streamed.unwrap(), items);
}

#[test]
fn rfc9052_cose_messages_and_structures() {
    let mut prot_map = HeaderMap::new();
    prot_map.set_alg(-7); // ES256
    let protected = ProtectedHeader::from_map(&prot_map).unwrap();
    assert_eq!(protected.to_map().unwrap().alg(), Some(-7));

    let mut unprotected = HeaderMap::new();
    unprotected.set_kid(b"key-1".to_vec());

    // 1. COSE_Sign1 (Tag 18)
    let sign1 = CoseSign1 {
        protected: protected.clone(),
        unprotected: unprotected.clone(),
        payload: Some(b"hello cose".to_vec()),
        signature: vec![0xAA; 64],
    };
    let sign1_bytes = sign1.to_tagged_bytes().unwrap();
    assert_eq!(sign1_bytes[0], 0xC0 | TAG_COSE_SIGN1 as u8);
    assert_eq!(CoseSign1::from_tagged_bytes(&sign1_bytes).unwrap(), sign1);
    assert_eq!(
        decode_from_slice::<CoseMessage, _>(&sign1_bytes, config::standard().with_cbor_format())
            .unwrap()
            .0,
        CoseMessage::Sign1(sign1.clone())
    );

    // 2. COSE_Sign (Tag 98)
    let sign = CoseSign {
        protected: ProtectedHeader::empty(),
        unprotected: HeaderMap::new(),
        payload: None, // detached payload -> null
        signatures: vec![CoseSignature {
            protected: protected.clone(),
            unprotected: unprotected.clone(),
            signature: vec![0xBB; 64],
        }],
    };
    let sign_bytes = sign.to_tagged_bytes().unwrap();
    assert_eq!(CoseSign::from_tagged_bytes(&sign_bytes).unwrap(), sign);

    // 3. COSE_Encrypt0 (Tag 16) & COSE_Encrypt (Tag 96)
    let enc0 = CoseEncrypt0 {
        protected: protected.clone(),
        unprotected: unprotected.clone(),
        ciphertext: Some(vec![1, 2, 3, 4]),
    };
    assert_eq!(
        CoseEncrypt0::from_tagged_bytes(&enc0.to_tagged_bytes().unwrap()).unwrap(),
        enc0
    );

    let enc = CoseEncrypt {
        protected: protected.clone(),
        unprotected: HeaderMap::new(),
        ciphertext: Some(vec![5, 6, 7]),
        recipients: vec![CoseRecipient {
            protected: ProtectedHeader::empty(),
            unprotected: unprotected.clone(),
            ciphertext: None,
            recipients: Vec::new(),
        }],
    };
    assert_eq!(
        CoseEncrypt::from_tagged_bytes(&enc.to_tagged_bytes().unwrap()).unwrap(),
        enc
    );

    // 4. COSE_Mac0 (Tag 17) & COSE_Mac (Tag 97)
    let mac0 = CoseMac0 {
        protected: protected.clone(),
        unprotected: unprotected.clone(),
        payload: Some(b"auth".to_vec()),
        tag: vec![0x11; 16],
    };
    assert_eq!(
        CoseMac0::from_tagged_bytes(&mac0.to_tagged_bytes().unwrap()).unwrap(),
        mac0
    );

    let mac = CoseMac {
        protected: protected.clone(),
        unprotected: HeaderMap::new(),
        payload: Some(b"auth2".to_vec()),
        tag: vec![0x22; 16],
        recipients: vec![],
    };
    assert_eq!(
        CoseMac::from_tagged_bytes(&mac.to_tagged_bytes().unwrap()).unwrap(),
        mac
    );

    // 5. COSE_Key & COSE_KeySet
    let mut key = CoseKey::new();
    key.params.insert_int(KEY_KTY, CborValue::Unsigned(2)); // EC2
    key.params.insert_int(KEY_ALG, CborValue::from_i64(-7));
    key.params.insert(
        bincode_next::cbor::HeaderLabel::Int(-1),
        CborValue::Unsigned(1), // P-256
    );
    let keyset = CoseKeySet(vec![key.clone()]);
    let ks_bytes = encode_to_vec(&keyset, config::standard().with_deterministic_cbor()).unwrap();
    let (dec_ks, _): (CoseKeySet, _) =
        decode_from_slice(&ks_bytes, config::standard().with_deterministic_cbor()).unwrap();
    assert_eq!(dec_ks, keyset);
    assert_eq!(dec_ks.0[0].kty(), Some(2));

    // 6. Sig_structure, Enc_structure, MAC_structure deterministic encoding
    let sig_struct = SigStructure {
        context: "Signature1",
        body_protected: &protected.raw,
        sign_protected: None,
        external_aad: b"",
        payload: b"hello",
    }
    .to_bytes()
    .unwrap();
    assert_eq!(sig_struct[0], 0x84); // 4-element array

    let enc_struct = EncStructure {
        context: "Encrypt0",
        protected: &protected.raw,
        external_aad: b"aad",
    }
    .to_bytes()
    .unwrap();
    assert_eq!(enc_struct[0], 0x83); // 3-element array

    let mac_struct = MacStructure {
        context: "MAC0",
        protected: &protected.raw,
        external_aad: b"",
        payload: b"payload",
    }
    .to_bytes()
    .unwrap();
    assert_eq!(mac_struct[0], 0x84); // 4-element array
}
