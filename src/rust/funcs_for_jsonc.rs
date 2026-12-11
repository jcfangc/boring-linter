use std::fmt;
use std::io;

use serde::Deserialize;
use serde::de::{self, MapAccess, SeqAccess, Visitor};
use serde_json::{Map, Value};

#[derive(Default)]
struct Quotes {
    inside: bool,
    escaped: bool,
}

impl Quotes {
    fn consume(&mut self, byte: u8) -> bool {
        if self.inside {
            match byte {
                _ if self.escaped => self.escaped = false,
                b'\\' => self.escaped = true,
                b'"' => self.inside = false,
                _ => {}
            }
            true
        } else {
            self.inside = byte == b'"';
            self.inside
        }
    }
}

fn strip_comments(input: &mut [u8]) -> io::Result<()> {
    let mut quotes = Quotes::default();
    let mut index = 0;
    while index < input.len() {
        if quotes.consume(input[index]) {
            index += 1;
            continue;
        }
        let comment = input.get(index..index + 2);
        let end = match comment {
            Some(b"//") => input[index + 2..]
                .iter()
                .position(|byte| matches!(byte, b'\r' | b'\n'))
                .map_or(input.len(), |offset| index + 2 + offset),
            Some(b"/*") => input[index + 2..]
                .windows(2)
                .position(|pair| pair == b"*/")
                .map(|offset| index + 4 + offset)
                .ok_or_else(|| {
                    io::Error::new(
                        io::ErrorKind::InvalidData,
                        "unterminated JSONC block comment",
                    )
                })?,
            _ => {
                index += 1;
                continue;
            }
        };
        // Preserve the original line/column offsets for serde's errors.
        for byte in &mut input[index..end] {
            if !matches!(byte, b'\n' | b'\r') {
                *byte = b' ';
            }
        }
        index = end;
    }
    Ok(())
}

fn strip_trailing_commas(input: &mut [u8]) {
    let mut quotes = Quotes::default();
    let mut previous = None;
    for index in 0..input.len() {
        let byte = input[index];
        if quotes.consume(byte) {
            previous = Some(b'"');
            continue;
        }
        if byte.is_ascii_whitespace() {
            continue;
        }
        if byte == b','
            && previous.is_some_and(|value| !matches!(value, b'[' | b'{' | b',' | b':'))
            && input[index + 1..]
                .iter()
                .find(|value| !value.is_ascii_whitespace())
                .is_some_and(|value| matches!(value, b']' | b'}'))
        {
            input[index] = b' ';
        }
        previous = Some(byte);
    }
}

struct UniqueValue(Value);

impl<'de> Deserialize<'de> for UniqueValue {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(UniqueVisitor).map(Self)
    }
}

struct UniqueVisitor;

impl<'de> Visitor<'de> for UniqueVisitor {
    type Value = Value;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a JSON value without duplicate object keys")
    }
    fn visit_bool<E: de::Error>(self, value: bool) -> Result<Value, E> {
        Ok(value.into())
    }
    fn visit_i64<E: de::Error>(self, value: i64) -> Result<Value, E> {
        Ok(value.into())
    }
    fn visit_u64<E: de::Error>(self, value: u64) -> Result<Value, E> {
        Ok(value.into())
    }
    fn visit_f64<E: de::Error>(self, value: f64) -> Result<Value, E> {
        Ok(value.into())
    }
    fn visit_str<E: de::Error>(self, value: &str) -> Result<Value, E> {
        Ok(value.into())
    }
    fn visit_unit<E: de::Error>(self) -> Result<Value, E> {
        Ok(Value::Null)
    }
    fn visit_seq<A: SeqAccess<'de>>(self, mut sequence: A) -> Result<Value, A::Error> {
        let mut values = Vec::new();
        while let Some(UniqueValue(value)) = sequence.next_element()? {
            values.push(value);
        }
        Ok(Value::Array(values))
    }
    fn visit_map<A: MapAccess<'de>>(self, mut input: A) -> Result<Value, A::Error> {
        let mut values = Map::new();
        while let Some((key, UniqueValue(value))) = input.next_entry::<String, UniqueValue>()? {
            if values.contains_key(&key) {
                return Err(de::Error::custom(format!("duplicate JSONC key {key:?}")));
            }
            values.insert(key, value);
        }
        Ok(Value::Object(values))
    }
}

pub(super) fn parse_jsonc(source: &str) -> io::Result<Value> {
    let mut input = source
        .strip_prefix('\u{feff}')
        .unwrap_or(source)
        .as_bytes()
        .to_vec();
    strip_comments(&mut input)?;
    strip_trailing_commas(&mut input);
    let UniqueValue(value) = serde_json::from_slice(&input)?;
    Ok(value)
}
