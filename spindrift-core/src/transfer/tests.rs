extern crate std;

use std::vec;
use std::vec::Vec;

use sha2::{Digest, Sha256};

use super::*;
use crate::layout::{Layout, MAX_FILE_LENGTH};
use crate::row::{MAX_PIECES, PIECE_SIZE, Row};

const A_SHORT_PIECE_LONG: usize = 100;
const THREE_FULL_PIECES_LONG: usize = 3 * PIECE_SIZE;
const THREE_PIECES_WITH_A_SHORT_LAST_ONE_LONG: usize = 3 * PIECE_SIZE - 1;
const THREE_BLOCKS_LONG: usize = 2 * MAX_PIECES * PIECE_SIZE + 1;
const PIECES_IN_THREE_BLOCKS: usize = 2 * MAX_PIECES + 1;
const PIECES_IN_THE_FIRST_AND_LAST_OF_THREE_BLOCKS: usize = 86 + 85;
const THE_BLOCK_PAST_THE_LAST_OF_THREE: usize = 3;

const A_HASH: [u8; 32] = [
    0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0A, 0x0B, 0x0C, 0x0D, 0x0E, 0x0F, 0x10,
    0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1A, 0x1B, 0x1C, 0x1D, 0x1E, 0x1F, 0x20,
];
const THE_FIRST_EIGHT_BYTES_OF_A_HASH: [u8; 8] = [0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08];
const AN_ID: [u8; 8] = [0xA5; 8];

const NO_ROWS: u128 = 0;
const EVERY_ROW: u128 = u128::MAX;
const PIECES_ZERO_AND_TWO: u128 = 0b101;
const PIECES_ONE_AND_TWO: u128 = 0b110;

const A_START_LANDING_ON_BLOCK_ZERO: u128 = 0;
const A_START_LANDING_ON_BLOCK_ONE: u128 = 7;
const A_START_LANDING_ON_BLOCK_TWO: u128 = 5;

const EVERY_BLOCK: u64 = u64::MAX;
const NO_BLOCKS: u64 = 0;
const BLOCK_ZERO: u64 = 0b001;
const BLOCK_ONE: u64 = 0b010;
const BLOCKS_ONE_AND_TWO: u64 = 0b110;
const BLOCKS_ZERO_AND_TWO: u64 = 0b101;
const EVERY_ONE_OF_THREE_BLOCKS: u64 = 0b111;
const EVERY_ONE_OF_THIRTY_SEVEN_BLOCKS: u64 = (1 << 37) - 1;
const ONLY_BITS_PAST_THREE_BLOCKS: u64 = !EVERY_ONE_OF_THREE_BLOCKS;

const A_SEED: u64 = 0x5EED_0003;
const RELAY_LIMIT: usize = 1_000;

mod key {
    use super::*;

    mod id {
        use super::*;

        #[test]
        fn it_is_the_first_eight_bytes_of_its_hash() {
            let key = Key {
                hash: A_HASH,
                length: THREE_FULL_PIECES_LONG,
            };

            let id = key.id();

            assert_eq!(id, THE_FIRST_EIGHT_BYTES_OF_A_HASH);
        }
    }
}

mod sending {
    use super::*;

    mod with_an_empty_file {
        use super::*;

        #[test]
        fn it_returns_none() {
            assert!(Transfer::sending(&[]).is_none());
        }
    }

    mod with_a_file_one_byte_over_the_maximum_length {
        use super::*;

        #[test]
        fn it_returns_none() {
            let file = a_file(MAX_FILE_LENGTH + 1);

            assert!(Transfer::sending(&file).is_none());
        }
    }

    mod with_a_file_of_the_maximum_length {
        use super::*;

        #[test]
        fn it_is_keyed_by_the_files_hash_and_length() {
            let file = a_file(MAX_FILE_LENGTH);

            let transfer = Transfer::sending(&file).unwrap();

            assert_eq!(transfer.key(), key_of(&file));
        }
    }

    mod with_a_one_piece_file {
        use super::*;

        #[test]
        fn it_is_keyed_by_the_files_hash_and_length() {
            let file = a_file(A_SHORT_PIECE_LONG);

            let transfer = Transfer::sending(&file).unwrap();

            assert_eq!(transfer.key(), key_of(&file));
        }

        #[test]
        fn it_has_one_piece() {
            let transfer = Transfer::sending(&a_file(A_SHORT_PIECE_LONG)).unwrap();

            assert_eq!(transfer.pieces(), 1);
        }

        #[test]
        fn it_is_complete() {
            let transfer = Transfer::sending(&a_file(A_SHORT_PIECE_LONG)).unwrap();

            assert!(transfer.is_complete());
        }

        #[test]
        fn it_rebuilds_the_file_without_the_padding() {
            let file = a_file(A_SHORT_PIECE_LONG);
            let transfer = Transfer::sending(&file).unwrap();

            let rebuilt = transfer.rebuild();

            assert_eq!(rebuilt, Ok(file));
        }
    }

    mod with_a_one_block_file_whose_last_piece_is_full {
        use super::*;

        #[test]
        fn it_rebuilds_the_file() {
            let file = a_file(THREE_FULL_PIECES_LONG);
            let transfer = Transfer::sending(&file).unwrap();

            let rebuilt = transfer.rebuild();

            assert_eq!(rebuilt, Ok(file));
        }
    }

    mod with_a_three_block_file {
        use super::*;

        #[test]
        fn it_has_every_piece_of_every_block() {
            let transfer = Transfer::sending(&a_file(THREE_BLOCKS_LONG)).unwrap();

            assert_eq!(transfer.pieces(), PIECES_IN_THREE_BLOCKS);
        }

        #[test]
        fn it_holds_a_row_for_every_piece() {
            let transfer = Transfer::sending(&a_file(THREE_BLOCKS_LONG)).unwrap();

            assert_eq!(transfer.rank(), PIECES_IN_THREE_BLOCKS);
        }

        #[test]
        fn it_rebuilds_the_file_in_order_without_the_padding() {
            let file = a_file(THREE_BLOCKS_LONG);
            let transfer = Transfer::sending(&file).unwrap();

            let rebuilt = transfer.rebuild();

            assert_eq!(rebuilt, Ok(file));
        }
    }
}

mod receiving {
    use super::*;

    mod with_a_zero_length_key {
        use super::*;

        #[test]
        fn it_returns_none() {
            assert!(
                Transfer::receiving(Key {
                    hash: A_HASH,
                    length: 0
                })
                .is_none()
            );
        }
    }

    mod with_a_key_one_byte_over_the_maximum_length {
        use super::*;

        #[test]
        fn it_returns_none() {
            let key = Key {
                hash: A_HASH,
                length: MAX_FILE_LENGTH + 1,
            };

            assert!(Transfer::receiving(key).is_none());
        }
    }

    mod with_a_key_of_the_maximum_length {
        use super::*;

        #[test]
        fn it_has_that_key() {
            let key = Key {
                hash: A_HASH,
                length: MAX_FILE_LENGTH,
            };

            let transfer = Transfer::receiving(key).unwrap();

            assert_eq!(transfer.key(), key);
        }
    }

    mod with_a_three_block_key {
        use super::*;

        #[test]
        fn it_has_that_key() {
            let key = Key {
                hash: A_HASH,
                length: THREE_BLOCKS_LONG,
            };

            let transfer = Transfer::receiving(key).unwrap();

            assert_eq!(transfer.key(), key);
        }

        #[test]
        fn it_has_every_piece_of_every_block() {
            let transfer = a_receiver_holding(&a_file(THREE_BLOCKS_LONG), &[]);

            assert_eq!(transfer.pieces(), PIECES_IN_THREE_BLOCKS);
        }

        #[test]
        fn it_holds_no_rows() {
            let transfer = a_receiver_holding(&a_file(THREE_BLOCKS_LONG), &[]);

            assert_eq!(transfer.rank(), 0);
        }

        #[test]
        fn it_is_not_complete() {
            let transfer = a_receiver_holding(&a_file(THREE_BLOCKS_LONG), &[]);

            assert!(!transfer.is_complete());
        }
    }
}

mod rank {
    use super::*;

    mod with_rows_in_the_first_and_last_of_three_blocks {
        use super::*;

        #[test]
        fn it_is_the_total_across_the_blocks() {
            let transfer = a_receiver_holding(&a_file(THREE_BLOCKS_LONG), &[0, 2]);

            assert_eq!(
                transfer.rank(),
                PIECES_IN_THE_FIRST_AND_LAST_OF_THREE_BLOCKS
            );
        }
    }
}

mod is_complete {
    use super::*;

    mod with_every_block_but_the_last_complete {
        use super::*;

        #[test]
        fn it_is_false() {
            let transfer = a_receiver_holding(&a_file(THREE_BLOCKS_LONG), &[0, 1]);

            assert!(!transfer.is_complete());
        }
    }

    mod with_every_block_but_the_first_complete {
        use super::*;

        #[test]
        fn it_is_false() {
            let transfer = a_receiver_holding(&a_file(THREE_BLOCKS_LONG), &[1, 2]);

            assert!(!transfer.is_complete());
        }
    }

    mod with_every_block_complete {
        use super::*;

        #[test]
        fn it_is_true() {
            let transfer = a_receiver_holding(&a_file(THREE_BLOCKS_LONG), &[0, 1, 2]);

            assert!(transfer.is_complete());
        }
    }
}

mod receive {
    use super::*;

    mod with_a_new_row {
        use super::*;

        #[test]
        fn it_returns_useful() {
            let file = a_file(THREE_FULL_PIECES_LONG);
            let mut transfer = a_receiver_holding(&file, &[]);

            let added = transfer.receive(&plain_packets_of(&file, 0)[0]);

            assert_eq!(added, Added::Useful);
        }
    }

    mod with_a_row_it_already_holds {
        use super::*;

        #[test]
        fn it_returns_redundant() {
            let file = a_file(THREE_FULL_PIECES_LONG);
            let mut transfer = a_receiver_holding(&file, &[0]);

            let added = transfer.receive(&plain_packets_of(&file, 0)[0]);

            assert_eq!(added, Added::Redundant);
        }
    }

    mod with_a_packet_for_another_id {
        use super::*;

        #[test]
        fn it_returns_out_of_range() {
            let file = a_file(THREE_FULL_PIECES_LONG);
            let mut transfer = a_receiver_holding(&file, &[]);
            let packet = Packet {
                id: AN_ID,
                ..plain_packets_of(&file, 0)[0]
            };

            let added = transfer.receive(&packet);

            assert_eq!(added, Added::OutOfRange);
        }

        #[test]
        fn it_holds_no_rows() {
            let file = a_file(THREE_FULL_PIECES_LONG);
            let mut transfer = a_receiver_holding(&file, &[]);
            let packet = Packet {
                id: AN_ID,
                ..plain_packets_of(&file, 0)[0]
            };

            transfer.receive(&packet);

            assert_eq!(transfer.rank(), 0);
        }
    }

    mod with_a_packet_for_another_length {
        use super::*;

        #[test]
        fn it_returns_out_of_range() {
            let file = a_file(THREE_FULL_PIECES_LONG);
            let mut transfer = a_receiver_holding(&file, &[]);
            let packet = Packet {
                layout: layout_of(THREE_PIECES_WITH_A_SHORT_LAST_ONE_LONG),
                ..plain_packets_of(&file, 0)[0]
            };

            let added = transfer.receive(&packet);

            assert_eq!(added, Added::OutOfRange);
        }
    }

    mod with_a_packet_for_the_block_past_the_last {
        use super::*;

        #[test]
        fn it_returns_out_of_range() {
            let file = a_file(THREE_BLOCKS_LONG);
            let mut transfer = a_receiver_holding(&file, &[]);
            let packet = Packet {
                block: THE_BLOCK_PAST_THE_LAST_OF_THREE,
                ..plain_packets_of(&file, 2)[0]
            };

            let added = transfer.receive(&packet);

            assert_eq!(added, Added::OutOfRange);
        }
    }

    mod with_a_packet_for_the_largest_block_number {
        use super::*;

        #[test]
        fn it_returns_out_of_range() {
            let file = a_file(THREE_BLOCKS_LONG);
            let mut transfer = a_receiver_holding(&file, &[]);
            let packet = Packet {
                block: usize::MAX,
                ..plain_packets_of(&file, 2)[0]
            };

            let added = transfer.receive(&packet);

            assert_eq!(added, Added::OutOfRange);
        }
    }
}

mod needed_blocks {
    use super::*;

    mod with_a_sending_transfer {
        use super::*;

        #[test]
        fn it_returns_zero() {
            let transfer = Transfer::sending(&a_file(THREE_BLOCKS_LONG)).unwrap();

            assert_eq!(transfer.needed_blocks(), NO_BLOCKS);
        }
    }

    mod with_every_one_of_three_blocks_received {
        use super::*;

        #[test]
        fn it_returns_zero() {
            let transfer = a_receiver_holding(&a_file(THREE_BLOCKS_LONG), &[0, 1, 2]);

            assert_eq!(transfer.needed_blocks(), NO_BLOCKS);
        }
    }

    mod with_only_the_first_of_three_blocks_incomplete {
        use super::*;

        #[test]
        fn it_sets_only_the_first_bit() {
            let transfer = a_receiver_holding(&a_file(THREE_BLOCKS_LONG), &[1, 2]);

            assert_eq!(transfer.needed_blocks(), BLOCK_ZERO);
        }
    }

    mod with_the_first_and_last_of_three_blocks_incomplete {
        use super::*;

        #[test]
        fn it_sets_their_bits() {
            let transfer = a_receiver_holding(&a_file(THREE_BLOCKS_LONG), &[1]);

            assert_eq!(transfer.needed_blocks(), BLOCKS_ZERO_AND_TWO);
        }
    }

    mod with_one_row_of_the_first_of_three_blocks {
        use super::*;

        #[test]
        fn it_still_needs_every_block() {
            let file = a_file(THREE_BLOCKS_LONG);
            let mut transfer = a_receiver_holding(&file, &[]);
            transfer.receive(&plain_packets_of(&file, 0)[0]);

            assert_eq!(transfer.needed_blocks(), EVERY_ONE_OF_THREE_BLOCKS);
        }
    }

    mod with_a_new_three_block_receiver {
        use super::*;

        #[test]
        fn it_sets_a_bit_for_every_block() {
            let transfer = a_receiver_holding(&a_file(THREE_BLOCKS_LONG), &[]);

            assert_eq!(transfer.needed_blocks(), EVERY_ONE_OF_THREE_BLOCKS);
        }
    }

    mod with_a_new_receiver_of_the_maximum_length {
        use super::*;

        #[test]
        fn it_sets_a_bit_for_every_one_of_its_thirty_seven_blocks() {
            let transfer = Transfer::receiving(Key {
                hash: A_HASH,
                length: MAX_FILE_LENGTH,
            })
            .unwrap();

            assert_eq!(transfer.needed_blocks(), EVERY_ONE_OF_THIRTY_SEVEN_BLOCKS);
        }
    }
}

mod next_packet {
    use super::*;

    mod without_any_rows {
        use super::*;

        #[test]
        fn it_returns_none() {
            let mut transfer = a_receiver_holding(&a_file(THREE_BLOCKS_LONG), &[]);

            let packet =
                transfer.next_packet(EVERY_BLOCK, &mut starting_at(A_START_LANDING_ON_BLOCK_ZERO));

            assert_eq!(packet, None);
        }
    }

    mod with_one_complete_block {
        use super::*;

        #[test]
        fn it_sends_every_packet_from_that_block() {
            let mut transfer = Transfer::sending(&a_file(THREE_FULL_PIECES_LONG)).unwrap();

            let blocks = blocks_sent(&mut transfer, A_START_LANDING_ON_BLOCK_ONE, 3);

            assert_eq!(blocks, vec![0, 0, 0]);
        }

        #[test]
        fn it_labels_the_packet_with_the_transfers_id_and_layout() {
            let file = a_file(THREE_FULL_PIECES_LONG);
            let mut transfer = Transfer::sending(&file).unwrap();

            let packet = transfer
                .next_packet(EVERY_BLOCK, &mut starting_at(A_START_LANDING_ON_BLOCK_ZERO))
                .unwrap();

            assert_eq!(
                (packet.id, packet.layout),
                (id_of(&file), layout_of(file.len()))
            );
        }

        #[test]
        fn it_sends_the_mix_the_random_choice_selects() {
            let file = a_file(THREE_FULL_PIECES_LONG);
            let mut transfer = Transfer::sending(&file).unwrap();

            let packet = transfer
                .next_packet(EVERY_BLOCK, &mut the_numbers(&[0, PIECES_ZERO_AND_TWO]))
                .unwrap();

            assert_eq!(packet.row, a_mix_of(&file, &[0, 2]));
        }

        #[test]
        fn it_mixes_every_row_when_the_choice_selects_none() {
            let file = a_file(THREE_FULL_PIECES_LONG);
            let mut transfer = Transfer::sending(&file).unwrap();

            let packet = transfer
                .next_packet(EVERY_BLOCK, &mut the_numbers(&[0, NO_ROWS]))
                .unwrap();

            assert_eq!(packet.row, a_mix_of(&file, &[0, 1, 2]));
        }

        #[test]
        fn it_takes_one_random_number_per_packet_after_the_first_calls_start() {
            let mut transfer = Transfer::sending(&a_file(THREE_FULL_PIECES_LONG)).unwrap();
            let mut calls = 0;
            let mut counting = || {
                calls += 1;
                EVERY_ROW
            };

            send(&mut transfer, &mut counting, 3);

            assert_eq!(calls, 4);
        }
    }

    mod with_one_row_of_a_block {
        use super::*;

        #[test]
        fn it_mixes_every_row_when_the_choice_selects_only_rows_it_lacks() {
            let file = a_file(THREE_FULL_PIECES_LONG);
            let mut transfer = a_receiver_holding(&file, &[]);
            transfer.receive(&plain_packets_of(&file, 0)[0]);

            let packet = transfer
                .next_packet(EVERY_BLOCK, &mut the_numbers(&[0, PIECES_ONE_AND_TWO]))
                .unwrap();

            assert_eq!(packet.row, a_mix_of(&file, &[0]));
        }
    }

    mod with_three_complete_blocks {
        use super::*;

        #[test]
        fn it_starts_at_the_random_number_modulo_the_block_count() {
            let mut transfer = Transfer::sending(&a_file(THREE_BLOCKS_LONG)).unwrap();

            let blocks = blocks_sent(&mut transfer, A_START_LANDING_ON_BLOCK_TWO, 1);

            assert_eq!(blocks, vec![2]);
        }

        #[test]
        fn it_takes_turns_wrapping_after_the_last_block() {
            let mut transfer = Transfer::sending(&a_file(THREE_BLOCKS_LONG)).unwrap();

            let blocks = blocks_sent(&mut transfer, A_START_LANDING_ON_BLOCK_ONE, 4);

            assert_eq!(blocks, vec![1, 2, 0, 1]);
        }
    }

    mod with_rows_in_the_first_and_last_of_three_blocks {
        use super::*;

        #[test]
        fn it_skips_the_middle_block() {
            let mut transfer = a_receiver_holding(&a_file(THREE_BLOCKS_LONG), &[0, 2]);

            let blocks = blocks_sent(&mut transfer, A_START_LANDING_ON_BLOCK_ZERO, 4);

            assert_eq!(blocks, vec![0, 2, 0, 2]);
        }

        #[test]
        fn it_moves_on_from_the_block_it_sent_when_the_start_lands_on_the_middle() {
            let mut transfer = a_receiver_holding(&a_file(THREE_BLOCKS_LONG), &[0, 2]);

            let blocks = blocks_sent(&mut transfer, A_START_LANDING_ON_BLOCK_ONE, 3);

            assert_eq!(blocks, vec![2, 0, 2]);
        }
    }

    mod with_no_blocks_wanted {
        use super::*;

        #[test]
        fn it_returns_none() {
            let mut transfer = Transfer::sending(&a_file(THREE_BLOCKS_LONG)).unwrap();

            let packet =
                transfer.next_packet(NO_BLOCKS, &mut starting_at(A_START_LANDING_ON_BLOCK_ZERO));

            assert_eq!(packet, None);
        }

        #[test]
        fn it_leaves_the_turn_where_it_was() {
            let mut transfer = Transfer::sending(&a_file(THREE_BLOCKS_LONG)).unwrap();
            let mut random = starting_at(A_START_LANDING_ON_BLOCK_ZERO);
            transfer.next_packet(EVERY_BLOCK, &mut random);
            transfer.next_packet(NO_BLOCKS, &mut random);

            let packet = transfer.next_packet(EVERY_BLOCK, &mut random).unwrap();

            assert_eq!(packet.block, 1);
        }
    }

    mod with_one_of_three_complete_blocks_wanted {
        use super::*;

        #[test]
        fn it_sends_every_packet_from_that_block() {
            let mut transfer = Transfer::sending(&a_file(THREE_BLOCKS_LONG)).unwrap();

            let blocks =
                blocks_sent_wanting(&mut transfer, A_START_LANDING_ON_BLOCK_ZERO, &[BLOCK_ONE; 3]);

            assert_eq!(blocks, vec![1, 1, 1]);
        }
    }

    mod with_the_first_and_last_of_three_complete_blocks_wanted {
        use super::*;

        #[test]
        fn it_skips_the_unwanted_middle_block() {
            let mut transfer = Transfer::sending(&a_file(THREE_BLOCKS_LONG)).unwrap();

            let blocks = blocks_sent_wanting(
                &mut transfer,
                A_START_LANDING_ON_BLOCK_ZERO,
                &[BLOCKS_ZERO_AND_TWO; 4],
            );

            assert_eq!(blocks, vec![0, 2, 0, 2]);
        }

        #[test]
        fn it_moves_on_from_the_block_it_sent_when_the_start_lands_on_the_middle() {
            let mut transfer = Transfer::sending(&a_file(THREE_BLOCKS_LONG)).unwrap();

            let blocks = blocks_sent_wanting(
                &mut transfer,
                A_START_LANDING_ON_BLOCK_ONE,
                &[BLOCKS_ZERO_AND_TWO; 3],
            );

            assert_eq!(blocks, vec![2, 0, 2]);
        }
    }

    mod with_only_bits_past_the_last_of_three_blocks_wanted {
        use super::*;

        #[test]
        fn it_returns_none() {
            let mut transfer = Transfer::sending(&a_file(THREE_BLOCKS_LONG)).unwrap();

            let packet = transfer.next_packet(
                ONLY_BITS_PAST_THREE_BLOCKS,
                &mut starting_at(A_START_LANDING_ON_BLOCK_ZERO),
            );

            assert_eq!(packet, None);
        }
    }

    mod with_one_block_and_bits_past_the_last_of_three_blocks_wanted {
        use super::*;

        #[test]
        fn it_sends_every_packet_from_that_block() {
            let mut transfer = Transfer::sending(&a_file(THREE_BLOCKS_LONG)).unwrap();

            let blocks = blocks_sent_wanting(
                &mut transfer,
                A_START_LANDING_ON_BLOCK_ZERO,
                &[BLOCK_ONE | ONLY_BITS_PAST_THREE_BLOCKS; 3],
            );

            assert_eq!(blocks, vec![1, 1, 1]);
        }
    }

    mod with_only_a_wanted_block_that_holds_no_rows {
        use super::*;

        #[test]
        fn it_returns_none() {
            let mut transfer = a_receiver_holding(&a_file(THREE_BLOCKS_LONG), &[0, 2]);

            let packet =
                transfer.next_packet(BLOCK_ONE, &mut starting_at(A_START_LANDING_ON_BLOCK_ZERO));

            assert_eq!(packet, None);
        }

        #[test]
        fn it_takes_no_random_number_for_a_mix() {
            let mut transfer = a_receiver_holding(&a_file(THREE_BLOCKS_LONG), &[0, 2]);
            transfer.next_packet(EVERY_BLOCK, &mut starting_at(A_START_LANDING_ON_BLOCK_ZERO));
            let mut calls = 0;
            let mut counting = || {
                calls += 1;
                EVERY_ROW
            };

            transfer.next_packet(BLOCK_ONE, &mut counting);

            assert_eq!(calls, 0);
        }
    }

    mod with_the_wanted_blocks_changing_between_calls {
        use super::*;

        #[test]
        fn it_carries_the_turns_on_from_where_they_were() {
            let mut transfer = Transfer::sending(&a_file(THREE_BLOCKS_LONG)).unwrap();

            let blocks = blocks_sent_wanting(
                &mut transfer,
                A_START_LANDING_ON_BLOCK_ZERO,
                &[EVERY_BLOCK, BLOCKS_ONE_AND_TWO, EVERY_BLOCK, BLOCKS_ONE_AND_TWO],
            );

            assert_eq!(blocks, vec![0, 1, 2, 1]);
        }
    }
}

mod rebuild {
    use super::*;

    mod without_any_rows {
        use super::*;

        #[test]
        fn it_is_incomplete() {
            let transfer = a_receiver_holding(&a_file(THREE_BLOCKS_LONG), &[]);

            assert_eq!(transfer.rebuild(), Err(NotRebuilt::Incomplete));
        }
    }

    mod with_every_block_but_the_last_complete {
        use super::*;

        #[test]
        fn it_is_incomplete() {
            let transfer = a_receiver_holding(&a_file(THREE_BLOCKS_LONG), &[0, 1]);

            assert_eq!(transfer.rebuild(), Err(NotRebuilt::Incomplete));
        }
    }

    mod with_a_block_built_from_false_packets {
        use super::*;

        #[test]
        fn it_is_corrupt() {
            let file = a_file(THREE_FULL_PIECES_LONG);
            let mut transfer = a_receiver_holding(&file, &[]);
            receive_all(&mut transfer, &false_packets_of(&file));

            let rebuilt = transfer.rebuild();

            assert_eq!(rebuilt, Err(NotRebuilt::Corrupt));
        }
    }

    mod with_a_receiver_fed_by_a_sender {
        use super::*;

        #[test]
        fn it_rebuilds_the_senders_file() {
            let file = a_file(THREE_BLOCKS_LONG);

            let rebuilt = relayed(&file);

            assert_eq!(rebuilt, Ok(file));
        }
    }
}

fn a_file(length: usize) -> Vec<u8> {
    (0..length).map(|position| (position % 251) as u8).collect()
}

fn another_file(length: usize) -> Vec<u8> {
    (0..length)
        .map(|position| (position % 241 + 1) as u8)
        .collect()
}

fn hash_of(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}

fn id_of(file: &[u8]) -> [u8; 8] {
    hash_of(file)[..8].try_into().unwrap()
}

fn key_of(file: &[u8]) -> Key {
    Key {
        hash: hash_of(file),
        length: file.len(),
    }
}

fn layout_of(length: usize) -> Layout {
    Layout::for_length(length).unwrap()
}

fn plain_packets_of(file: &[u8], block: usize) -> Vec<Packet> {
    let layout = layout_of(file.len());
    let id = id_of(file);
    (0..layout.pieces_in(block).unwrap())
        .map(|piece| {
            let bytes = &file[layout.piece_bytes(block, piece).unwrap()];
            Packet {
                id,
                layout,
                block,
                row: Row::plain(piece, bytes),
            }
        })
        .collect()
}

/// Plain packets of a different file of the same length, labelled with this
/// file's id: a valid checksum on false data.
fn false_packets_of(file: &[u8]) -> Vec<Packet> {
    let id = id_of(file);
    plain_packets_of(&another_file(file.len()), 0)
        .into_iter()
        .map(|packet| Packet { id, ..packet })
        .collect()
}

fn a_mix_of(file: &[u8], pieces: &[usize]) -> Row {
    let packets = plain_packets_of(file, 0);
    let mut mix = Row::EMPTY;
    for piece in pieces {
        mix ^= &packets[*piece].row;
    }
    mix
}

fn receive_all(transfer: &mut Transfer, packets: &[Packet]) {
    for packet in packets {
        transfer.receive(packet);
    }
}

fn a_receiver_holding(file: &[u8], blocks: &[usize]) -> Transfer {
    let mut transfer = Transfer::receiving(key_of(file)).unwrap();
    for block in blocks {
        receive_all(&mut transfer, &plain_packets_of(file, *block));
    }
    transfer
}

fn send(transfer: &mut Transfer, random: &mut impl FnMut() -> u128, count: usize) -> Vec<Packet> {
    (0..count)
        .map(|_| transfer.next_packet(EVERY_BLOCK, random).unwrap())
        .collect()
}

fn blocks_sent(transfer: &mut Transfer, start: u128, count: usize) -> Vec<usize> {
    let packets = send(transfer, &mut starting_at(start), count);
    packets.iter().map(|packet| packet.block).collect()
}

fn blocks_sent_wanting(transfer: &mut Transfer, start: u128, wanted: &[u64]) -> Vec<usize> {
    let mut random = starting_at(start);
    wanted
        .iter()
        .map(|&blocks| transfer.next_packet(blocks, &mut random).unwrap().block)
        .collect()
}

/// Gives the start, then chooses every row for each mix.
fn starting_at(start: u128) -> impl FnMut() -> u128 {
    let mut started = false;
    move || {
        let number = if started { EVERY_ROW } else { start };
        started = true;
        number
    }
}

/// Gives exactly these numbers, in order, and panics if asked for more.
fn the_numbers(numbers: &[u128]) -> impl FnMut() -> u128 + use<> {
    let numbers = numbers.to_vec();
    let mut next = 0;
    move || {
        next += 1;
        numbers[next - 1]
    }
}

fn relayed(file: &[u8]) -> Result<Vec<u8>, NotRebuilt> {
    let mut sender = Transfer::sending(file).unwrap();
    let mut receiver = Transfer::receiving(key_of(file)).unwrap();
    let mut random = Random::new(A_SEED);
    let mut next_number = || random.next_number();
    for _ in 0..RELAY_LIMIT {
        let packet = sender.next_packet(EVERY_BLOCK, &mut next_number).unwrap();
        receiver.receive(&packet);
    }
    receiver.rebuild()
}

/// SplitMix64: a tiny, seeded generator, so every run sends the same packets.
struct Random(u64);

impl Random {
    fn new(seed: u64) -> Random {
        Random(seed)
    }

    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut value = self.0;
        value = (value ^ (value >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        value = (value ^ (value >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        value ^ (value >> 31)
    }

    fn next_number(&mut self) -> u128 {
        (u128::from(self.next()) << 64) | u128::from(self.next())
    }
}
