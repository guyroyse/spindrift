//! Everything the node knows about the network. The rest of the node sees
//! only `Link`, so another kind of link, such as raw Ethernet or LoRa, is one
//! more implementation.

use std::fs;
use std::io;
use std::net::{Ipv6Addr, SocketAddrV6, UdpSocket};

use spindrift_core::packet::PACKET_SIZE;

use crate::options::Network;

pub trait Link {
    fn send(&self, packet: &[u8; PACKET_SIZE]) -> io::Result<()>;

    /// Waits for the next packet and returns its length. A packet longer than
    /// `buffer` is cut short, which the decoder then rejects for its size.
    fn receive(&self, buffer: &mut [u8]) -> io::Result<usize>;
}

/// UDP over IPv6 multicast. Our own packets don't come back to us, because
/// multicast loopback is off.
pub struct Multicast {
    socket: UdpSocket,
    group: SocketAddrV6,
}

impl Multicast {
    pub fn join(network: &Network) -> io::Result<Multicast> {
        let interface = interface_index(&network.interface)?;
        let socket = UdpSocket::bind(SocketAddrV6::new(Ipv6Addr::UNSPECIFIED, network.port, 0, 0))?;
        socket.join_multicast_v6(&network.group, interface)?;
        socket.set_multicast_loop_v6(false)?;
        let group = SocketAddrV6::new(network.group, network.port, 0, interface);
        Ok(Multicast { socket, group })
    }
}

impl Link for Multicast {
    fn send(&self, packet: &[u8; PACKET_SIZE]) -> io::Result<()> {
        self.socket.send_to(packet, self.group).map(|_| ())
    }

    fn receive(&self, buffer: &mut [u8]) -> io::Result<usize> {
        self.socket.recv(buffer)
    }
}

/// IPv6 joins a group on an interface's index, not its address. Linux lists
/// each interface's index under /sys.
fn interface_index(name: &str) -> io::Result<u32> {
    let text = fs::read_to_string(format!("/sys/class/net/{name}/ifindex"))?;
    text.trim().parse().map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "unreadable interface index"))
}
