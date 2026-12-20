// port of: Arc-160.8/extensions/arcnet/src/arc/net/InputStreamSender.java

//! A `TcpIdleSender` that sends an input stream in chunks; [`ChunkConverter::next_chunk`] (`next(byte[] chunk)`) turns
//! a chunk into the object to send.

use std::io::Read;
use std::sync::Mutex;

use super::arc_net_exception::ArcNetException;
use super::net_serializer::NetObject;
use super::tcp_idle_sender::IdleSource;

pub trait ChunkConverter: Send + Sync {
    fn next_chunk(&self, chunk: &[u8]) -> NetObject;
}

pub struct InputStreamSender<C: ChunkConverter> {
    input: Mutex<Box<dyn Read + Send>>,
    chunk: Mutex<Vec<u8>>,
    pub converter: C,
}

impl<C: ChunkConverter> InputStreamSender<C> {
    pub fn new(input: Box<dyn Read + Send>, chunk_size: i32, converter: C) -> Self {
        InputStreamSender { input: Mutex::new(input), chunk: Mutex::new(vec![0; chunk_size as usize]), converter }
    }
}

impl<C: ChunkConverter> IdleSource for InputStreamSender<C> {
    fn next(&self) -> Option<NetObject> {
        let mut input = self.input.lock().unwrap();
        let mut chunk = self.chunk.lock().unwrap();
        let mut total = 0;
        while total < chunk.len() {
            let count = match input.read(&mut chunk[total..]) {
                Ok(n) => n,
                Err(ex) => panic!("{}", ArcNetException::from_cause(ex)),
            };
            if count == 0 {
                if total == 0 {
                    return None;
                }
                let partial = chunk[..total].to_vec();
                return Some(self.converter.next_chunk(&partial));
            }
            total += count;
        }
        Some(self.converter.next_chunk(&chunk))
    }
}
