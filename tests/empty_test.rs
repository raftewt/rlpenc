use rlp_encoder::{encode, parse, to_hex, Item};

#[test]
fn empty_hex_token_is_empty_bytes() {
    let item = parse("0x").unwrap();
    assert_eq!(item, Item::Bytes(Vec::new()));
    assert_eq!(to_hex(&encode(&item)), "80");
}

#[test]
fn empty_list_encodes_as_c0() {
    let item = parse("[]").unwrap();
    assert_eq!(to_hex(&encode(&item)), "c0");
}
