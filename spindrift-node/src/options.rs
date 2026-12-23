use std::net::Ipv6Addr;
use std::path::PathBuf;

use clap::{Args, Parser, Subcommand};

/// A Spindrift node. Every node sends mixes of whatever it holds, finished
/// or not, so any node can help the others finish.
#[derive(Parser)]
#[command(name = "spindrift-node")]
pub struct Options {
    #[command(subcommand)]
    pub command: Command,

    #[command(flatten)]
    pub network: Network,

    #[command(flatten)]
    pub link: Simulation,
}

#[derive(Subcommand)]
pub enum Command {
    /// Starts holding a whole file and streams it forever.
    Seed { file: PathBuf },

    /// Starts empty, follows the first file it hears, writes it into a folder
    /// once it's rebuilt, and keeps sending.
    Join { folder: PathBuf },
}

#[derive(Args)]
pub struct Network {
    /// IPv6 multicast group. ff02:: groups are link-local: one hop, never routed.
    #[arg(long, global = true, default_value = "ff02::5d")]
    pub group: Ipv6Addr,

    #[arg(long, global = true, default_value_t = 4656)]
    pub port: u16,

    /// Network interface to join the group on.
    #[arg(long, global = true, default_value = "eth0")]
    pub interface: String,
}

#[derive(Args)]
pub struct Simulation {
    /// Packets sent per second.
    #[arg(long, global = true, default_value_t = 100, value_parser = clap::value_parser!(u32).range(1..))]
    pub rate: u32,

    /// Percent of received packets to throw away, to simulate a lossy link.
    #[arg(long, global = true, default_value_t = 0, value_parser = clap::value_parser!(u8).range(0..100))]
    pub loss: u8,
}
