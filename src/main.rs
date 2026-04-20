mod api;
mod data_types;
mod header;

use crate::{
    api::{
        api_versions::{ApiVersionsUnsupportedVersionHandler, ApiVersionsV4Handler},
        describe_topic_partitions::DescribeTopicPartitionsV0Handler,
        types::ApiKey,
    },
    data_types::{DataTypeDecoder, Int32, TaggedFields},
    header::{HeaderRequestV2, HeaderResponseV0, HeaderResponseV1},
};
use anyhow::Context;
use bytes::{BufMut, BytesMut};
use std::{
    io::{Read, Write},
    net::TcpListener,
    thread,
};

struct Handler;

impl Handler {
    fn handle(mut bytes: BytesMut) -> anyhow::Result<BytesMut> {
        let _req_message_size = Int32::decode(&mut bytes)?;
        let req_header = HeaderRequestV2::decode(&mut bytes)?;

        let api_key: ApiKey = req_header.request_api_key.try_into()?;
        let api_version = req_header.request_api_version.get_value();

        let mut encoded_response = BytesMut::new();

        let mut res_header = BytesMut::new();

        let res_body = match (api_key, api_version) {
            (ApiKey::ApiVersions, version) if version >= 0 && version <= 4 => {
                res_header.put(
                    HeaderResponseV0 {
                        correlation_id: req_header.correlation_id,
                    }
                    .encode()?,
                );

                ApiVersionsV4Handler::handle(&mut bytes)?
            }
            (ApiKey::DescribeTopicPartitions, 0) => {
                res_header.put(
                    HeaderResponseV1 {
                        correlation_id: req_header.correlation_id,
                        tag_buffer: TaggedFields::new(),
                    }
                    .encode()?,
                );

                DescribeTopicPartitionsV0Handler::handle(&mut bytes)?
            }
            _ => {
                res_header.put(
                    HeaderResponseV0 {
                        correlation_id: req_header.correlation_id,
                    }
                    .encode()?,
                );

                ApiVersionsUnsupportedVersionHandler::handle(&mut bytes)?
            }
        };

        let res_message_size = (res_header.len() + res_body.len()) as i32;

        encoded_response.put_i32(res_message_size);
        encoded_response.put(res_header);
        encoded_response.put(res_body);

        Ok(encoded_response)
    }
}

struct KafkaServer {
    listener: TcpListener,
}

impl KafkaServer {
    fn bind(addr: &str) -> anyhow::Result<Self> {
        let listener = TcpListener::bind(addr).context("Error when binding the TcpListener")?;

        Ok(Self { listener })
    }

    fn listen(self) -> anyhow::Result<()> {
        for stream in self.listener.incoming() {
            match stream {
                Ok(mut stream) => {
                    thread::spawn(move || loop {
                        let mut buf = [0; 1024];

                        println!("Reading stream...");

                        loop {
                            match stream.read(&mut buf) {
                                Ok(_) => {
                                    println!("Reading stream completed");
                                    break;
                                }
                                Err(err) => {
                                    panic!("ERROR: {}", err);
                                }
                            }
                        }

                        let res = Handler::handle(BytesMut::from(buf.as_slice())).unwrap();

                        stream.write_all(&res).unwrap();
                    });
                }
                Err(e) => {
                    return Err(anyhow::anyhow!("error: {}", e));
                }
            }
        }

        Ok(())
    }
}

fn main() -> anyhow::Result<()> {
    let listener = KafkaServer::bind("127.0.0.1:9092")?;

    listener.listen()
}
