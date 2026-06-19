use rlpenc::{encode, encode_bytes, encode_input, parse_hex, parse_items, to_hex, Item, RlpError};

#[test]
fn single_low_byte_is_itself() {
    assert_eq!(to_hex(&encode_bytes(&[0x01])), "0x01");
}

#[test]
fn single_high_byte_gets_prefix() {
    assert_eq!(to_hex(&encode_bytes(&[0x80])), "0x8180");
}

#[test]
fn short_string_uses_length_prefix() {
    assert_eq!(to_hex(&encode_bytes(b"dog")), "0x83646f67");
}

#[test]
fn empty_string_and_list_have_fixed_forms() {
    assert_eq!(to_hex(&encode_bytes(&[])), "0x80");
    assert_eq!(to_hex(&encode(&Item::List(Vec::new()))), "0xc0");
}

#[test]
fn known_two_item_vector() {
    let items = vec![Item::Bytes(b"cat".to_vec()), Item::Bytes(b"dog".to_vec())];
    assert_eq!(to_hex(&encode(&Item::List(items))), "0xc88363617483646f67");
}

#[test]
fn long_payload_carries_length_bytes() {
    let data = vec![0x61u8; 56];
    let encoded = encode_bytes(&data);
    assert_eq!(encoded[0], 0xb8);
    assert_eq!(encoded[1], 56);
    assert_eq!(encoded.len(), 58);
}

#[test]
fn hex_parsing_accepts_prefix_and_case() {
    assert_eq!(parse_hex("0xFF").unwrap(), vec![0xff]);
    assert_eq!(parse_hex("2a").unwrap(), vec![0x2a]);
    assert_eq!(parse_hex("0x").unwrap(), Vec::<u8>::new());
}

#[test]
fn hex_parsing_rejects_bad_input() {
    assert_eq!(parse_hex("0x1"), Err(RlpError::OddHexDigits("0x1".to_string())));
    assert!(matches!(parse_hex("0xzz"), Err(RlpError::InvalidHex(_))));
}

#[test]
fn nested_expression_round_trips() {
    assert_eq!(encode_input("0x01,[0x02,0x03]").unwrap(), "0xc401c20203");
}

#[test]
fn several_top_level_items_become_a_list() {
    assert_eq!(encode_input("0x01,0x02,0x03").unwrap(), "0xc3010203");
}

#[test]
fn single_top_level_item_stays_unwrapped() {
    assert_eq!(encode_input("0x7f").unwrap(), "0x7f");
}

#[test]
fn empty_input_is_rejected() {
    assert_eq!(parse_items("   "), Err(RlpError::EmptyInput));
}
