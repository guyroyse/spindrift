//! The node's one loop: wait for a packet until the next send is due, hear
//! it, then send if it's time. One thread does both, so the node's state
//! needs no locks.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::link::Link;
use crate::node::{Heard, Node};
use crate::random::Random;
use crate::timing::{Every, Pace};

pub struct Settings {
    /// Packets sent per second.
    pub rate: u32,
    /// Where to write the file once it's rebuilt. A seed has nowhere to write.
    pub folder: Option<PathBuf>,
}

/// What one sender's packets did for us.
#[derive(Default)]
struct Tally {
    useful: u64,
    redundant: u64,
    rejected: u64,
    dropped: u64,
    elsewhere: u64,
}

pub fn run<L: Link>(mut node: Node, link: &L, settings: &Settings) -> io::Result<()> {
    let mut random = Random::from_the_os();
    let mut pace = Pace::per_second(settings.rate);
    let mut report = Every::seconds(2);
    let mut tallies: BTreeMap<L::Peer, Tally> = BTreeMap::new();
    let mut sent: u64 = 0;
    let mut buffer = [0; 512];
    loop {
        if let Some((length, peer)) = link.receive(&mut buffer, pace.remaining())? {
            let heard = node.hear(&buffer[..length], random.percent());
            tallies.entry(peer).or_default().count(&heard);
            act_on(heard, settings.folder.as_deref())?;
        }
        if pace.remaining().is_zero() {
            if let Some(packet) = node.next_packet(&mut || random.next_u128()) {
                link.send(&packet.encode())?;
                sent += 1;
            }
            pace.advance();
        }
        if report.due() {
            log(&node, sent, &tallies);
        }
    }
}

impl Tally {
    fn count(&mut self, heard: &Heard) {
        match heard {
            Heard::Useful | Heard::Rebuilt { .. } => self.useful += 1,
            Heard::Redundant => self.redundant += 1,
            Heard::Rejected(_) => self.rejected += 1,
            Heard::Dropped => self.dropped += 1,
            Heard::Elsewhere => self.elsewhere += 1,
            Heard::Corrupt => {}
        }
    }
}

fn act_on(heard: Heard, folder: Option<&Path>) -> io::Result<()> {
    match heard {
        Heard::Rebuilt { key, file } => match folder {
            Some(folder) => println!("rebuilt {}; still sending", written(folder, &hex(&key.hash), &file)?.display()),
            None => println!("rebuilt the file; still sending"),
        },
        Heard::Corrupt => println!("the rebuilt file failed its SHA-256 check; starting again"),
        Heard::Rejected(reason) => println!("rejected a packet: {reason:?}"),
        _ => {}
    }
    Ok(())
}

fn log<P: std::fmt::Display>(node: &Node, sent: u64, tallies: &BTreeMap<P, Tally>) {
    let progress = match node.progress() {
        Some((rank, pieces)) => format!("{rank}/{pieces} pieces"),
        None => "waiting for a first packet".to_string(),
    };
    println!("{progress}, sent {sent}");
    for (peer, tally) in tallies {
        println!(
            "  from {peer}: useful {}  redundant {}  rejected {}  dropped {}  other files {}",
            tally.useful, tally.redundant, tally.rejected, tally.dropped, tally.elsewhere
        );
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn written(folder: &Path, name: &str, file: &[u8]) -> io::Result<PathBuf> {
    fs::create_dir_all(folder)?;
    let path = folder.join(name);
    fs::write(&path, file)?;
    Ok(path)
}
