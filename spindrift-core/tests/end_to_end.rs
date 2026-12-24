//! Whole transfers through the public API: a sender's packets are encoded,
//! damaged on the way, decoded, and fed to receivers that know the file's key,
//! as a node does once it has heard an announce.

use spindrift_core::block::Added;
use spindrift_core::packet::{PACKET_SIZE, Packet, Rejected};
use spindrift_core::row::{MAX_PIECES, PIECE_SIZE};
use spindrift_core::transfer::{Key, NotRebuilt, Transfer};

const ONE_PIECE: usize = 100;
const ONE_BLOCK: usize = MAX_PIECES * PIECE_SIZE;
const ONE_BYTE_OVER_ONE_BLOCK: usize = ONE_BLOCK + 1;
const SEVERAL_BLOCKS: usize = 250_000;
const MAX_LENGTH: usize = 1 << 20;

const NO_LOSS: Link = Link { loss_percent: 0, duplicate_percent: 0, damage_percent: 0 };
const A_LOSSY_LINK: Link = Link { loss_percent: 50, duplicate_percent: 20, damage_percent: 0 };
const A_NOISY_LINK: Link = Link { loss_percent: 0, duplicate_percent: 0, damage_percent: 25 };

const EVERY_BLOCK: u64 = u64::MAX;

const A_SEED: u64 = 0x5EED_E2E0_0001;
const ANOTHER_SEED: u64 = 0x5EED_E2E0_0002;

mod a_one_piece_file {
    use super::*;

    #[test]
    fn it_rebuilds_over_a_lossy_link() {
        assert_eq!(rebuilt_over(A_LOSSY_LINK, ONE_PIECE), Ok(a_file(ONE_PIECE)));
    }
}

mod a_file_of_exactly_one_block {
    use super::*;

    #[test]
    fn it_rebuilds_over_a_lossy_link() {
        assert_eq!(rebuilt_over(A_LOSSY_LINK, ONE_BLOCK), Ok(a_file(ONE_BLOCK)));
    }
}

mod a_file_one_byte_over_one_block {
    use super::*;

    #[test]
    fn it_rebuilds_over_a_lossy_link() {
        let rebuilt = rebuilt_over(A_LOSSY_LINK, ONE_BYTE_OVER_ONE_BLOCK);

        assert_eq!(rebuilt, Ok(a_file(ONE_BYTE_OVER_ONE_BLOCK)));
    }
}

mod a_file_of_several_blocks {
    use super::*;

    #[test]
    fn it_rebuilds_over_a_lossy_link() {
        assert_eq!(rebuilt_over(A_LOSSY_LINK, SEVERAL_BLOCKS), Ok(a_file(SEVERAL_BLOCKS)));
    }
}

mod a_file_of_the_maximum_length {
    use super::*;

    #[test]
    fn it_rebuilds_over_a_lossy_link() {
        assert_eq!(rebuilt_over(A_LOSSY_LINK, MAX_LENGTH), Ok(a_file(MAX_LENGTH)));
    }
}

mod a_receiver {
    use super::*;

    mod with_a_noisy_link {
        use super::*;

        #[test]
        fn it_rejects_every_damaged_packet_by_its_checksum() {
            let tally = streamed_over(A_NOISY_LINK, SEVERAL_BLOCKS).tally;

            assert_eq!(tally.bad_checksums, tally.damaged);
        }

        #[test]
        fn it_still_rebuilds_the_file() {
            assert_eq!(rebuilt_over(A_NOISY_LINK, SEVERAL_BLOCKS), Ok(a_file(SEVERAL_BLOCKS)));
        }
    }

    mod with_a_forged_packet_first {
        use super::*;

        #[test]
        fn it_finds_the_file_corrupt() {
            let receiver = streamed_after_a_forgery(ONE_BLOCK);

            assert_eq!(receiver.rebuild(), Err(NotRebuilt::Corrupt));
        }

        #[test]
        fn it_rebuilds_the_file_after_starting_again() {
            let receiver = streamed_after_a_forgery(ONE_BLOCK);

            let restarted = restarted_and_streamed(&receiver, ONE_BLOCK);

            assert_eq!(restarted.rebuild(), Ok(a_file(ONE_BLOCK)));
        }
    }
}

mod two_receivers_cut_off_from_the_sender {
    use super::*;

    mod when_together_they_heard_enough {
        use super::*;

        #[test]
        fn they_both_rebuild_the_file_from_each_other() {
            let (first, second) = exchanged(receivers_that_heard_different_packets(SEVERAL_BLOCKS));

            assert_eq!((first.rebuild(), second.rebuild()), (Ok(a_file(SEVERAL_BLOCKS)), Ok(a_file(SEVERAL_BLOCKS))));
        }
    }

    mod when_they_heard_the_same_packets {
        use super::*;

        #[test]
        fn neither_one_finishes() {
            let (first, second) = exchanged(receivers_that_heard_the_same_packets(SEVERAL_BLOCKS));

            assert_eq!((first.is_complete(), second.is_complete()), (false, false));
        }
    }
}

// The link between nodes: some packets are lost, some arrive twice, and some
// arrive with a byte flipped.

#[derive(Copy, Clone)]
struct Link {
    loss_percent: u64,
    duplicate_percent: u64,
    damage_percent: u64,
}

#[derive(Default)]
struct Tally {
    useful: usize,
    redundant: usize,
    bad_checksums: usize,
    damaged: usize,
}

struct Streamed {
    receiver: Transfer,
    tally: Tally,
}

/// Enough packets for any file here, so a broken transfer fails instead of
/// running forever.
const PACKET_LIMIT: usize = 100_000;
const BATCH: usize = 64;

fn rebuilt_over(link: Link, length: usize) -> Result<Vec<u8>, NotRebuilt> {
    streamed_over(link, length).receiver.rebuild()
}

fn streamed_over(link: Link, length: usize) -> Streamed {
    let mut sender = a_sender(length);
    let mut random = Random::seeded(A_SEED);
    let mut receiver = None;
    let mut tally = Tally::default();
    stream(&mut sender, &mut receiver, link, &mut random, &mut tally, |receiver| receiver.is_complete());
    Streamed { receiver: receiver.expect("the receiver heard a packet"), tally }
}

/// Sends batches of packets over the link until `done` says the receiver has
/// what it needs. Within a batch, packets are lost, duplicated, damaged and
/// shuffled. The receiver is made from the sender's key when the first packet
/// decodes.
fn stream(
    sender: &mut Transfer,
    receiver: &mut Option<Transfer>,
    link: Link,
    random: &mut Random,
    tally: &mut Tally,
    done: impl Fn(&Transfer) -> bool,
) {
    let mut sent = 0;
    while !receiver.as_ref().is_some_and(&done) {
        assert!(sent < PACKET_LIMIT, "the receiver never finished");
        for bytes in carried(link, batch_from(sender, random), random, tally) {
            deliver(&bytes, sender.key(), receiver, tally);
        }
        sent += BATCH;
    }
}

fn batch_from(sender: &mut Transfer, random: &mut Random) -> Vec<[u8; PACKET_SIZE]> {
    (0..BATCH)
        .map(|_| sender.next_packet(EVERY_BLOCK, &mut || random.next_u128()).expect("the sender holds rows").encode())
        .collect()
}

fn carried(
    link: Link,
    batch: Vec<[u8; PACKET_SIZE]>,
    random: &mut Random,
    tally: &mut Tally,
) -> Vec<[u8; PACKET_SIZE]> {
    let mut carried = Vec::new();
    for original in &batch {
        let mut bytes = *original;
        if random.percent() < link.loss_percent {
            continue;
        }
        if random.percent() < link.damage_percent {
            bytes[random.below(PACKET_SIZE)] ^= 1 << random.below(8);
        }
        let copies = if random.percent() < link.duplicate_percent { 2 } else { 1 };
        if bytes != *original {
            tally.damaged += copies;
        }
        carried.extend(core::iter::repeat_n(bytes, copies));
    }
    random.shuffle(&mut carried);
    carried
}

/// Hands a packet to the receiver, making the receiver for the key if this is
/// the first packet it decodes.
fn deliver(bytes: &[u8], key: Key, receiver: &mut Option<Transfer>, tally: &mut Tally) {
    if let Some(packet) = decoded(bytes, tally) {
        let receiver = receiver.get_or_insert_with(|| Transfer::receiving(key).expect("a valid key"));
        count(receiver.receive(&packet), tally);
    }
}

fn decoded(bytes: &[u8], tally: &mut Tally) -> Option<Packet> {
    match Packet::decode(bytes) {
        Ok(packet) => Some(packet),
        Err(Rejected::BadChecksum) => {
            tally.bad_checksums += 1;
            None
        }
        Err(rejected) => panic!("a packet from our own sender was rejected: {rejected:?}"),
    }
}

fn count(added: Added, tally: &mut Tally) {
    match added {
        Added::Useful => tally.useful += 1,
        Added::Redundant => tally.redundant += 1,
        Added::OutOfRange => panic!("a packet from our own sender was out of range"),
    }
}

// Forgery: a packet with false data but a valid checksum.

fn streamed_after_a_forgery(length: usize) -> Transfer {
    let mut sender = a_sender(length);
    let mut random = Random::seeded(A_SEED);
    let mut forged = sender.next_packet(EVERY_BLOCK, &mut || random.next_u128()).expect("the sender holds rows");
    forged.row.data[0] ^= 0xFF;
    let mut receiver = None;
    let mut tally = Tally::default();
    deliver(&forged.encode(), sender.key(), &mut receiver, &mut tally);
    stream(&mut sender, &mut receiver, NO_LOSS, &mut random, &mut tally, |receiver| receiver.is_complete());
    receiver.expect("the receiver heard the forgery")
}

fn restarted_and_streamed(corrupt: &Transfer, length: usize) -> Transfer {
    let mut sender = a_sender(length);
    let mut random = Random::seeded(ANOTHER_SEED);
    let mut receiver = Transfer::receiving(corrupt.key());
    let mut tally = Tally::default();
    stream(&mut sender, &mut receiver, NO_LOSS, &mut random, &mut tally, |receiver| receiver.is_complete());
    receiver.expect("a valid key")
}

// Relaying: receivers that lost the sender finish from each other, but only
// if between them they heard enough.

fn receivers_that_heard_different_packets(length: usize) -> (Transfer, Transfer) {
    let mut sender = a_sender(length);
    let mut random = Random::seeded(A_SEED);
    let first = heard_most_of(&mut sender, &mut random, length);
    let second = heard_most_of(&mut sender, &mut random, length);
    (first, second)
}

fn receivers_that_heard_the_same_packets(length: usize) -> (Transfer, Transfer) {
    let first = heard_most_of(&mut a_sender(length), &mut Random::seeded(A_SEED), length);
    let second = heard_most_of(&mut a_sender(length), &mut Random::seeded(A_SEED), length);
    (first, second)
}

/// Streams until the receiver holds about two thirds of the pieces, then the
/// sender goes away.
fn heard_most_of(sender: &mut Transfer, random: &mut Random, length: usize) -> Transfer {
    let enough = length.div_ceil(PIECE_SIZE) * 2 / 3;
    let mut receiver = None;
    let mut tally = Tally::default();
    stream(sender, &mut receiver, A_LOSSY_LINK, random, &mut tally, |receiver| receiver.rank() >= enough);
    receiver.expect("the receiver heard a packet")
}

/// The two receivers send to each other, a batch at a time each way, until
/// both finish or neither learns anything more.
fn exchanged((mut first, mut second): (Transfer, Transfer)) -> (Transfer, Transfer) {
    let mut random = Random::seeded(ANOTHER_SEED);
    let mut tally = Tally::default();
    loop {
        let before = (first.rank(), second.rank());
        relay(&mut first, &mut second, &mut random, &mut tally);
        relay(&mut second, &mut first, &mut random, &mut tally);
        let stuck = (first.rank(), second.rank()) == before;
        if stuck || (first.is_complete() && second.is_complete()) {
            return (first, second);
        }
    }
}

fn relay(from: &mut Transfer, to: &mut Transfer, random: &mut Random, tally: &mut Tally) {
    for bytes in carried(A_LOSSY_LINK, batch_from(from, random), random, tally) {
        if let Some(packet) = decoded(&bytes, tally) {
            count(to.receive(&packet), tally);
        }
    }
}

// Files and randomness.

fn a_sender(length: usize) -> Transfer {
    Transfer::sending(&a_file(length)).expect("a valid length")
}

fn a_file(length: usize) -> Vec<u8> {
    (0..length).map(|position| (position * 7 % 251) as u8).collect()
}

/// SplitMix64: small, seeded, and good enough to stand in for a real source.
struct Random(u64);

impl Random {
    fn seeded(seed: u64) -> Random {
        Random(seed)
    }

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

    fn below(&mut self, limit: usize) -> usize {
        (self.next_u64() % limit as u64) as usize
    }

    fn percent(&mut self) -> u64 {
        self.next_u64() % 100
    }

    fn shuffle<T>(&mut self, items: &mut [T]) {
        for index in (1..items.len()).rev() {
            items.swap(index, self.below(index + 1));
        }
    }
}
