use bytes::{BufMut, BytesMut};

use crate::{
    api::types::{ApiError, ApiKey},
    data_types::{CompactArray, DataTypeDecoder, DataTypeEncoder, Int16, Int32, TaggedFields},
};

#[derive(Debug)]
pub struct ApiKeyVersionResponseDataTypeV4 {
    pub key: Int16,
    pub min_version: Int16,
    pub max_version: Int16,
    pub tag_buffer: TaggedFields,
}

impl DataTypeEncoder for ApiKeyVersionResponseDataTypeV4 {
    fn encode(&self) -> anyhow::Result<bytes::BytesMut> {
        let mut bytes = BytesMut::new();

        bytes.put(self.key.encode()?);
        bytes.put(self.min_version.encode()?);
        bytes.put(self.max_version.encode()?);
        bytes.put(self.tag_buffer.encode()?);

        Ok(bytes)
    }
}
impl DataTypeDecoder for ApiKeyVersionResponseDataTypeV4 {
    fn decode(_: &mut BytesMut) -> anyhow::Result<Self> {
        unimplemented!("ApiKeyVersionResponseV4 does not implement the decode function")
    }
}

#[derive(Debug)]
pub struct ApiVersionResponseV4 {
    pub error_code: Int16,
    pub api_keys: CompactArray<ApiKeyVersionResponseDataTypeV4>,
    pub throttle_time_ms: Int32,
    pub tag_buffer: TaggedFields,
}

impl ApiVersionResponseV4 {
    pub fn encode(self) -> anyhow::Result<BytesMut> {
        let mut bytes = BytesMut::new();

        bytes.put(self.error_code.encode()?);
        bytes.put(self.api_keys.encode()?);
        bytes.put(self.throttle_time_ms.encode()?);
        bytes.put(self.tag_buffer.encode()?);

        Ok(bytes)
    }
}

pub struct ApiVersionsV4Handler;

impl ApiVersionsV4Handler {
    pub fn handle(_: &mut BytesMut) -> anyhow::Result<BytesMut> {
        let res = ApiVersionResponseV4 {
            error_code: ApiError::None.into(),
            api_keys: CompactArray::new(vec![
                ApiKeyVersionResponseDataTypeV4 {
                    key: ApiKey::ApiVersions.into(),
                    min_version: Int16::new(0),
                    max_version: Int16::new(4),
                    tag_buffer: TaggedFields::new(),
                },
                ApiKeyVersionResponseDataTypeV4 {
                    key: ApiKey::DescribeTopicPartitions.into(),
                    min_version: Int16::new(0),
                    max_version: Int16::new(0),
                    tag_buffer: TaggedFields::new(),
                },
            ]),
            throttle_time_ms: Int32::new(0),
            tag_buffer: TaggedFields::new(),
        };

        let encoded_res = res.encode()?;

        Ok(encoded_res)
    }
}

pub struct ApiVersionsUnsupportedVersionHandler;

impl ApiVersionsUnsupportedVersionHandler {
    pub fn handle(_: &mut BytesMut) -> anyhow::Result<BytesMut> {
        let res = ApiVersionResponseV4 {
            error_code: ApiError::UnsupportedVersion.into(),
            api_keys: CompactArray::new(vec![]),
            throttle_time_ms: Int32::new(0),
            tag_buffer: TaggedFields::new(),
        };

        res.encode()
    }
}
