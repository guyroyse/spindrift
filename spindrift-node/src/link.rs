//! Everything the node knows about the network. The rest of the node sees
//! only `Link`, so another kind of link, such as raw Ethernet or LoRa, is one
//! more implementation.

use std::fmt::Display;
use std::fs;
use std::io;
use std::net::{Ipv6Addr, SocketAddr, SocketAddrV6, UdpSocket};
use std::thread;
use std::time::Duration;

use spindrift_core::packet::PACKET_SIZE;

use crate::options::Network;

pub trait Link {
    /// Who a packet came from: an IP address here, a MAC address on Ethernet.
    type Peer: Copy + Ord + Display;

    fn send(&self, packet: &[u8; PACKET_SIZE]) -> io::Result<()>;

    /// Waits up to `timeout` for the next packet and returns its length and
    /// sender, or None if nothing arrived in time. A packet longer than
    /// `buffer` is cut short, which the decoder then rejects for its size.
    fn receive(&self, buffer: &mut [u8], timeout: Duration) -> io::Result<Option<(usize, Self::Peer)>>;
}

/// UDP over IPv6 multicast. Turning multicast loopback off keeps the OS from
/// handing our own packets back to us, but Docker's bridge sends them back
/// anyway (its ports are in "hairpin" mode), so packets from our own address
/// are ignored as well.
pub struct Multicast {
    socket: UdpSocket,
    group: SocketAddrV6,
    me: Ipv6Addr,
}

impl Multicast {
    /// `me` is our own link-local address, which our packets are sent from.
    pub fn join(network: &Network, me: Ipv6Addr) -> io::Result<Multicast> {
        let interface = interface_index(&network.interface)?;
        let socket = UdpSocket::bind(SocketAddrV6::new(Ipv6Addr::UNSPECIFIED, network.port, 0, 0))?;
        socket.join_multicast_v6(&network.group, interface)?;
        socket.set_multicast_loop_v6(false)?;
        let group = SocketAddrV6::new(network.group, network.port, 0, interface);
        Ok(Multicast { socket, group, me })
    }
}

impl Link for Multicast {
    type Peer = Ipv6Addr;

    fn send(&self, packet: &[u8; PACKET_SIZE]) -> io::Result<()> {
        self.socket.send_to(packet, self.group).map(|_| ())
    }

    fn receive(&self, buffer: &mut [u8], timeout: Duration) -> io::Result<Option<(usize, Ipv6Addr)>> {
        // A zero timeout means "wait forever" to the socket, so wait a moment.
        self.socket.set_read_timeout(Some(timeout.max(Duration::from_millis(1))))?;
        match self.socket.recv_from(buffer) {
            Ok((_, SocketAddr::V6(from))) if *from.ip() == self.me => Ok(None),
            Ok((length, SocketAddr::V6(from))) => Ok(Some((length, *from.ip()))),
            Ok((length, SocketAddr::V4(from))) => Ok(Some((length, from.ip().to_ipv6_mapped()))),
            Err(error) if matches!(error.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut) => Ok(None),
            Err(error) => Err(error),
        }
    }
}

/// IPv6 joins a group on an interface's index, not its address. Linux lists
/// each interface's index under /sys.
fn interface_index(name: &str) -> io::Result<u32> {
    let text = fs::read_to_string(format!("/sys/class/net/{name}/ifindex"))?;
    text.trim().parse().map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "unreadable interface index"))
}

/// Waits up to five seconds for the interface's link-local address to be
/// ready, and returns it. Other nodes see it as the sender of our packets.
///
/// A new link-local address is "tentative" for a moment while IPv6 checks
/// that no one else has it. Until then the OS sends from another address,
/// so the same node would show up in other nodes' logs as two senders.
pub fn ready_link_local_address(interface: &str) -> Option<Ipv6Addr> {
    for _ in 0..50 {
        if let Some(address) = link_local_address(interface) {
            return Some(address);
        }
        thread::sleep(Duration::from_millis(100));
    }
    None
}

const LINK_LOCAL_SCOPE: &str = "20";
const TENTATIVE: u8 = 0x40;

/// Linux lists each address in /proc/net/if_inet6 as 32 hex digits, then the
/// interface index, prefix length, scope, flags and interface name.
fn link_local_address(interface: &str) -> Option<Ipv6Addr> {
    let table = fs::read_to_string("/proc/net/if_inet6").ok()?;
    table
        .lines()
        .map(|line| line.split_whitespace().collect::<Vec<_>>())
        .find(|fields| fields.len() == 6 && fields[5] == interface && fields[3] == LINK_LOCAL_SCOPE && is_ready(fields[4]))
        .and_then(|fields| u128::from_str_radix(fields[0], 16).ok())
        .map(Ipv6Addr::from)
}

fn is_ready(flags: &str) -> bool {
    u8::from_str_radix(flags, 16).is_ok_and(|flags| flags & TENTATIVE == 0)
}
