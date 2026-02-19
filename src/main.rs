#![allow(unused_imports)]
use std::{io::Write, net::TcpListener};

use bytes::{BufMut, Bytes, BytesMut};

#[derive(Debug, Default)]
struct Header {
    correlation_id: i32,
}

#[derive(Debug, Default)]
struct Message {
    message_size: i32,
    header: Header,
}

impl Message {
    fn encode() -> BytesMut {
        let mut msg_bytes = BytesMut::new();

        // message size
        msg_bytes.put_i32(2);

        // header
        msg_bytes.put_i32(7);

        msg_bytes
    }
}

fn main() -> anyhow::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:9092").unwrap();

    for stream in listener.incoming() {
        match stream {
            Ok(mut stream) => {
                let res = Message::encode();

                stream.write_all(&res)?;
            }
            Err(e) => {
                return Err(anyhow::anyhow!("error: {}", e));
            }
        }
    }

    Ok(())
}
