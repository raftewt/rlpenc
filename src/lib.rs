use std::error::Error;
use std::fmt;

#[derive(Debug, PartialEq, Eq)]
pub enum RlpError {
    EmptyInput,
    InvalidHex(String),
    UnexpectedChar(char),
    UnclosedList,
}

impl fmt::Display for RlpError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RlpError::EmptyInput => write!(f, "expected at least one hex item"),
            RlpError::InvalidHex(value) => write!(f, "invalid hex value: {value}"),
            RlpError::UnexpectedChar(ch) => write!(f, "unexpected character: {ch}"),
            RlpError::UnclosedList => write!(f, "list is missing a closing bracket"),
        }
    }
}

impl Error for RlpError {}

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum Item {
    Bytes(Vec<u8>),
    List(Vec<Item>),
}

pub fn parse(input: &str) -> Result<Item, RlpError> {
    let mut parser = Parser {
        input: input.as_bytes(),
        pos: 0,
    };
    parser.skip_ws();
    if parser.at_end() {
        return Err(RlpError::EmptyInput);
    }
    let first = parser.parse_item()?;
    parser.skip_ws();
    if parser.at_end() {
        return Ok(first);
    }
    if parser.peek() != Some(b',') {
        return Err(RlpError::UnexpectedChar(parser.current_char()));
    }
    let mut items = vec![first];
    while parser.peek() == Some(b',') {
        parser.pos += 1;
        let item = parser.parse_item()?;
        items.push(item);
        parser.skip_ws();
    }
    if !parser.at_end() {
        return Err(RlpError::UnexpectedChar(parser.current_char()));
    }
    Ok(Item::List(items))
}

struct Parser<'a> {
    input: &'a [u8],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn parse_item(&mut self) -> Result<Item, RlpError> {
        self.skip_ws();
        match self.peek() {
            Some(b'[') => {
                self.pos += 1;
                self.parse_list()
            }
            Some(_) => {
                let token = self.parse_token()?;
                let bytes = decode_hex(&token)?;
                Ok(Item::Bytes(bytes))
            }
            None => Err(RlpError::EmptyInput),
        }
    }

    fn parse_list(&mut self) -> Result<Item, RlpError> {
        let mut items = Vec::new();
        loop {
            self.skip_ws();
            match self.peek() {
                Some(b']') => {
                    self.pos += 1;
                    return Ok(Item::List(items));
                }
                None => return Err(RlpError::UnclosedList),
                _ => {
                    let item = self.parse_item()?;
                    items.push(item);
                    self.skip_ws();
                    match self.peek() {
                        Some(b',') => self.pos += 1,
                        Some(b']') => {
                            self.pos += 1;
                            return Ok(Item::List(items));
                        }
                        Some(_) => return Err(RlpError::UnexpectedChar(self.current_char())),
                        None => return Err(RlpError::UnclosedList),
                    }
                }
            }
        }
    }

    fn parse_token(&mut self) -> Result<String, RlpError> {
        let start = self.pos;
        while let Some(&byte) = self.input.get(self.pos) {
            if byte == b',' || byte == b']' || byte == b'[' || byte.is_ascii_whitespace() {
                break;
            }
            self.pos += 1;
        }
        if start == self.pos {
            return Err(RlpError::EmptyInput);
        }
        let token = std::str::from_utf8(&self.input[start..self.pos])
            .map_err(|_| RlpError::InvalidHex(String::from("non utf8 input")))?;
        Ok(token.to_string())
    }

    fn skip_ws(&mut self) {
        while let Some(&byte) = self.input.get(self.pos) {
            if !byte.is_ascii_whitespace() {
                break;
            }
            self.pos += 1;
        }
    }

    fn peek(&self) -> Option<u8> {
        self.input.get(self.pos).copied()
    }

    fn at_end(&self) -> bool {
        self.pos >= self.input.len()
    }

    fn current_char(&self) -> char {
        self.input
            .get(self.pos)
            .copied()
            .map(char::from)
            .unwrap_or('?')
    }
}

fn decode_hex(token: &str) -> Result<Vec<u8>, RlpError> {
    let raw = token.trim();
    let raw = raw
        .strip_prefix("0x")
        .or_else(|| raw.strip_prefix("0X"))
        .unwrap_or(raw);
    if raw.is_empty() {
        return Ok(Vec::new());
    }
    if raw.len() % 2 != 0 {
        return Err(RlpError::InvalidHex(token.to_string()));
    }
    let mut out = Vec::with_capacity(raw.len() / 2);
    for pair in raw.as_bytes().chunks(2) {
        let high = hex_digit(pair[0]).ok_or_else(|| RlpError::InvalidHex(token.to_string()))?;
        let low = hex_digit(pair[1]).ok_or_else(|| RlpError::InvalidHex(token.to_string()))?;
        out.push((high << 4) | low);
    }
    Ok(out)
}

fn hex_digit(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

pub fn encode(item: &Item) -> Vec<u8> {
    match item {
        Item::Bytes(bytes) => encode_bytes(bytes),
        Item::List(items) => encode_list(items),
    }
}

fn encode_bytes(bytes: &[u8]) -> Vec<u8> {
    if bytes.len() == 1 && bytes[0] < 0x80 {
        return vec![bytes[0]];
    }
    let mut out = length_prefix(bytes.len(), 0x80);
    out.extend_from_slice(bytes);
    out
}

fn encode_list(items: &[Item]) -> Vec<u8> {
    let mut payload = Vec::new();
    for item in items {
        payload.extend(encode(item));
    }
    let mut out = length_prefix(payload.len(), 0xc0);
    out.extend(payload);
    out
}

fn length_prefix(len: usize, offset: u8) -> Vec<u8> {
    if len <= 55 {
        return vec![offset + len as u8];
    }
    let bytes = len.to_be_bytes();
    let first = bytes.iter().position(|&byte| byte != 0).unwrap_or(bytes.len() - 1);
    let width = bytes.len() - first;
    let mut out = Vec::with_capacity(1 + width);
    out.push(offset + 55 + width as u8);
    out.extend_from_slice(&bytes[first..]);
    out
}

pub fn to_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &byte in bytes {
        out.push(HEX[(byte >> 4) as usize] as char);
        out.push(HEX[(byte & 0x0f) as usize] as char);
    }
    out
}
