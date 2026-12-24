//! Cuts a file into packets, loses some of them on the way, and rebuilds the
//! file from whatever arrives.
//!
//!     cargo run --release --example rebuild -- <file> [--loss PERCENT] [--seed NUMBER]

use std::hash::{BuildHasher, RandomState};
use std::process::ExitCode;
use std::{env, fs};

use spindrift_core::block::Added;
use spindrift_core::packet::Packet;
use spindrift_core::row::PIECE_SIZE;
use spindrift_core::transfer::Transfer;

struct Options {
    path: String,
    loss_percent: u64,
    seed: u64,
}

#[derive(Default)]
struct Counts {
    sent: usize,
    lost: usize,
    useful: usize,
    redundant: usize,
}

/// Enough for a 1 MiB file at 95% loss; past this something is broken.
const PACKET_LIMIT: usize = 200_000;

fn main() -> ExitCode {
    let Some(options) = options_from(env::args().skip(1).collect()) else {
        eprintln!("usage: rebuild <file> [--loss PERCENT] [--seed NUMBER]");
        return ExitCode::FAILURE;
    };
    let file = match fs::read(&options.path) {
        Ok(file) => file,
        Err(error) => {
            eprintln!("can't read {}: {error}", options.path);
            return ExitCode::FAILURE;
        }
    };
    let Some(mut sender) = Transfer::sending(&file) else {
        eprintln!("{} is {} bytes; files must be 1 byte to 1 MiB", options.path, file.len());
        return ExitCode::FAILURE;
    };

    let mut random = Random(options.seed);
    let (receiver, counts) = streamed(&mut sender, options.loss_percent, &mut random);
    report(&file, &sender, receiver, &counts, &options)
}

/// Sends packets until the receiver is complete. Each packet goes through the
/// real wire format. The receiver starts from the sender's key, as a node
/// does once it has heard an announce.
fn streamed(sender: &mut Transfer, loss_percent: u64, random: &mut Random) -> (Option<Transfer>, Counts) {
    let mut receiver: Option<Transfer> = None;
    let mut counts = Counts::default();
    while !receiver.as_ref().is_some_and(Transfer::is_complete) && counts.sent < PACKET_LIMIT {
        let bytes = sender.next_packet(u64::MAX, &mut || random.next_u128()).expect("the sender holds every piece").encode();
        counts.sent += 1;
        if random.next_u64() % 100 < loss_percent {
            counts.lost += 1;
            continue;
        }
        let packet = Packet::decode(&bytes).expect("our own packets decode");
        let receiver = receiver.get_or_insert_with(|| Transfer::receiving(sender.key()).expect("a valid key"));
        match receiver.receive(&packet) {
            Added::Useful => counts.useful += 1,
            Added::Redundant => counts.redundant += 1,
            Added::OutOfRange => unreachable!("our own packets are in range"),
        }
    }
    (receiver, counts)
}

fn report(file: &[u8], sender: &Transfer, receiver: Option<Transfer>, counts: &Counts, options: &Options) -> ExitCode {
    let pieces = sender.pieces();
    let received = counts.useful + counts.redundant;
    println!("file       {} ({} bytes, {} pieces of {} bytes)", options.path, file.len(), pieces, PIECE_SIZE);
    println!("seed       {}", options.seed);
    println!("sent       {} packets", counts.sent);
    println!("lost       {} ({}%)", counts.lost, percent(counts.lost, counts.sent));
    println!("received   {} ({} useful, {} redundant)", received, counts.useful, counts.redundant);
    println!("overhead   {:.1}% more packets received than pieces", 100.0 * received as f64 / pieces as f64 - 100.0);

    let rebuilt = receiver.map(|receiver| receiver.rebuild());
    match rebuilt {
        Some(Ok(bytes)) if bytes == file => {
            println!("rebuilt    yes: SHA-256 matches, and the bytes equal the original");
            ExitCode::SUCCESS
        }
        Some(Ok(_)) => {
            println!("rebuilt    NO: the SHA-256 matched but the bytes differ");
            ExitCode::FAILURE
        }
        Some(Err(not_rebuilt)) => {
            println!("rebuilt    no: {not_rebuilt:?} after {} packets", counts.sent);
            ExitCode::FAILURE
        }
        None => {
            println!("rebuilt    no: every packet was lost");
            ExitCode::FAILURE
        }
    }
}

fn options_from(args: Vec<String>) -> Option<Options> {
    let mut options = Options { path: String::new(), loss_percent: 0, seed: seed_from_the_os() };
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--loss" => options.loss_percent = args.next()?.parse().ok().filter(|loss| *loss < 100)?,
            "--seed" => options.seed = args.next()?.parse().ok()?,
            _ if options.path.is_empty() => options.path = arg,
            _ => return None,
        }
    }
    (!options.path.is_empty()).then_some(options)
}

/// The standard library seeds `RandomState` from the operating system, so it
/// gives a fresh random number with no extra dependency.
fn seed_from_the_os() -> u64 {
    RandomState::new().hash_one(0)
}

fn percent(part: usize, whole: usize) -> usize {
    if whole == 0 { 0 } else { 100 * part / whole }
}

/// SplitMix64: small and seeded, so a run can be repeated with --seed.
struct Random(u64);

impl Random {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn next_u128(&mut self) -> u128 {
        (u128::from(self.next_u64()) << 64) | u128::from(self.next_u64())
    }
}
