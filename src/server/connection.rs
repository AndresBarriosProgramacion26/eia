use crate::engine::EvictionPolicy;
use crate::protocol::{Frame, MAX_BULK_LEN, dispatch, encode, parse_frame};
use crate::state::ServerState;
use bytes::{Buf, BytesMut};
use std::io;
use std::sync::{Arc, Mutex};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

const MAX_BUFFERED: usize = MAX_BULK_LEN + 1024 * 1024;

pub async fn handle_connection<P: EvictionPolicy + Send + 'static>(
    mut stream: TcpStream,
    state: Arc<Mutex<ServerState<P>>>,
    policy: String,
) -> io::Result<()> {
    let mut buffer = BytesMut::with_capacity(4096);
    loop {
        loop {
            match parse_frame(&buffer) {
                Ok(Some((request, used))) => {
                    buffer.advance(used);
                    let response = {
                        let mut guard = state
                            .lock()
                            .unwrap_or_else(|poisoned| poisoned.into_inner());
                        dispatch(&mut *guard, request, &policy)
                    };
                    stream.write_all(&encode(&response)).await?;
                }
                Ok(None) => break,
                Err(error) => {
                    stream
                        .write_all(&encode(&Frame::err(format!("ERR {error}"))))
                        .await?;
                    return Ok(());
                }
            }
        }
        if buffer.len() > MAX_BUFFERED {
            stream
                .write_all(&encode(&Frame::err("ERR request exceeds size limit")))
                .await?;
            return Ok(());
        }
        let read = stream.read_buf(&mut buffer).await?;
        if read == 0 {
            return Ok(());
        }
    }
}
