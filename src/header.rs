use crate::data_types::{
    DataTypeDecoder, DataTypeEncoder, Int16, Int32, NullableString, TaggedFields,
};
use bytes::{BufMut, BytesMut};

#[derive(Debug)]
pub struct HeaderRequestV2 {
    pub request_api_key: Int16,
    pub request_api_version: Int16,
    pub correlation_id: Int32,
    pub client_id: NullableString,
    pub tag_buffer: TaggedFields,
}

impl HeaderRequestV2 {
    pub fn decode(bytes: &mut BytesMut) -> anyhow::Result<HeaderRequestV2> {
        let request_api_key = Int16::decode(bytes)?;
        let request_api_version = Int16::decode(bytes)?;
        let correlation_id = Int32::decode(bytes)?;
        let client_id = NullableString::decode(bytes)?;
        let tag_buffer = TaggedFields::decode(bytes)?;

        Ok(HeaderRequestV2 {
            request_api_key,
            request_api_version,
            correlation_id,
            client_id,
            tag_buffer,
        })
    }
}

pub struct HeaderResponseV0 {
    pub correlation_id: Int32,
}

impl HeaderResponseV0 {
    pub fn encode(self) -> anyhow::Result<BytesMut> {
        let mut bytes = BytesMut::new();

        bytes.put(self.correlation_id.encode()?);

        Ok(bytes)
    }
}
pub struct HeaderResponseV1 {
    pub correlation_id: Int32,
    pub tag_buffer: TaggedFields,
}

impl HeaderResponseV1 {
    pub fn encode(self) -> anyhow::Result<BytesMut> {
        let mut bytes = BytesMut::new();

        bytes.put(self.correlation_id.encode()?);
        bytes.put(self.tag_buffer.encode()?);

        Ok(bytes)
    }
}
