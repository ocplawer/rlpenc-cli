//! Core RLP encoding routines for the `rlpenc` command line tool.
//!
//! Single bytes below 0x80 encode as themselves, short payloads use a one
//! byte length prefix, and long payloads carry a big endian length first.

use std::collections::HashMap;
use std::fmt;

/// Errors raised while parsing the textual item syntax.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RlpError {
    /// The input string held no items at all.
    EmptyInput,
    /// A separator was followed by nothing.
    EmptyItem,
    /// A hex literal carried an odd number of digits.
    OddHexDigits(String),
    /// A hex literal used a character outside 0-9a-fA-F.
    InvalidHex(String),
    /// Brackets did not balance or a separator sat in the wrong place.
    UnbalancedBrackets,
}

impl fmt::Display for RlpError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RlpError::EmptyInput => write!(f, "input is empty"),
            RlpError::EmptyItem => write!(f, "empty item between separators"),
            RlpError::OddHexDigits(token) => write!(f, "odd hex digit count in {token}"),
            RlpError::InvalidHex(token) => write!(f, "invalid hex literal {token}"),
            RlpError::UnbalancedBrackets => write!(f, "unbalanced brackets or stray separator"),
        }
    }
}

impl std::error::Error for RlpError {}

/// One RLP item: a byte string or a nested list of items.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Item {
    Bytes(Vec<u8>),
    List(Vec<Item>),
}

/// Parse a `0x` prefixed or bare hex literal into raw bytes.
pub fn parse_hex(token: &str) -> Result<Vec<u8>, RlpError> {
    let digits = token
        .strip_prefix("0x")
        .or_else(|| token.strip_prefix("0X"))
        .unwrap_or(token);
    if digits.is_empty() {
        return Ok(Vec::new());
    }
    if digits.len() % 2 != 0 {
        return Err(RlpError::OddHexDigits(token.to_string()));
    }
    let raw = digits.as_bytes();
    let mut out = Vec::with_capacity(raw.len() / 2);
    for pair in raw.chunks(2) {
        let high = hex_nibble(pair[0]).ok_or_else(|| RlpError::InvalidHex(token.to_string()))?;
        let low = hex_nibble(pair[1]).ok_or_else(|| RlpError::InvalidHex(token.to_string()))?;
        out.push((high << 4) | low);
    }
    Ok(out)
}

fn hex_nibble(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

/// Parse a comma separated item expression such as `0x01,[0x02,0x03]`.
pub fn parse_items(input: &str) -> Result<Vec<Item>, RlpError> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(RlpError::EmptyInput);
    }
    let mut pos = 0usize;
    let items = parse_sequence(trimmed, &mut pos)?;
    skip_space(trimmed, &mut pos);
    if pos != trimmed.len() {
        return Err(RlpError::UnbalancedBrackets);
    }
    Ok(items)
}

fn parse_sequence(input: &str, pos: &mut usize) -> Result<Vec<Item>, RlpError> {
    let mut items = Vec::new();
    loop {
        skip_space(input, pos);
        match input[*pos..].chars().next() {
            None | Some(']') => return Ok(items),
            Some(',') => return Err(RlpError::EmptyItem),
            Some(_) => {}
        }
        items.push(parse_item(input, pos)?);
        skip_space(input, pos);
        match input[*pos..].chars().next() {
            Some(',') => *pos += 1,
            None | Some(']') => return Ok(items),
            Some(_) => return Err(RlpError::UnbalancedBrackets),
        }
    }
}

fn parse_item(input: &str, pos: &mut usize) -> Result<Item, RlpError> {
    skip_space(input, pos);
    if input[*pos..].starts_with('[') {
        *pos += 1;
        let items = parse_sequence(input, pos)?;
        skip_space(input, pos);
        if !input[*pos..].starts_with(']') {
            return Err(RlpError::UnbalancedBrackets);
        }
        *pos += 1;
        return Ok(Item::List(items));
    }
    let start = *pos;
    while let Some(ch) = input[*pos..].chars().next() {
        if ch == ',' || ch == ']' || ch == '[' || ch.is_whitespace() {
            break;
        }
        *pos += ch.len_utf8();
    }
    if start == *pos {
        return Err(RlpError::EmptyItem);
    }
    Ok(Item::Bytes(parse_hex(&input[start..*pos])?))
}

fn skip_space(input: &str, pos: &mut usize) {
    while let Some(ch) = input[*pos..].chars().next() {
        if !ch.is_whitespace() {
            break;
        }
        *pos += ch.len_utf8();
    }
}

/// Encode a single item, including nested lists, into RLP bytes.
pub fn encode(item: &Item) -> Vec<u8> {
    match item {
        Item::Bytes(data) => encode_bytes(data),
        Item::List(children) => {
            let mut payload = Vec::new();
            for child in children {
                payload.extend_from_slice(&encode(child));
            }
            wrap_payload(&payload, 0xc0, 0xf7)
        }
    }
}

/// Encode one byte string using the string prefixes.
pub fn encode_bytes(data: &[u8]) -> Vec<u8> {
    if data.len() == 1 && data[0] < 0x80 {
        return vec![data[0]];
    }
    wrap_payload(data, 0x80, 0xb7)
}

fn wrap_payload(payload: &[u8], short_base: u8, long_base: u8) -> Vec<u8> {
    let mut out = Vec::with_capacity(payload.len() + 9);
    if payload.len() <= 55 {
        out.push(short_base + payload.len() as u8);
    } else {
        let length = minimal_bytes(payload.len());
        out.push(long_base + length.len() as u8);
        out.extend_from_slice(&length);
    }
    out.extend_from_slice(payload);
    out
}

fn minimal_bytes(value: usize) -> Vec<u8> {
    let mut out = Vec::new();
    let mut rest = value;
    while rest > 0 {
        out.push((rest & 0xff) as u8);
        rest >>= 8;
    }
    out.reverse();
    out
}

/// Render bytes as lowercase `0x` prefixed hex.
pub fn to_hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(2 + bytes.len() * 2);
    out.push_str("0x");
    for byte in bytes {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

/// Parse and encode a whole expression, wrapping several items in a list.
pub fn encode_input(input: &str) -> Result<String, RlpError> {
    let items = parse_items(input)?;
    let encoded = if items.len() == 1 {
        encode(&items[0])
    } else {
        encode(&Item::List(items))
    };
    Ok(to_hex(&encoded))
}

/// Small lookup table of well known test vectors.
pub fn presets() -> HashMap<&'static str, Item> {
    let mut table = HashMap::new();
    table.insert("empty", Item::Bytes(Vec::new()));
    table.insert("true", Item::Bytes(vec![0x01]));
    table.insert("cat", Item::Bytes(b"cat".to_vec()));
    table.insert("dog", Item::Bytes(b"dog".to_vec()));
    table.insert(
        "pair",
        Item::List(vec![
            Item::Bytes(b"cat".to_vec()),
            Item::Bytes(b"dog".to_vec()),
        ]),
    );
    table
}
