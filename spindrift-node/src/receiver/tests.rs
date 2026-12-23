use spindrift_core::packet::{PACKET_SIZE, Packet, Rejected};
use spindrift_core::row::PIECE_SIZE;
use spindrift_core::transfer::{Key, Transfer};

use super::*;

type Datagram = [u8; PACKET_SIZE];

const ONE_PIECE_LONG: usize = 100;
const THREE_PIECES_LONG: usize = 3 * PIECE_SIZE;

const PIECE_ZERO: u128 = 0b001;
const PIECE_ONE: u128 = 0b010;
const PIECE_TWO: u128 = 0b100;

const NO_LOSS: u8 = 0;
const A_LOSS: u8 = 30;
const A_ROLL_JUST_BELOW_THE_LOSS: u8 = 29;
const A_ROLL_AT_THE_LOSS: u8 = 30;
const THE_LOWEST_ROLL: u8 = 0;
const A_ROLL: u8 = 50;

const AN_EMPTY_DATAGRAM: &[u8] = &[];
const A_BYTE_INSIDE_THE_PIECE: usize = 100;
const ANOTHER_HASH: [u8; 32] = [0xA5; 32];

mod with_loss {
    use super::*;

    mod before_hearing_anything {
        use super::*;

        #[test]
        fn it_has_no_progress() {
            let receiver = Receiver::with_loss(NO_LOSS);

            assert_eq!(receiver.progress(), None);
        }
    }
}

mod hear {
    use super::*;

    mod with_a_roll_just_below_the_loss {
        use super::*;

        #[test]
        fn it_drops_the_datagram() {
            let mut receiver = Receiver::with_loss(A_LOSS);

            let heard = receiver.hear(&a_datagram_of(&a_file(THREE_PIECES_LONG), PIECE_ZERO), A_ROLL_JUST_BELOW_THE_LOSS);

            assert_eq!(heard, Heard::Dropped);
        }

        #[test]
        fn it_drops_the_datagram_without_decoding_it() {
            let mut receiver = Receiver::with_loss(A_LOSS);

            let heard = receiver.hear(AN_EMPTY_DATAGRAM, A_ROLL_JUST_BELOW_THE_LOSS);

            assert_eq!(heard, Heard::Dropped);
        }

        #[test]
        fn it_does_not_follow_the_packets_transfer() {
            let mut receiver = Receiver::with_loss(A_LOSS);

            receiver.hear(&a_datagram_of(&a_file(THREE_PIECES_LONG), PIECE_ZERO), A_ROLL_JUST_BELOW_THE_LOSS);

            assert_eq!(receiver.progress(), None);
        }
    }

    mod with_a_roll_at_the_loss {
        use super::*;

        #[test]
        fn it_keeps_the_datagram() {
            let mut receiver = Receiver::with_loss(A_LOSS);

            let heard = receiver.hear(&a_datagram_of(&a_file(THREE_PIECES_LONG), PIECE_ZERO), A_ROLL_AT_THE_LOSS);

            assert_eq!(heard, Heard::Useful);
        }
    }

    mod with_no_loss {
        use super::*;

        #[test]
        fn it_keeps_the_datagram_at_the_lowest_roll() {
            let mut receiver = Receiver::with_loss(NO_LOSS);

            let heard = receiver.hear(&a_datagram_of(&a_file(THREE_PIECES_LONG), PIECE_ZERO), THE_LOWEST_ROLL);

            assert_eq!(heard, Heard::Useful);
        }
    }

    mod with_a_datagram_of_the_wrong_size {
        use super::*;

        #[test]
        fn it_rejects_it_as_the_wrong_size() {
            let mut receiver = Receiver::with_loss(NO_LOSS);

            let heard = receiver.hear(AN_EMPTY_DATAGRAM, A_ROLL);

            assert_eq!(heard, Heard::Rejected(Rejected::WrongSize));
        }
    }

    /// Catches a receiver that reports one fixed reason instead of decode's.
    mod with_a_datagram_with_a_bad_checksum {
        use super::*;

        #[test]
        fn it_rejects_it_for_its_checksum() {
            let mut receiver = Receiver::with_loss(NO_LOSS);
            let mut datagram = a_datagram_of(&a_file(THREE_PIECES_LONG), PIECE_ZERO);
            datagram[A_BYTE_INSIDE_THE_PIECE] ^= 1;

            let heard = receiver.hear(&datagram, A_ROLL);

            assert_eq!(heard, Heard::Rejected(Rejected::BadChecksum));
        }
    }

    mod with_a_first_valid_packet {
        use super::*;

        #[test]
        fn it_is_useful() {
            let mut receiver = Receiver::with_loss(NO_LOSS);

            let heard = receiver.hear(&a_datagram_of(&a_file(THREE_PIECES_LONG), PIECE_ZERO), A_ROLL);

            assert_eq!(heard, Heard::Useful);
        }

        #[test]
        fn it_follows_the_packets_transfer() {
            let mut receiver = Receiver::with_loss(NO_LOSS);

            receiver.hear(&a_datagram_of(&a_file(THREE_PIECES_LONG), PIECE_ZERO), A_ROLL);

            assert_eq!(receiver.progress(), Some((1, 3)));
        }
    }

    mod with_a_packet_for_another_hash {
        use super::*;

        #[test]
        fn it_is_elsewhere() {
            let mut receiver = a_receiver_that_heard(&[a_datagram_of(&a_file(THREE_PIECES_LONG), PIECE_ZERO)]);

            let heard = receiver.hear(&a_packet_for_another_hash().encode(), A_ROLL);

            assert_eq!(heard, Heard::Elsewhere);
        }

        #[test]
        fn it_keeps_following_the_first_transfer() {
            let file = a_file(THREE_PIECES_LONG);
            let mut receiver = a_receiver_that_heard(&[a_datagram_of(&file, PIECE_ZERO), a_packet_for_another_hash().encode()]);

            let heard = receiver.hear(&a_datagram_of(&file, PIECE_ZERO), A_ROLL);

            assert_eq!(heard, Heard::Redundant);
        }
    }

    mod with_a_packet_for_another_length {
        use super::*;

        #[test]
        fn it_is_elsewhere() {
            let mut receiver = a_receiver_that_heard(&[a_datagram_of(&a_file(THREE_PIECES_LONG), PIECE_ZERO)]);

            let heard = receiver.hear(&a_packet_for_another_length().encode(), A_ROLL);

            assert_eq!(heard, Heard::Elsewhere);
        }

        #[test]
        fn it_keeps_following_the_first_transfer() {
            let file = a_file(THREE_PIECES_LONG);
            let mut receiver = a_receiver_that_heard(&[a_datagram_of(&file, PIECE_ZERO), a_packet_for_another_length().encode()]);

            let heard = receiver.hear(&a_datagram_of(&file, PIECE_ZERO), A_ROLL);

            assert_eq!(heard, Heard::Redundant);
        }
    }

    mod with_a_packet_holding_a_new_piece {
        use super::*;

        #[test]
        fn it_is_useful() {
            let file = a_file(THREE_PIECES_LONG);
            let mut receiver = a_receiver_that_heard(&[a_datagram_of(&file, PIECE_ZERO)]);

            let heard = receiver.hear(&a_datagram_of(&file, PIECE_ONE), A_ROLL);

            assert_eq!(heard, Heard::Useful);
        }
    }

    mod with_a_packet_holding_a_known_piece {
        use super::*;

        #[test]
        fn it_is_redundant() {
            let file = a_file(THREE_PIECES_LONG);
            let mut receiver = a_receiver_that_heard(&[a_datagram_of(&file, PIECE_ZERO)]);

            let heard = receiver.hear(&a_datagram_of(&file, PIECE_ZERO), A_ROLL);

            assert_eq!(heard, Heard::Redundant);
        }
    }

    mod with_a_packet_that_completes_the_transfer {
        use super::*;

        #[test]
        fn it_rebuilds_the_file() {
            let file = a_file(THREE_PIECES_LONG);
            let mut receiver = a_receiver_that_heard(&[a_datagram_of(&file, PIECE_ZERO), a_datagram_of(&file, PIECE_ONE)]);

            let heard = receiver.hear(&a_datagram_of(&file, PIECE_TWO), A_ROLL);

            assert_eq!(heard, Heard::Rebuilt { key: key_of(&file), file });
        }
    }

    /// Catches a receiver that checks for completion only on packets after
    /// the one that starts the transfer.
    mod with_a_first_packet_that_completes_the_transfer {
        use super::*;

        #[test]
        fn it_rebuilds_the_file() {
            let file = a_file(ONE_PIECE_LONG);
            let mut receiver = Receiver::with_loss(NO_LOSS);

            let heard = receiver.hear(&a_datagram_of(&file, PIECE_ZERO), A_ROLL);

            assert_eq!(heard, Heard::Rebuilt { key: key_of(&file), file });
        }
    }

    mod after_rebuilding {
        use super::*;

        #[test]
        fn it_finds_later_packets_for_the_file_redundant() {
            let file = a_file(ONE_PIECE_LONG);
            let mut receiver = a_receiver_that_heard(&[a_datagram_of(&file, PIECE_ZERO)]);

            let heard = receiver.hear(&a_datagram_of(&file, PIECE_ZERO), A_ROLL);

            assert_eq!(heard, Heard::Redundant);
        }

        #[test]
        fn it_keeps_its_progress_complete() {
            let file = a_file(THREE_PIECES_LONG);

            let receiver = a_receiver_that_heard(&[
                a_datagram_of(&file, PIECE_ZERO),
                a_datagram_of(&file, PIECE_ONE),
                a_datagram_of(&file, PIECE_TWO),
            ]);

            assert_eq!(receiver.progress(), Some((3, 3)));
        }
    }

    mod with_a_forged_packet_that_completes_the_transfer {
        use super::*;

        #[test]
        fn it_is_corrupt() {
            let mut receiver = Receiver::with_loss(NO_LOSS);

            let heard = receiver.hear(&a_forged_datagram_of(&a_file(ONE_PIECE_LONG)), A_ROLL);

            assert_eq!(heard, Heard::Corrupt);
        }

        #[test]
        fn it_stops_following_the_transfer() {
            let receiver = a_receiver_that_heard(&[a_forged_datagram_of(&a_file(ONE_PIECE_LONG))]);

            assert_eq!(receiver.progress(), None);
        }

        #[test]
        fn it_starts_afresh_on_the_next_packet_for_the_same_file() {
            let file = a_file(ONE_PIECE_LONG);
            let mut receiver = a_receiver_that_heard(&[a_forged_datagram_of(&file)]);

            let heard = receiver.hear(&a_datagram_of(&file, PIECE_ZERO), A_ROLL);

            assert_eq!(heard, Heard::Rebuilt { key: key_of(&file), file });
        }

        /// Catches a receiver that keeps the corrupt transfer's key and finds
        /// every other file elsewhere.
        #[test]
        fn it_follows_another_file_next() {
            let mut receiver = a_receiver_that_heard(&[a_forged_datagram_of(&a_file(ONE_PIECE_LONG))]);

            let heard = receiver.hear(&a_datagram_of(&another_file(THREE_PIECES_LONG), PIECE_ZERO), A_ROLL);

            assert_eq!(heard, Heard::Useful);
        }
    }
}

fn a_file(length: usize) -> Vec<u8> {
    (0..length).map(|index| (index % 251) as u8).collect()
}

fn another_file(length: usize) -> Vec<u8> {
    (0..length).map(|index| (index % 13) as u8 + 100).collect()
}

fn key_of(file: &[u8]) -> Key {
    Transfer::sending(file).unwrap().key()
}

/// The files here fit one block, so every mix comes from block zero and
/// `pieces` chooses which of its pieces the mix holds.
fn the_packet_of(file: &[u8], pieces: u128) -> Packet {
    let mut transfer = Transfer::sending(file).unwrap();
    transfer.next_packet(&mut || pieces).unwrap()
}

fn a_datagram_of(file: &[u8], pieces: u128) -> Datagram {
    the_packet_of(file, pieces).encode()
}

/// Carries a valid checksum, so only the SHA-256 check can catch it.
fn a_forged_datagram_of(file: &[u8]) -> Datagram {
    let mut packet = the_packet_of(file, PIECE_ZERO);
    packet.row.data[0] ^= 1;
    packet.encode()
}

/// Has the length of `a_file(THREE_PIECES_LONG)` but another hash.
fn a_packet_for_another_hash() -> Packet {
    Packet { hash: ANOTHER_HASH, ..the_packet_of(&a_file(THREE_PIECES_LONG), PIECE_ZERO) }
}

/// Has the hash of `a_file(THREE_PIECES_LONG)` but another length.
fn a_packet_for_another_length() -> Packet {
    let hash = key_of(&a_file(THREE_PIECES_LONG)).hash;
    Packet { hash, ..the_packet_of(&a_file(ONE_PIECE_LONG), PIECE_ZERO) }
}

fn a_receiver_that_heard(datagrams: &[Datagram]) -> Receiver {
    let mut receiver = Receiver::with_loss(NO_LOSS);
    for datagram in datagrams {
        receiver.hear(datagram, A_ROLL);
    }
    receiver
}
