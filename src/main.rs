#![allow(unused_imports)]
use std::{
    io::{Read, Write},
    net::TcpListener,
};

use bytes::{Buf, BufMut, Bytes, BytesMut};

#[derive(Debug, Default)]
struct Header {
    request_api_key: i16,
    request_api_version: i16,
    correlation_id: i32,
}

#[derive(Debug, Default)]
struct Message {
    message_size: i32,
    header: Header,
}

impl Message {
    fn encode(req: &Message) -> BytesMut {
        let mut msg_bytes = BytesMut::new();

        // message size
        msg_bytes.put_i32(2);

        // header
        msg_bytes.put_i32(req.header.correlation_id);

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
        }
    }
}

fn main() -> anyhow::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:9092").unwrap();

    for stream in listener.incoming() {
        match stream {
            Ok(mut stream) => {
                let mut buf = [0; 1024];

                println!("Reading stream...");

                loop {
                    match stream.read(&mut buf) {
                        Ok(_) => {
                            println!("Reading stream completed");
                            break;
                        }
                        Err(err) => {
                            return Err(anyhow::anyhow!("ERROR: {}", err));
                        }
                    }
                }

                println!("Complete.");

                let req = Message::decode(&buf);
                let res = Message::encode(&req);

                stream.write_all(&res)?;
            }
            Err(e) => {
                return Err(anyhow::anyhow!("error: {}", e));
            }
        }
    }

    Ok(())
}
