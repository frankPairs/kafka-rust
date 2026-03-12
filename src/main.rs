use bytes::{Buf, BufMut, BytesMut};
use std::{
    io::{Read, Write},
    net::TcpListener,
    thread,
};

#[derive(Debug)]
enum ApiError {
    UnsupportedVersion,
    None,
}

impl ApiError {
    fn code(&self) -> i16 {
        match self {
            ApiError::None => 0,
            ApiError::UnsupportedVersion => 35,
        }
    }
}

#[derive(Debug)]
enum ApiKey {
    ApiVersions,
    DescribeTopicPartitions,
}

impl ApiKey {
    fn code(&self) -> i16 {
        match self {
            ApiKey::ApiVersions => 18,
            ApiKey::DescribeTopicPartitions => 75,
        }
    }
}

#[derive(Debug)]
struct ApiKeyVersion {
    key: i16,
    min_version: i16,
    max_version: i16,
}

#[derive(Debug)]
enum Api {
    ApiVersions {
        error_code: ApiError,
        api_keys: Vec<ApiKeyVersion>,
        throttle_time_ms: i32,
    },
}

impl Api {
    fn encode(self) -> BytesMut {
        let mut msg_bytes = BytesMut::new();

        match self {
            Api::ApiVersions {
                error_code,
                api_keys,
                throttle_time_ms,
            } => {
                msg_bytes.put_i16(error_code.code());

                // First we add the length of the array
                msg_bytes.put_u8((api_keys.len() + 1) as u8);

                if !api_keys.is_empty() {
                    for api_key in api_keys {
                        msg_bytes.put_i16(api_key.key);
                        msg_bytes.put_i16(api_key.min_version);
                        msg_bytes.put_i16(api_key.max_version);

                        // Add tag buffer
                        msg_bytes.put_u8(0);
                    }
                }

                msg_bytes.put_i32(throttle_time_ms);

                // Add tag buffer
                msg_bytes.put_u8(0);
            }
        };

        msg_bytes
    }
}

#[derive(Debug)]
struct Header {
    request_api_key: i16,
    request_api_version: i16,
    correlation_id: i32,
}

impl Header {
    fn encode(req: &Message) -> BytesMut {
        let mut header_bytes = BytesMut::new();

        header_bytes.put_i32(req.header.correlation_id);

        header_bytes
    }
}

#[derive(Debug)]
struct Message {
    message_size: i32,
    header: Header,
    body: Option<Api>,
}

impl Message {
    fn encode(req: &Message) -> BytesMut {
        let mut msg_bytes = BytesMut::new();

        let api = if req.header.request_api_version >= 0 && req.header.request_api_version <= 4 {
            Api::ApiVersions {
                error_code: ApiError::None,
                api_keys: vec![
                    ApiKeyVersion {
                        key: ApiKey::ApiVersions.code(),
                        min_version: 0,
                        max_version: 4,
                    },
                    ApiKeyVersion {
                        key: ApiKey::DescribeTopicPartitions.code(),
                        min_version: 0,
                        max_version: 0,
                    },
                ],
                throttle_time_ms: 0,
            }
        } else {
            Api::ApiVersions {
                error_code: ApiError::UnsupportedVersion,
                api_keys: vec![],
                throttle_time_ms: 0,
            }
        };

        let header_bytes = Header::encode(&req);
        let body_bytes = api.encode();

        // message size
        let message_size = (header_bytes.len() + body_bytes.len()) as i32;
        msg_bytes.put_i32(message_size);

        msg_bytes.put(header_bytes);
        msg_bytes.put(body_bytes);

        msg_bytes
    }

    fn decode(content: &[u8]) -> Message {
        let mut content_bytes = BytesMut::from(content);

        let message_size = content_bytes.get_i32();
        let request_api_key = content_bytes.get_i16();
        let request_api_version = content_bytes.get_i16();
        let correlation_id = content_bytes.get_i32();

        Message {
            message_size,
            header: Header {
                request_api_key,
                request_api_version,
                correlation_id,
            },
            body: None,
        }
    }
}

fn main() -> anyhow::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:9092").unwrap();

    for stream in listener.incoming() {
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

                    let req = Message::decode(&buf);
                    let res = Message::encode(&req);

                    let mut res_display: Vec<String> = Vec::new();

                    for byte in res.iter() {
                        res_display.push(format!("{:2X}", byte));
                    }

                    println!("{}", res_display.join(" "));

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
