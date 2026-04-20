use crate::data_types::Int16;

#[derive(Debug)]
pub enum ApiKey {
    ApiVersions,
    DescribeTopicPartitions,
}

impl TryFrom<Int16> for ApiKey {
    type Error = anyhow::Error;

    fn try_from(value: Int16) -> Result<Self, Self::Error> {
        match value.get_value() {
            18 => Ok(ApiKey::ApiVersions),
            75 => Ok(ApiKey::DescribeTopicPartitions),
            v => Err(anyhow::anyhow!("Invalid api key {}", v)),
        }
    }
}

impl From<ApiKey> for Int16 {
    fn from(value: ApiKey) -> Self {
        match value {
            ApiKey::ApiVersions => Int16::new(18),
            ApiKey::DescribeTopicPartitions => Int16::new(75),
        }
    }
}

pub enum ApiError {
    None,
    UnsupportedVersion,
    UnknownTopicOrPartition,
}

impl TryFrom<Int16> for ApiError {
    type Error = anyhow::Error;

    fn try_from(value: Int16) -> Result<Self, Self::Error> {
        match value.get_value() {
            0 => Ok(ApiError::None),
            3 => Ok(ApiError::UnknownTopicOrPartition),
            35 => Ok(ApiError::UnsupportedVersion),
            v => Err(anyhow::anyhow!("Invalid api error {}", v)),
        }
    }
}

impl From<ApiError> for Int16 {
    fn from(value: ApiError) -> Self {
        match value {
            ApiError::None => Int16::new(0),
            ApiError::UnsupportedVersion => Int16::new(35),
            ApiError::UnknownTopicOrPartition => Int16::new(3),
        }
    }
}
