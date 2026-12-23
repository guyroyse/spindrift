extern crate std;

use std::vec::Vec;

use super::*;
use crate::row::MAX_PIECES;

const TOP_BIT: u128 = 1 << 127;
const EVERY_BIT: u128 = u128::MAX;
const NO_BITS: u128 = 0;

const NONZERO_DATA: [u8; PIECE_SIZE] = [0xFF; PIECE_SIZE];

const A_SEED: u64 = 0x5EED_0001;
const ANOTHER_SEED: u64 = 0x5EED_0002;
const MIX_COUNT: usize = 600;
const RELAY_MIX_COUNT: usize = 40;
const RELAY_CHECK_COUNT: usize = 200;

mod new {
    use super::*;

    mod with_one_piece {
        use super::*;

        #[test]
        fn it_has_one_piece() {
            let block = Block::new(1);

            assert_eq!(block.pieces(), 1);
        }
    }

    mod with_three_pieces {
        use super::*;

        #[test]
        fn it_has_three_pieces() {
            let block = Block::new(3);

            assert_eq!(block.pieces(), 3);
        }
    }

    mod with_max_pieces {
        use super::*;

        #[test]
        fn it_has_max_pieces() {
            let block = Block::new(MAX_PIECES);

            assert_eq!(block.pieces(), MAX_PIECES);
        }
    }

    mod with_zero_pieces {
        use super::*;

        #[test]
        #[should_panic(expected = "pieces out of range")]
        fn it_panics() {
            Block::new(0);
        }
    }

    mod with_one_more_than_max_pieces {
        use super::*;

        #[test]
        #[should_panic(expected = "pieces out of range")]
        fn it_panics() {
            Block::new(MAX_PIECES + 1);
        }
    }

    mod with_far_more_than_max_pieces {
        use super::*;

        #[test]
        #[should_panic(expected = "pieces out of range")]
        fn it_panics() {
            Block::new(usize::MAX);
        }
    }
}

mod an_empty_block {
    use super::*;

    #[test]
    fn it_has_rank_zero() {
        let block = Block::new(3);

        assert_eq!(block.rank(), 0);
    }

    #[test]
    fn it_is_not_complete() {
        let block = Block::new(3);

        assert!(!block.is_complete());
    }

    #[test]
    fn it_is_not_complete_even_with_one_piece() {
        let block = Block::new(1);

        assert!(!block.is_complete());
    }

    #[test]
    fn it_has_no_pieces_to_read() {
        let block = Block::new(1);

        assert_eq!(block.piece(0), None);
    }

    #[test]
    fn it_makes_no_mix() {
        let block = Block::new(3);

        assert_eq!(block.mix(EVERY_BIT), None);
    }
}

mod add {
    use super::*;

    mod when_the_block_is_empty {
        use super::*;

        mod with_an_empty_row {
            use super::*;

            #[test]
            fn it_is_redundant() {
                let mut block = Block::new(3);

                let added = block.add(Row::EMPTY);

                assert_eq!(added, Added::Redundant);
            }

            #[test]
            fn it_is_redundant_even_with_nonzero_data() {
                let mut block = Block::new(3);

                let added = block.add(a_row_with_wrong_data(NO_BITS));

                assert_eq!(added, Added::Redundant);
            }

            #[test]
            fn it_leaves_the_rank_at_zero() {
                let mut block = Block::new(3);

                block.add(Row::EMPTY);

                assert_eq!(block.rank(), 0);
            }
        }

        mod with_a_plain_row {
            use super::*;

            #[test]
            fn it_is_useful() {
                let mut block = Block::new(3);

                let added = block.add(a_plain_row(1));

                assert_eq!(added, Added::Useful);
            }

            #[test]
            fn it_raises_the_rank_to_one() {
                let mut block = Block::new(3);

                block.add(a_plain_row(1));

                assert_eq!(block.rank(), 1);
            }

            #[test]
            fn it_holds_the_row_for_mixing() {
                let mut block = Block::new(3);

                block.add(a_plain_row(1));

                assert_eq!(block.mix(0b010), Some(a_plain_row(1)));
            }
        }

        mod with_a_mixed_row {
            use super::*;

            #[test]
            fn it_is_useful() {
                let mut block = Block::new(3);

                let added = block.add(a_mix(0b101));

                assert_eq!(added, Added::Useful);
            }
        }

        mod with_a_row_naming_the_last_piece {
            use super::*;

            #[test]
            fn it_is_useful() {
                let mut block = Block::new(3);

                let added = block.add(a_mix(0b100));

                assert_eq!(added, Added::Useful);
            }
        }

        mod with_a_row_naming_one_piece_past_the_last {
            use super::*;

            #[test]
            fn it_is_out_of_range() {
                let mut block = Block::new(3);

                let added = block.add(a_mix(0b1000));

                assert_eq!(added, Added::OutOfRange);
            }

            #[test]
            fn it_leaves_the_rank_at_zero() {
                let mut block = Block::new(3);

                block.add(a_mix(0b1000));

                assert_eq!(block.rank(), 0);
            }

            #[test]
            fn it_still_makes_no_mix() {
                let mut block = Block::new(3);

                block.add(a_mix(0b1000));

                assert_eq!(block.mix(EVERY_BIT), None);
            }
        }

        mod with_a_row_naming_pieces_in_range_and_one_past_the_last {
            use super::*;

            #[test]
            fn it_is_out_of_range() {
                let mut block = Block::new(3);

                let added = block.add(a_mix(0b1001));

                assert_eq!(added, Added::OutOfRange);
            }

            #[test]
            fn it_leaves_the_rank_at_zero() {
                let mut block = Block::new(3);

                block.add(a_mix(0b1001));

                assert_eq!(block.rank(), 0);
            }

            #[test]
            fn it_still_rebuilds_the_pieces_from_rows_in_range() {
                let mut block = Block::new(3);
                block.add(a_row_with_wrong_data(0b1001));

                add_all(&mut block, &[a_mix(0b001), a_mix(0b011), a_mix(0b111)]);

                assert_eq!(pieces_of(&block, 3), the_original_pieces(3));
            }
        }

        mod with_a_row_with_every_bit_set {
            use super::*;

            #[test]
            fn it_is_out_of_range() {
                let mut block = Block::new(3);

                let added = block.add(a_mix(EVERY_BIT));

                assert_eq!(added, Added::OutOfRange);
            }
        }

        mod with_one_piece_and_a_row_naming_the_second {
            use super::*;

            #[test]
            fn it_is_out_of_range() {
                let mut block = Block::new(1);

                let added = block.add(a_mix(0b10));

                assert_eq!(added, Added::OutOfRange);
            }

            #[test]
            fn it_leaves_the_block_incomplete() {
                let mut block = Block::new(1);

                block.add(a_mix(0b11));

                assert!(!block.is_complete());
            }
        }

        mod with_one_less_than_max_pieces_and_a_row_naming_bit_127 {
            use super::*;

            #[test]
            fn it_is_out_of_range() {
                let mut block = Block::new(MAX_PIECES - 1);

                let added = block.add(a_mix(TOP_BIT));

                assert_eq!(added, Added::OutOfRange);
            }
        }

        mod with_max_pieces_and_a_row_naming_bit_127 {
            use super::*;

            #[test]
            fn it_is_useful() {
                let mut block = Block::new(MAX_PIECES);

                let added = block.add(a_mix(TOP_BIT));

                assert_eq!(added, Added::Useful);
            }
        }

        mod with_max_pieces_and_a_row_with_every_bit_set {
            use super::*;

            #[test]
            fn it_is_useful() {
                let mut block = Block::new(MAX_PIECES);

                let added = block.add(a_mix(EVERY_BIT));

                assert_eq!(added, Added::Useful);
            }
        }
    }

    mod when_the_block_holds_one_row {
        use super::*;

        mod with_the_same_row_again {
            use super::*;

            #[test]
            fn it_is_redundant() {
                let mut block = a_block_holding(3, &[0b011]);

                let added = block.add(a_mix(0b011));

                assert_eq!(added, Added::Redundant);
            }

            #[test]
            fn it_leaves_the_rank_at_one() {
                let mut block = a_block_holding(3, &[0b011]);

                block.add(a_mix(0b011));

                assert_eq!(block.rank(), 1);
            }
        }

        mod with_an_independent_row {
            use super::*;

            #[test]
            fn it_is_useful() {
                let mut block = a_block_holding(3, &[0b011]);

                let added = block.add(a_mix(0b110));

                assert_eq!(added, Added::Useful);
            }

            #[test]
            fn it_raises_the_rank_to_two() {
                let mut block = a_block_holding(3, &[0b011]);

                block.add(a_mix(0b110));

                assert_eq!(block.rank(), 2);
            }
        }

        mod with_a_row_out_of_range {
            use super::*;

            #[test]
            fn it_is_out_of_range() {
                let mut block = a_block_holding(3, &[0b001]);

                let added = block.add(a_mix(0b1001));

                assert_eq!(added, Added::OutOfRange);
            }

            #[test]
            fn it_leaves_the_rank_at_one() {
                let mut block = a_block_holding(3, &[0b001]);

                block.add(a_mix(0b1001));

                assert_eq!(block.rank(), 1);
            }

            #[test]
            fn it_leaves_the_held_row_unchanged() {
                let mut block = a_block_holding(3, &[0b001]);

                block.add(a_row_with_wrong_data(0b1001));

                assert_eq!(block.mix(EVERY_BIT), Some(a_plain_row(0)));
            }
        }
    }

    mod when_the_block_holds_three_rows {
        use super::*;

        const THREE_MASKS: [u128; 3] = [0b00011, 0b00110, 0b01100];

        mod with_a_combination_of_two_of_them {
            use super::*;

            #[test]
            fn it_is_redundant() {
                let mut block = a_block_holding(5, &THREE_MASKS);

                let added = block.add(a_mix(0b00101));

                assert_eq!(added, Added::Redundant);
            }
        }

        mod with_a_combination_of_all_three {
            use super::*;

            #[test]
            fn it_is_redundant() {
                let mut block = a_block_holding(5, &THREE_MASKS);

                let added = block.add(a_mix(0b01001));

                assert_eq!(added, Added::Redundant);
            }

            #[test]
            fn it_leaves_the_rank_at_three() {
                let mut block = a_block_holding(5, &THREE_MASKS);

                block.add(a_mix(0b01001));

                assert_eq!(block.rank(), 3);
            }
        }

        mod with_a_row_that_shares_a_lowest_bit_but_is_independent {
            use super::*;

            #[test]
            fn it_is_useful() {
                let mut block = a_block_holding(5, &THREE_MASKS);

                let added = block.add(a_mix(0b00001));

                assert_eq!(added, Added::Useful);
            }
        }

        mod with_a_row_naming_a_new_piece {
            use super::*;

            #[test]
            fn it_is_useful() {
                let mut block = a_block_holding(5, &THREE_MASKS);

                let added = block.add(a_mix(0b10000));

                assert_eq!(added, Added::Useful);
            }

            #[test]
            fn it_raises_the_rank_to_four() {
                let mut block = a_block_holding(5, &THREE_MASKS);

                block.add(a_mix(0b10000));

                assert_eq!(block.rank(), 4);
            }
        }
    }

    mod when_the_row_completes_the_block {
        use super::*;

        const TWO_MIXED_MASKS: [u128; 2] = [0b111, 0b110];

        #[test]
        fn it_is_not_complete_one_row_short() {
            let block = a_block_holding(3, &TWO_MIXED_MASKS);

            assert!(!block.is_complete());
        }

        #[test]
        fn it_is_useful() {
            let mut block = a_block_holding(3, &TWO_MIXED_MASKS);

            let added = block.add(a_mix(0b100));

            assert_eq!(added, Added::Useful);
        }

        #[test]
        fn it_is_complete() {
            let mut block = a_block_holding(3, &TWO_MIXED_MASKS);

            block.add(a_mix(0b100));

            assert!(block.is_complete());
        }

        #[test]
        fn it_has_rank_equal_to_its_pieces() {
            let mut block = a_block_holding(3, &TWO_MIXED_MASKS);

            block.add(a_mix(0b100));

            assert_eq!(block.rank(), 3);
        }

        #[test]
        fn it_recovers_every_piece() {
            let mut block = a_block_holding(3, &TWO_MIXED_MASKS);

            block.add(a_mix(0b100));

            assert_eq!(pieces_of(&block, 3), the_original_pieces(3));
        }

        mod with_one_piece {
            use super::*;

            #[test]
            fn it_is_useful() {
                let mut block = Block::new(1);

                let added = block.add(a_plain_row(0));

                assert_eq!(added, Added::Useful);
            }

            #[test]
            fn it_recovers_the_piece() {
                let mut block = Block::new(1);

                block.add(a_plain_row(0));

                assert_eq!(pieces_of(&block, 1), the_original_pieces(1));
            }
        }

        mod with_max_pieces {
            use super::*;

            #[test]
            fn it_is_not_complete_one_row_short() {
                let block = a_block_holding_plain_rows(MAX_PIECES, MAX_PIECES - 1);

                assert!(!block.is_complete());
            }

            #[test]
            fn it_is_useful() {
                let mut block = a_block_holding_plain_rows(MAX_PIECES, MAX_PIECES - 1);

                let added = block.add(a_plain_row(MAX_PIECES - 1));

                assert_eq!(added, Added::Useful);
            }

            #[test]
            fn it_is_complete() {
                let mut block = a_block_holding_plain_rows(MAX_PIECES, MAX_PIECES - 1);

                block.add(a_plain_row(MAX_PIECES - 1));

                assert!(block.is_complete());
            }

            #[test]
            fn it_has_rank_equal_to_its_pieces() {
                let mut block = a_block_holding_plain_rows(MAX_PIECES, MAX_PIECES - 1);

                block.add(a_plain_row(MAX_PIECES - 1));

                assert_eq!(block.rank(), MAX_PIECES);
            }
        }
    }

    mod when_the_block_is_complete {
        use super::*;

        #[test]
        fn a_plain_row_is_redundant() {
            let mut block = a_complete_block(3);

            let added = block.add(a_plain_row(1));

            assert_eq!(added, Added::Redundant);
        }

        #[test]
        fn a_mixed_row_is_redundant() {
            let mut block = a_complete_block(3);

            let added = block.add(a_mix(0b111));

            assert_eq!(added, Added::Redundant);
        }

        #[test]
        fn an_empty_row_is_redundant() {
            let mut block = a_complete_block(3);

            let added = block.add(Row::EMPTY);

            assert_eq!(added, Added::Redundant);
        }

        #[test]
        fn a_row_with_bit_127_is_redundant_with_max_pieces() {
            let mut block = a_complete_block(MAX_PIECES);

            let added = block.add(a_mix(TOP_BIT));

            assert_eq!(added, Added::Redundant);
        }

        #[test]
        fn a_row_out_of_range_is_out_of_range() {
            let mut block = a_complete_block(3);

            let added = block.add(a_mix(0b1000));

            assert_eq!(added, Added::OutOfRange);
        }

        #[test]
        fn it_keeps_its_rank() {
            let mut block = a_complete_block(3);

            block.add(a_mix(0b111));

            assert_eq!(block.rank(), 3);
        }

        #[test]
        fn it_keeps_its_pieces_when_a_redundant_row_has_wrong_data() {
            let mut block = a_complete_block(3);

            block.add(a_row_with_wrong_data(0b001));

            assert_eq!(pieces_of(&block, 3), the_original_pieces(3));
        }
    }
}

mod piece {
    use super::*;

    mod when_the_block_is_not_complete {
        use super::*;

        #[test]
        fn it_hides_a_piece_whose_row_is_held() {
            let block = a_block_holding_plain_rows(3, 2);

            assert_eq!(block.piece(0), None);
        }

        #[test]
        fn it_hides_a_piece_whose_row_is_missing() {
            let block = a_block_holding_plain_rows(3, 2);

            assert_eq!(block.piece(2), None);
        }
    }

    mod when_the_block_is_complete {
        use super::*;

        #[test]
        fn it_reads_the_first_piece() {
            let block = a_complete_block(3);

            assert_eq!(block.piece(0), Some(&a_piece(0)));
        }

        #[test]
        fn it_reads_the_last_piece() {
            let block = a_complete_block(3);

            assert_eq!(block.piece(2), Some(&a_piece(2)));
        }

        #[test]
        fn it_reads_nothing_at_its_number_of_pieces() {
            let block = a_complete_block(3);

            assert_eq!(block.piece(3), None);
        }

        #[test]
        fn it_reads_nothing_one_past_its_number_of_pieces() {
            let block = a_complete_block(3);

            assert_eq!(block.piece(4), None);
        }

        #[test]
        fn it_reads_nothing_far_past_its_number_of_pieces() {
            let block = a_complete_block(3);

            assert_eq!(block.piece(usize::MAX), None);
        }
    }

    mod when_a_block_of_one_piece_is_complete {
        use super::*;

        #[test]
        fn it_reads_the_piece() {
            let block = a_complete_block(1);

            assert_eq!(block.piece(0), Some(&a_piece(0)));
        }

        #[test]
        fn it_reads_nothing_at_index_one() {
            let block = a_complete_block(1);

            assert_eq!(block.piece(1), None);
        }
    }

    mod when_a_block_of_max_pieces_is_complete {
        use super::*;

        #[test]
        fn it_reads_the_last_piece() {
            let block = a_complete_block(MAX_PIECES);

            assert_eq!(block.piece(MAX_PIECES - 1), Some(&a_piece(MAX_PIECES - 1)));
        }

        #[test]
        fn it_reads_nothing_at_max_pieces() {
            let block = a_complete_block(MAX_PIECES);

            assert_eq!(block.piece(MAX_PIECES), None);
        }
    }
}

mod mix {
    use super::*;

    mod when_the_block_is_empty {
        use super::*;

        #[test]
        fn it_makes_nothing_from_no_bits() {
            let block = Block::new(3);

            assert_eq!(block.mix(NO_BITS), None);
        }

        #[test]
        fn it_makes_nothing_from_every_bit() {
            let block = Block::new(3);

            assert_eq!(block.mix(EVERY_BIT), None);
        }
    }

    mod when_the_block_holds_one_row {
        use super::*;

        #[test]
        fn it_makes_nothing_from_no_bits() {
            let block = a_block_holding(3, &[0b011]);

            assert_eq!(block.mix(NO_BITS), None);
        }

        #[test]
        fn it_makes_nothing_from_a_bit_for_a_row_not_held() {
            let block = a_block_holding(3, &[0b011]);

            assert_eq!(block.mix(0b010), None);
        }

        #[test]
        fn it_makes_nothing_from_bits_past_the_last_piece() {
            let block = a_block_holding(3, &[0b011]);

            assert_eq!(block.mix(TOP_BIT | 0b1000), None);
        }

        #[test]
        fn it_gives_the_row_when_its_bit_is_chosen() {
            let block = a_block_holding(3, &[0b011]);

            assert_eq!(block.mix(0b001), Some(a_mix(0b011)));
        }

        #[test]
        fn it_gives_the_row_from_every_bit() {
            let block = a_block_holding(3, &[0b011]);

            assert_eq!(block.mix(EVERY_BIT), Some(a_mix(0b011)));
        }
    }

    mod when_the_block_holds_three_plain_rows {
        use super::*;

        #[test]
        fn it_gives_one_row_when_one_is_chosen() {
            let block = a_block_holding_plain_rows(5, 3);

            assert_eq!(block.mix(0b00010), Some(a_mix(0b00010)));
        }

        #[test]
        fn it_xors_two_rows_when_two_are_chosen() {
            let block = a_block_holding_plain_rows(5, 3);

            assert_eq!(block.mix(0b00101), Some(a_mix(0b00101)));
        }

        #[test]
        fn it_xors_all_three_when_all_are_chosen() {
            let block = a_block_holding_plain_rows(5, 3);

            assert_eq!(block.mix(0b00111), Some(a_mix(0b00111)));
        }

        #[test]
        fn it_ignores_bits_for_rows_not_held() {
            let block = a_block_holding_plain_rows(5, 3);

            assert_eq!(block.mix(0b11101), Some(a_mix(0b00101)));
        }

        #[test]
        fn it_ignores_bits_past_the_last_piece() {
            let block = a_block_holding_plain_rows(5, 3);

            assert_eq!(block.mix(TOP_BIT | 0b00101), Some(a_mix(0b00101)));
        }
    }

    mod when_the_block_holds_two_mixed_rows {
        use super::*;

        #[test]
        fn it_names_at_least_one_piece() {
            let block = a_block_holding(3, &[0b011, 0b110]);

            let mixed = block.mix(EVERY_BIT).unwrap();

            assert_ne!(mixed.mask, NO_BITS);
        }

        #[test]
        fn it_gives_a_combination_of_the_original_pieces() {
            let block = a_block_holding(3, &[0b011, 0b110]);

            let mixed = block.mix(EVERY_BIT).unwrap();

            assert_eq!(mixed.data, combination(mixed.mask));
        }
    }

    mod when_the_block_is_complete {
        use super::*;

        #[test]
        fn it_gives_a_plain_piece_when_one_bit_is_chosen() {
            let block = a_block_holding(3, &[0b111, 0b110, 0b100]);

            assert_eq!(block.mix(0b001), Some(a_plain_row(0)));
        }

        #[test]
        fn it_xors_the_chosen_pieces() {
            let block = a_complete_block(3);

            assert_eq!(block.mix(0b101), Some(a_mix(0b101)));
        }

        #[test]
        fn it_xors_every_piece_from_every_bit() {
            let block = a_complete_block(3);

            assert_eq!(block.mix(EVERY_BIT), Some(a_mix(0b111)));
        }

        #[test]
        fn it_xors_every_piece_from_every_bit_with_max_pieces() {
            let block = a_complete_block(MAX_PIECES);

            assert_eq!(block.mix(EVERY_BIT), Some(a_mix(EVERY_BIT)));
        }

        #[test]
        fn it_gives_the_last_piece_from_bit_127_with_max_pieces() {
            let block = a_complete_block(MAX_PIECES);

            assert_eq!(block.mix(TOP_BIT), Some(a_plain_row(MAX_PIECES - 1)));
        }
    }
}

mod rebuilding_from_a_source_block {
    use super::*;

    mod with_one_piece {
        use super::*;

        #[test]
        fn it_recovers_the_piece_from_mixes_in_order() {
            assert_eq!(rebuilt(1, in_order), the_original_pieces(1));
        }

        #[test]
        fn it_recovers_the_piece_from_shuffled_mixes() {
            assert_eq!(rebuilt(1, shuffled), the_original_pieces(1));
        }

        #[test]
        fn it_recovers_the_piece_from_duplicated_mixes() {
            assert_eq!(rebuilt(1, duplicated), the_original_pieces(1));
        }

        #[test]
        fn it_recovers_the_piece_with_some_mixes_dropped() {
            assert_eq!(rebuilt(1, with_some_dropped), the_original_pieces(1));
        }
    }

    mod with_three_pieces {
        use super::*;

        #[test]
        fn it_recovers_every_piece_from_mixes_in_order() {
            assert_eq!(rebuilt(3, in_order), the_original_pieces(3));
        }

        #[test]
        fn it_recovers_every_piece_from_shuffled_mixes() {
            assert_eq!(rebuilt(3, shuffled), the_original_pieces(3));
        }

        #[test]
        fn it_recovers_every_piece_from_duplicated_mixes() {
            assert_eq!(rebuilt(3, duplicated), the_original_pieces(3));
        }

        #[test]
        fn it_recovers_every_piece_with_some_mixes_dropped() {
            assert_eq!(rebuilt(3, with_some_dropped), the_original_pieces(3));
        }
    }

    mod with_max_pieces {
        use super::*;

        #[test]
        fn it_recovers_every_piece_from_mixes_in_order() {
            assert_eq!(
                rebuilt(MAX_PIECES, in_order),
                the_original_pieces(MAX_PIECES)
            );
        }

        #[test]
        fn it_recovers_every_piece_from_shuffled_mixes() {
            assert_eq!(
                rebuilt(MAX_PIECES, shuffled),
                the_original_pieces(MAX_PIECES)
            );
        }

        #[test]
        fn it_recovers_every_piece_from_duplicated_mixes() {
            assert_eq!(
                rebuilt(MAX_PIECES, duplicated),
                the_original_pieces(MAX_PIECES)
            );
        }

        #[test]
        fn it_recovers_every_piece_with_some_mixes_dropped() {
            assert_eq!(
                rebuilt(MAX_PIECES, with_some_dropped),
                the_original_pieces(MAX_PIECES)
            );
        }

        #[test]
        fn it_recovers_every_piece_from_shuffled_duplicated_mixes_with_some_dropped() {
            assert_eq!(
                rebuilt(MAX_PIECES, shuffled_duplicated_with_some_dropped),
                the_original_pieces(MAX_PIECES)
            );
        }
    }
}

mod relaying {
    use super::*;

    mod when_a_relay_holds_some_rows {
        use super::*;

        #[test]
        fn it_is_not_complete() {
            let (_, relay) = a_source_and_a_relay();

            assert!(!relay.is_complete());
        }

        #[test]
        fn it_makes_a_mix_for_every_random_choice() {
            let (_, relay) = a_source_and_a_relay();

            let mixes = mixes_from(&relay, RELAY_CHECK_COUNT, &mut Random::new(ANOTHER_SEED));

            assert_eq!(mixes.len(), RELAY_CHECK_COUNT);
        }

        #[test]
        fn every_mix_it_makes_names_at_least_one_piece() {
            let (_, relay) = a_source_and_a_relay();

            let mixes = mixes_from(&relay, RELAY_CHECK_COUNT, &mut Random::new(ANOTHER_SEED));

            assert_eq!(empty_masks(&mixes), Vec::<u128>::new());
        }

        #[test]
        fn every_mix_it_makes_is_a_combination_of_the_original_pieces() {
            let (_, relay) = a_source_and_a_relay();

            let mixes = mixes_from(&relay, RELAY_CHECK_COUNT, &mut Random::new(ANOTHER_SEED));

            assert_eq!(masks_of_wrong_combinations(&mixes), Vec::<u128>::new());
        }

        #[test]
        fn its_mixes_bring_a_third_block_up_to_the_relays_rank() {
            let (_, relay) = a_source_and_a_relay();
            let mut third = Block::new(MAX_PIECES);

            add_all(
                &mut third,
                &mixes_from(&relay, RELAY_CHECK_COUNT, &mut Random::new(ANOTHER_SEED)),
            );

            assert_eq!(third.rank(), relay.rank());
        }

        #[test]
        fn its_mixes_help_a_third_block_recover_every_piece() {
            let (source, relay) = a_source_and_a_relay();
            let mut random = Random::new(ANOTHER_SEED);
            let mut third = Block::new(MAX_PIECES);

            add_all(
                &mut third,
                &mixes_from(&relay, RELAY_CHECK_COUNT, &mut random),
            );
            add_all(&mut third, &mixes_from(&source, MIX_COUNT, &mut random));

            assert_eq!(
                pieces_of(&third, MAX_PIECES),
                the_original_pieces(MAX_PIECES)
            );
        }
    }

    mod when_a_relay_holds_one_row {
        use super::*;

        #[test]
        fn its_mix_is_a_combination_of_the_original_pieces() {
            let source = a_complete_block(MAX_PIECES);
            let mut relay = Block::new(MAX_PIECES);
            relay.add(source.mix(0b1011 | TOP_BIT).unwrap());

            let mixed = relay.mix(EVERY_BIT).unwrap();

            assert_eq!(mixed.data, combination(mixed.mask));
        }
    }

    mod when_the_source_is_complete {
        use super::*;

        #[test]
        fn every_mix_it_makes_is_a_combination_of_the_original_pieces() {
            let source = a_complete_block(MAX_PIECES);

            let mixes = mixes_from(&source, RELAY_CHECK_COUNT, &mut Random::new(A_SEED));

            assert_eq!(masks_of_wrong_combinations(&mixes), Vec::<u128>::new());
        }
    }
}

fn a_piece(index: usize) -> [u8; PIECE_SIZE] {
    let mut data = [0; PIECE_SIZE];
    for (position, byte) in data.iter_mut().enumerate() {
        *byte = (index * 31 + position * 7 + 1) as u8;
    }
    data
}

fn a_plain_row(index: usize) -> Row {
    Row::plain(index, &a_piece(index))
}

fn combination(mask: u128) -> [u8; PIECE_SIZE] {
    let mut data = [0; PIECE_SIZE];
    for index in (0..MAX_PIECES).filter(|index| mask & (1 << index) != 0) {
        for (byte, piece_byte) in data.iter_mut().zip(a_piece(index)) {
            *byte ^= piece_byte;
        }
    }
    data
}

fn a_mix(mask: u128) -> Row {
    Row {
        mask,
        data: combination(mask),
    }
}

fn a_row_with_wrong_data(mask: u128) -> Row {
    Row {
        mask,
        data: NONZERO_DATA,
    }
}

fn add_all(block: &mut Block, rows: &[Row]) {
    for row in rows {
        block.add(*row);
    }
}

fn a_block_holding(pieces: usize, masks: &[u128]) -> Block {
    let mut block = Block::new(pieces);
    let rows: Vec<Row> = masks.iter().map(|mask| a_mix(*mask)).collect();
    add_all(&mut block, &rows);
    block
}

fn a_block_holding_plain_rows(pieces: usize, count: usize) -> Block {
    let mut block = Block::new(pieces);
    let rows: Vec<Row> = (0..count).map(a_plain_row).collect();
    add_all(&mut block, &rows);
    block
}

fn a_complete_block(pieces: usize) -> Block {
    a_block_holding_plain_rows(pieces, pieces)
}

fn pieces_of(block: &Block, count: usize) -> Vec<Option<[u8; PIECE_SIZE]>> {
    (0..count)
        .map(|index| block.piece(index).copied())
        .collect()
}

fn the_original_pieces(count: usize) -> Vec<Option<[u8; PIECE_SIZE]>> {
    (0..count).map(|index| Some(a_piece(index))).collect()
}

fn empty_masks(rows: &[Row]) -> Vec<u128> {
    rows.iter()
        .filter(|row| row.is_empty())
        .map(|row| row.mask)
        .collect()
}

fn masks_of_wrong_combinations(rows: &[Row]) -> Vec<u128> {
    rows.iter()
        .filter(|row| row.data != combination(row.mask))
        .map(|row| row.mask)
        .collect()
}

fn mixes_from(block: &Block, choices: usize, random: &mut Random) -> Vec<Row> {
    (0..choices)
        .filter_map(|_| block.mix(random.next_choice()))
        .collect()
}

fn a_source_and_a_relay() -> (Block, Block) {
    let source = a_complete_block(MAX_PIECES);
    let mut relay = Block::new(MAX_PIECES);
    add_all(
        &mut relay,
        &mixes_from(&source, RELAY_MIX_COUNT, &mut Random::new(A_SEED)),
    );
    (source, relay)
}

fn rebuilt(
    pieces: usize,
    deliver: fn(Vec<Row>, &mut Random) -> Vec<Row>,
) -> Vec<Option<[u8; PIECE_SIZE]>> {
    let source = a_complete_block(pieces);
    let mut random = Random::new(A_SEED);
    let mut receiver = Block::new(pieces);

    let mixes = mixes_from(&source, MIX_COUNT, &mut random);
    add_all(&mut receiver, &deliver(mixes, &mut random));

    pieces_of(&receiver, pieces)
}

fn in_order(rows: Vec<Row>, _: &mut Random) -> Vec<Row> {
    rows
}

fn shuffled(mut rows: Vec<Row>, random: &mut Random) -> Vec<Row> {
    for last in (1..rows.len()).rev() {
        rows.swap(last, random.below(last + 1));
    }
    rows
}

fn duplicated(rows: Vec<Row>, _: &mut Random) -> Vec<Row> {
    rows.iter().flat_map(|row| [*row, *row]).collect()
}

fn with_some_dropped(rows: Vec<Row>, random: &mut Random) -> Vec<Row> {
    rows.into_iter().filter(|_| random.below(2) == 0).collect()
}

fn shuffled_duplicated_with_some_dropped(rows: Vec<Row>, random: &mut Random) -> Vec<Row> {
    let kept = with_some_dropped(rows, random);
    shuffled(duplicated(kept, random), random)
}

/// SplitMix64: a tiny, seeded generator, so every run tries the same mixes.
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

    fn next_choice(&mut self) -> u128 {
        (u128::from(self.next()) << 64) | u128::from(self.next())
    }

    fn below(&mut self, limit: usize) -> usize {
        (self.next() % limit as u64) as usize
    }
}
