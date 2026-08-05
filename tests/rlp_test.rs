use rlp_encoder::{encode, parse, to_hex, Item, RlpError};

#[test]
fn single_small_byte_is_itself() {
    let item = Item::Bytes(vec![0x7f]);
    assert_eq!(to_hex(&encode(&item)), "7f");
}

#[test]
fn empty_bytes_use_short_string_prefix() {
    let item = Item::Bytes(Vec::new());
    assert_eq!(to_hex(&encode(&item)), "80");
}

#[test]
fn short_string_gets_length_prefix() {
    let item = Item::Bytes(b"dog".to_vec());
    assert_eq!(to_hex(&encode(&item)), "83646f67");
}

#[test]
fn list_of_small_bytes_gets_list_prefix() {
    let item = Item::List(vec![
        Item::Bytes(vec![0x01]),
        Item::Bytes(vec![0x02]),
        Item::Bytes(vec![0x03]),
    ]);
    assert_eq!(to_hex(&encode(&item)), "c3010203");
}

#[test]
fn parses_top_level_comma_list() {
    let item = parse("0x01,0x02,0x03").unwrap();
    assert_eq!(
        item,
        Item::List(vec![
            Item::Bytes(vec![0x01]),
            Item::Bytes(vec![0x02]),
            Item::Bytes(vec![0x03]),
        ])
    );
}

#[test]
fn parses_nested_lists() {
    let item = parse("[0x01,0x02],0x03").unwrap();
    assert_eq!(
        item,
        Item::List(vec![
            Item::List(vec![Item::Bytes(vec![0x01]), Item::Bytes(vec![0x02])]),
            Item::Bytes(vec![0x03]),
        ])
    );
    assert_eq!(to_hex(&encode(&item)), "c4c2010203");
}

#[test]
fn rejects_odd_hex() {
    assert!(matches!(parse("0x1"), Err(RlpError::InvalidHex(_))));
}

#[test]
fn rejects_unclosed_list() {
    assert!(matches!(parse("[0x01,0x02"), Err(RlpError::UnclosedList)));
}
