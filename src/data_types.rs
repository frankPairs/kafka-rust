use anyhow::Context;
use bytes::{Buf, BufMut, BytesMut};
use std::fmt::Debug;

use crate::data_types;

pub trait DataTypeEncoder {
    fn encode(&self) -> anyhow::Result<BytesMut>;
}

pub trait DataTypeDecoder
where
    Self: Sized,
{
    fn decode(bytes: &mut BytesMut) -> anyhow::Result<Self>;
}

/// Represents a sequence of objects of a given type T. Type T can be either a primitive type (e.g. STRING) or a structure.
/// First, the length N + 1 is given as an UNSIGNED_VARINT. Then N instances of type T follow. A null array is represented with a length of 0. In protocol documentation an array of T instances is referred to as [T].
#[derive(Debug, Clone)]
pub struct CompactArray<T: DataTypeDecoder + DataTypeEncoder>(Vec<T>);

impl<T> CompactArray<T>
where
    T: DataTypeDecoder + DataTypeEncoder + Debug,
{
    pub fn new(values: Vec<T>) -> Self {
        Self(values)
    }

    pub fn get_value(&self) -> &[T] {
        self.0.as_slice()
    }
}

impl<T> DataTypeEncoder for CompactArray<T>
where
    T: DataTypeEncoder + DataTypeDecoder + Debug,
{
    fn encode(&self) -> anyhow::Result<BytesMut> {
        let mut bytes = BytesMut::new();

        bytes.put_u8(self.0.len() as u8 + 1);

        for data_type in &self.0 {
            let encoded_value = data_type
                .encode()
                .with_context(|| format!("ERROR: CompactArray encode"))?;

            bytes.put(encoded_value)
        }

        Ok(bytes)
    }
}

impl<T> DataTypeDecoder for CompactArray<T>
where
    T: DataTypeEncoder + DataTypeDecoder + Debug,
{
    fn decode(bytes: &mut BytesMut) -> anyhow::Result<Self> {
        let len = bytes.get_u8() - 1;
        let mut values: Vec<T> = vec![];

        if len == 0 {
            Ok(CompactArray(values))
        } else {
            for _ in 0..(len) {
                let value =
                    T::decode(bytes).with_context(|| format!("ERROR: CompactArray decode"))?;

                values.push(value);
            }

            Ok(CompactArray(values))
        }
    }
}

///	Represents a sequence of characters. First the length N + 1 is given as an UNSIGNED_VARINT . Then N bytes follow which are the UTF-8 encoding of the character sequence.
#[derive(Debug, Clone)]
pub struct CompactString(String);

impl CompactString {
    pub fn new(value: &str) -> Self {
        CompactString(value.to_string())
    }

    pub fn get_value(&self) -> String {
        self.0.clone()
    }
}

impl DataTypeEncoder for CompactString {
    fn encode(&self) -> anyhow::Result<BytesMut> {
        let mut bytes = BytesMut::new();

        bytes.put_u8(self.0.len() as u8 + 1);
        bytes.put(self.0.as_bytes());

        Ok(bytes)
    }
}

impl DataTypeDecoder for CompactString {
    fn decode(bytes: &mut BytesMut) -> anyhow::Result<Self> {
        let len = bytes.get_u8() - 1;

        if len == 0 {
            Ok(CompactString(String::new()))
        } else {
            let value = bytes.copy_to_bytes(len as usize);
            let value = String::from_utf8(value.to_vec()).context("Decode bytes into string")?;

            Ok(CompactString(value))
        }
    }
}

///  Represents an integer between -231 and 231-1 inclusive. The values are encoded using four bytes in network byte order (big-endian).
#[derive(Debug, Clone)]
pub struct Int32(i32);

impl Int32 {
    pub fn new(value: i32) -> Self {
        Self(value)
    }

    pub fn get_value(&self) -> i32 {
        self.0
    }
}

impl DataTypeEncoder for Int32 {
    fn encode(&self) -> anyhow::Result<BytesMut> {
        let mut bytes = BytesMut::new();

        bytes.put_i32(self.0);

        Ok(bytes)
    }
}

impl DataTypeDecoder for Int32 {
    fn decode(bytes: &mut BytesMut) -> anyhow::Result<Self> {
        Ok(Int32(bytes.get_i32()))
    }
}

///  Represents an integer between -231 and 231-1 inclusive. The values are encoded using four bytes in network byte order (big-endian).
#[derive(Debug, Clone)]
pub struct Int16(i16);

impl Int16 {
    pub fn new(value: i16) -> Self {
        Self(value)
    }

    pub fn get_value(&self) -> i16 {
        self.0
    }
}

impl DataTypeEncoder for Int16 {
    fn encode(&self) -> anyhow::Result<BytesMut> {
        let mut bytes = BytesMut::new();

        bytes.put_i16(self.0);

        Ok(bytes)
    }
}

impl DataTypeDecoder for Int16 {
    fn decode(bytes: &mut BytesMut) -> anyhow::Result<Self> {
        Ok(Int16(bytes.get_i16()))
    }
}

/// 	Represents an integer between -27 and 27-1 inclusive. Use -1 when value is null.
#[derive(Debug, Clone)]
pub struct NullableInt8(Option<i8>);

impl NullableInt8 {
    pub fn new(value: Option<i8>) -> Self {
        Self(value)
    }

    pub fn get_value(&self) -> Option<i8> {
        self.0
    }
}

impl DataTypeEncoder for NullableInt8 {
    fn encode(&self) -> anyhow::Result<BytesMut> {
        let mut bytes = BytesMut::new();

        match self.0 {
            Some(v) => {
                bytes.put_i8(v);
            }
            // -1 is used to represent a null value
            None => {
                bytes.put_i8(-1);
            }
        };

        Ok(bytes)
    }
}

impl DataTypeDecoder for NullableInt8 {
    fn decode(bytes: &mut BytesMut) -> anyhow::Result<Self> {
        let value = bytes.get_i8();

        if value == -1 {
            Ok(NullableInt8(None))
        } else {
            Ok(NullableInt8(Some(value)))
        }
    }
}

/// Represents a sequence of characters. First the length N + 1 is given as an UNSIGNED_VARINT . Then N bytes follow which are the UTF-8 encoding of the character sequence. A null string is represented with a length of 0.
#[derive(Debug, Clone)]
pub struct NullableString(Option<String>);

impl NullableString {
    pub fn new(value: Option<String>) -> Self {
        Self(value)
    }

    pub fn get_value(&self) -> Option<String> {
        self.0.clone()
    }
}

impl DataTypeEncoder for NullableString {
    fn encode(&self) -> anyhow::Result<BytesMut> {
        let mut bytes = BytesMut::new();

        match &self.0 {
            Some(v) => {
                bytes.put_i16(v.len() as i16);
                bytes.put(v.as_bytes());
            }
            None => {
                bytes.put_i16(-1);
            }
        }

        Ok(bytes)
    }
}

impl DataTypeDecoder for NullableString {
    fn decode(bytes: &mut BytesMut) -> anyhow::Result<Self> {
        let len = bytes.get_i16();

        if len == -1 {
            return Ok(NullableString(None));
        }

        if len == 0 {
            return Ok(NullableString(Some(String::new())));
        }

        let value = bytes.copy_to_bytes(len as usize);
        let value = String::from_utf8(value.to_vec()).context("Decode bytes into string")?;

        Ok(NullableString(Some(value)))
    }
}

///	Represents a boolean value in a byte. Values 0 and 1 are used to represent false and true respectively. When reading a boolean value, any non-zero value is considered true.
#[derive(Debug, Clone)]
pub struct Boolean(bool);

impl Boolean {
    pub fn new(value: bool) -> Self {
        Self(value)
    }

    pub fn get_value(&self) -> bool {
        self.0
    }
}

impl DataTypeEncoder for Boolean {
    fn encode(&self) -> anyhow::Result<BytesMut> {
        let mut bytes = BytesMut::new();

        if self.0 {
            bytes.put_u8(1);
        } else {
            bytes.put_u8(0);
        }

        Ok(bytes)
    }
}

impl DataTypeDecoder for Boolean {
    fn decode(bytes: &mut BytesMut) -> anyhow::Result<Self> {
        let value = bytes.get_u8();

        if value > 1 {
            return Err(anyhow::anyhow!("ERROR: Invalid boolean value {}", value));
        }

        Ok(Boolean(value == 1))
    }
}

#[derive(Debug, Clone)]
pub struct TaggedFields;

impl TaggedFields {
    pub fn new() -> Self {
        Self
    }
}

impl DataTypeEncoder for TaggedFields {
    fn encode(&self) -> anyhow::Result<BytesMut> {
        let mut bytes = BytesMut::new();

        bytes.put_u8(0);

        Ok(bytes)
    }
}

impl DataTypeDecoder for TaggedFields {
    fn decode(bytes: &mut BytesMut) -> anyhow::Result<Self> {
        bytes.get_u8();

        Ok(TaggedFields)
    }
}

/// Represents a type 4 immutable universally unique identifier (Uuid). The values are encoded using sixteen bytes in network byte order (big-endian).
#[derive(Debug, Clone)]
pub struct Uuid(i128);

impl Uuid {
    pub fn new(value: i128) -> Self {
        Self(value)
    }

    pub fn get_value(&self) -> i128 {
        self.0
    }
}

impl DataTypeEncoder for Uuid {
    fn encode(&self) -> anyhow::Result<BytesMut> {
        let mut bytes = BytesMut::new();

        bytes.put_i128(self.0);

        Ok(bytes)
    }
}

impl DataTypeDecoder for Uuid {
    fn decode(bytes: &mut BytesMut) -> anyhow::Result<Self> {
        let value = bytes.get_i128();

        Ok(Self(value))
    }
}
