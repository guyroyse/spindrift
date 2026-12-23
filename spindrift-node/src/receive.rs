use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::link::Link;
use crate::random::Random;
use crate::receiver::{Heard, Receiver};
use crate::timing::Every;

#[derive(Default)]
struct Tally {
    useful: u64,
    redundant: u64,
    rejected: u64,
    dropped: u64,
    elsewhere: u64,
}

/// Listens until a file is rebuilt, writes it into `folder` named by its
/// SHA-256, and returns its path.
pub fn rebuild_into(folder: &Path, link: &impl Link, loss_percent: u8) -> io::Result<PathBuf> {
    let mut receiver = Receiver::with_loss(loss_percent);
    let mut random = Random::from_the_os();
    let mut tally = Tally::default();
    let mut report = Every::seconds(1);
    let mut buffer = [0; 512];
    loop {
        let length = link.receive(&mut buffer)?;
        match receiver.hear(&buffer[..length], random.percent()) {
            Heard::Rebuilt { key, file } => {
                tally.useful += 1;
                log(&receiver, &tally);
                return written(folder, &hex(&key.hash), &file);
            }
            heard => tally.count(heard),
        }
        if report.due() {
            log(&receiver, &tally);
        }
    }
}

impl Tally {
    fn count(&mut self, heard: Heard) {
        match heard {
            Heard::Useful => self.useful += 1,
            Heard::Redundant => self.redundant += 1,
            Heard::Rejected(reason) => {
                self.rejected += 1;
                println!("rejected a packet: {reason:?}");
            }
            Heard::Dropped => self.dropped += 1,
            Heard::Elsewhere => self.elsewhere += 1,
            Heard::Corrupt => println!("the rebuilt file failed its SHA-256 check; starting again"),
            Heard::Rebuilt { .. } => unreachable!("handled by the caller"),
        }
    }
}

fn log(receiver: &Receiver, tally: &Tally) {
    let progress = match receiver.progress() {
        Some((rank, pieces)) => format!("{rank}/{pieces} pieces"),
        None => "waiting for a first packet".to_string(),
    };
    println!(
        "{progress}  useful {}  redundant {}  rejected {}  dropped {}  other files {}",
        tally.useful, tally.redundant, tally.rejected, tally.dropped, tally.elsewhere
    );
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
