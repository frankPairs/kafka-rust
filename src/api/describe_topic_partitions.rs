use bytes::{BufMut, BytesMut};

use crate::{
    api::types::ApiError,
    data_types::{
        Boolean, CompactArray, CompactString, DataTypeDecoder, DataTypeEncoder, Int16, Int32,
        NullableInt8, TaggedFields, Uuid,
    },
};

#[derive(Debug)]
pub struct TopicRequestDataTypeV0 {
    /// The topic name
    pub topic_name: CompactString,
    /// Tagged fields
    pub tag_buffer: TaggedFields,
}

impl DataTypeDecoder for TopicRequestDataTypeV0 {
    fn decode(bytes: &mut BytesMut) -> anyhow::Result<Self> {
        let topic_name = CompactString::decode(bytes)?;

        let tag_buffer = TaggedFields::decode(bytes)?;

        Ok(TopicRequestDataTypeV0 {
            topic_name,
            tag_buffer,
        })
    }
}

impl DataTypeEncoder for TopicRequestDataTypeV0 {
    fn encode(&self) -> anyhow::Result<BytesMut> {
        unimplemented!("TopicRequestV0 does not implement encode method")
    }
}

#[derive(Debug)]
pub struct DescribeTopicPartitionsRequestV0 {
    /// Array of topics to get metadata for
    topics: CompactArray<TopicRequestDataTypeV0>,
    /// Tagged fields
    tag_buffer: TaggedFields,
}

impl DescribeTopicPartitionsRequestV0 {
    pub fn decode(bytes: &mut BytesMut) -> anyhow::Result<DescribeTopicPartitionsRequestV0> {
        let topics = CompactArray::decode(bytes)?;
        let tag_buffer = TaggedFields::decode(bytes)?;

        Ok(DescribeTopicPartitionsRequestV0 { topics, tag_buffer })
    }
}

#[derive(Debug)]
pub struct TopicResponseDataTypeV0 {
    /// Error code
    pub error_code: Int16,
    /// The topic name
    pub topic_name: CompactString,
    /// Topic UUID
    pub topic_id: Uuid,
    // Whether topic is internal
    pub is_internal: Boolean,
    /// Array of partition metadata
    pub partitions: CompactArray<CompactString>,
    /// Authorized operations bitfield (use 0)
    pub topic_authorized_operations: Int32,
    /// Tagged fields
    pub tag_buffer: TaggedFields,
}

impl DataTypeDecoder for TopicResponseDataTypeV0 {
    fn decode(_: &mut BytesMut) -> anyhow::Result<Self> {
        unimplemented!("TopicResponseV0 does not implement decode method")
    }
}

impl DataTypeEncoder for TopicResponseDataTypeV0 {
    fn encode(&self) -> anyhow::Result<BytesMut> {
        let mut bytes = BytesMut::new();

        bytes.put(self.error_code.encode()?);
        bytes.put(self.topic_name.encode()?);
        bytes.put(self.topic_id.encode()?);
        bytes.put(self.is_internal.encode()?);
        bytes.put(self.partitions.encode()?);
        bytes.put(self.topic_authorized_operations.encode()?);
        bytes.put(self.tag_buffer.encode()?);

        Ok(bytes)
    }
}
#[derive(Debug)]
pub struct DescribeTopicPartitionsResponseV0 {
    ///	Throttle time in milliseconds
    throttle_time_ms: Int32,
    /// Array of topic metadata
    topics: CompactArray<TopicResponseDataTypeV0>,
    /// Pagination cursor (use -1 for null)
    next_cursor: NullableInt8,
    /// Tagged fields
    tag_buffer: TaggedFields,
}

impl DescribeTopicPartitionsResponseV0 {
    pub fn encode(self) -> anyhow::Result<BytesMut> {
        let mut bytes = BytesMut::new();

        bytes.put(self.throttle_time_ms.encode()?);
        bytes.put(self.topics.encode()?);
        bytes.put(self.next_cursor.encode()?);
        bytes.put(self.tag_buffer.encode()?);

        Ok(bytes)
    }
}

pub struct DescribeTopicPartitionsV0Handler;

impl DescribeTopicPartitionsV0Handler {
    pub fn handle(bytes: &mut BytesMut) -> anyhow::Result<BytesMut> {
        let req_body = DescribeTopicPartitionsRequestV0::decode(bytes)?;

        let topics: Vec<TopicResponseDataTypeV0> = req_body
            .topics
            .get_value()
            .iter()
            .map(|topic| TopicResponseDataTypeV0 {
                error_code: ApiError::UnknownTopicOrPartition.into(),
                topic_name: topic.topic_name.clone(),
                topic_id: Uuid::new(0),
                is_internal: Boolean::new(false),
                partitions: CompactArray::new(vec![]),
                topic_authorized_operations: Int32::new(0),
                tag_buffer: TaggedFields::new(),
            })
            .collect();

        let res_body = DescribeTopicPartitionsResponseV0 {
            throttle_time_ms: Int32::new(0),
            topics: CompactArray::new(topics),
            next_cursor: NullableInt8::new(None),
            tag_buffer: TaggedFields::new(),
        };

        res_body.encode()
    }
}
