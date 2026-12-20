// port of: Arc-160.8/extensions/arcnet/src/arc/net/ClientDiscoveryHandler.java

use std::net::SocketAddr;

/// `java.net.DatagramPacket`: a buffer, the received length and the sender's address.
#[derive(Clone, Debug)]
pub struct DatagramPacket {
    pub data: Vec<u8>,
    pub length: i32,
    pub address: Option<SocketAddr>,
}

impl DatagramPacket {
    /// `new DatagramPacket(new byte[size], size)`
    pub fn new(size: i32) -> Self {
        DatagramPacket { data: vec![0; size.max(0) as usize], length: size, address: None }
    }

    pub fn get_data(&self) -> &[u8] {
        &self.data
    }

    pub fn get_length(&self) -> i32 {
        self.length
    }

    pub fn get_socket_address(&self) -> Option<SocketAddr> {
        self.address
    }
}

pub trait ClientDiscoveryHandler: Send + Sync {
    /// Implementations of this method should return a new `DatagramPacket` that the `Client` will use to fill with the
    /// incoming packet data sent by the `ServerDiscoveryHandler`.
    fn new_datagram_packet(&self) -> DatagramPacket;

    /// Called when the `Client` discovers a host.
    /// @param datagramPacket the same `DatagramPacket` from `newDatagramPacket()`, after being filled with the incoming
    /// packet data.
    fn discovered_host(&self, datagram_packet: &DatagramPacket);

    /// Called right before the `Client#discoverHost(int, int)` or `Client#discoverHosts(int, int)` method exits. This
    /// allows the implementation to clean up any resources used.
    fn finish(&self);
}
