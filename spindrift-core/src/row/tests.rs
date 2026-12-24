use super::*;

const NO_BYTES: [u8; 0] = [];
const ONE_BYTE: [u8; 1] = [0xA5];
const THREE_BYTES: [u8; 3] = [0x01, 0x02, 0x03];
const A_FULL_PIECE: [u8; PIECE_SIZE] = [0x5A; PIECE_SIZE];
const A_PIECE_ONE_BYTE_SHORT: [u8; PIECE_SIZE - 1] = [0x5A; PIECE_SIZE - 1];
const A_PIECE_ONE_BYTE_LONG: [u8; PIECE_SIZE + 1] = [0x5A; PIECE_SIZE + 1];

const ZERO_DATA: [u8; PIECE_SIZE] = [0; PIECE_SIZE];
const NONZERO_DATA: [u8; PIECE_SIZE] = [0xFF; PIECE_SIZE];

const TOP_BIT: u128 = 1 << 127;
const A_MASK: u128 = TOP_BIT | 0b1011;
const ANOTHER_MASK: u128 = 0b0110;
const A_THIRD_MASK: u128 = TOP_BIT | 0b0001;

fn a_row() -> Row {
    let mut data = [0x0F; PIECE_SIZE];
    data[0] = 0x01;
    data[PIECE_SIZE - 1] = 0xF0;
    Row { mask: A_MASK, data }
}

fn another_row() -> Row {
    Row { mask: ANOTHER_MASK, data: [0x33; PIECE_SIZE] }
}

fn a_third_row() -> Row {
    Row { mask: A_THIRD_MASK, data: [0x55; PIECE_SIZE] }
}

fn a_row_xor_another_row() -> Row {
    let mut data = [0x3C; PIECE_SIZE];
    data[0] = 0x32;
    data[PIECE_SIZE - 1] = 0xC3;
    Row { mask: TOP_BIT | 0b1101, data }
}

fn a_row_xor_another_row_xor_a_third_row() -> Row {
    let mut data = [0x69; PIECE_SIZE];
    data[0] = 0x67;
    data[PIECE_SIZE - 1] = 0x96;
    Row { mask: 0b1100, data }
}

fn padded(bytes: &[u8]) -> [u8; PIECE_SIZE] {
    let mut data = [0; PIECE_SIZE];
    data[..bytes.len()].copy_from_slice(bytes);
    data
}

mod constants {
    use super::*;

    #[test]
    fn piece_size_is_223_bytes() {
        assert_eq!(PIECE_SIZE, 223);
    }

    #[test]
    fn max_pieces_is_128() {
        assert_eq!(MAX_PIECES, 128);
    }
}

mod empty {
    use super::*;

    #[test]
    fn it_has_no_mask_bits() {
        assert_eq!(Row::EMPTY.mask, 0);
    }

    #[test]
    fn it_has_all_zero_data() {
        assert_eq!(Row::EMPTY.data, ZERO_DATA);
    }
}

mod plain {
    use super::*;

    mod when_the_index_is_zero {
        use super::*;

        #[test]
        fn it_sets_only_bit_zero() {
            let row = Row::plain(0, &THREE_BYTES);

            assert_eq!(row.mask, 1);
        }
    }

    mod when_the_index_is_in_the_middle {
        use super::*;

        #[test]
        fn it_sets_only_that_bit() {
            let row = Row::plain(5, &THREE_BYTES);

            assert_eq!(row.mask, 0b10_0000);
        }
    }

    mod when_the_index_is_the_last_piece {
        use super::*;

        #[test]
        fn it_sets_only_bit_127() {
            let row = Row::plain(MAX_PIECES - 1, &THREE_BYTES);

            assert_eq!(row.mask, TOP_BIT);
        }
    }

    mod when_the_index_is_max_pieces {
        use super::*;

        #[test]
        #[should_panic(expected = "piece index out of range")]
        fn it_panics() {
            Row::plain(MAX_PIECES, &THREE_BYTES);
        }
    }

    mod when_the_index_is_one_past_max_pieces {
        use super::*;

        #[test]
        #[should_panic(expected = "piece index out of range")]
        fn it_panics() {
            Row::plain(MAX_PIECES + 1, &THREE_BYTES);
        }
    }

    mod when_the_index_is_far_beyond_max_pieces {
        use super::*;

        #[test]
        #[should_panic(expected = "piece index out of range")]
        fn it_panics() {
            Row::plain(usize::MAX, &THREE_BYTES);
        }
    }

    mod with_no_bytes {
        use super::*;

        #[test]
        fn it_has_all_zero_data() {
            let row = Row::plain(0, &NO_BYTES);

            assert_eq!(row.data, ZERO_DATA);
        }

        #[test]
        fn it_still_sets_the_index_bit() {
            let row = Row::plain(3, &NO_BYTES);

            assert_eq!(row.mask, 0b1000);
        }
    }

    mod with_one_byte {
        use super::*;

        #[test]
        fn it_pads_the_byte_with_zeros() {
            let row = Row::plain(0, &ONE_BYTE);

            assert_eq!(row.data, padded(&ONE_BYTE));
        }
    }

    mod with_three_bytes {
        use super::*;

        #[test]
        fn it_pads_the_bytes_with_zeros() {
            let row = Row::plain(0, &THREE_BYTES);

            assert_eq!(row.data, padded(&THREE_BYTES));
        }
    }

    mod with_one_byte_less_than_a_piece {
        use super::*;

        #[test]
        fn it_pads_the_last_byte_with_zero() {
            let row = Row::plain(0, &A_PIECE_ONE_BYTE_SHORT);

            assert_eq!(row.data, padded(&A_PIECE_ONE_BYTE_SHORT));
        }
    }

    mod with_exactly_a_piece_of_bytes {
        use super::*;

        #[test]
        fn it_uses_the_bytes_as_its_data() {
            let row = Row::plain(0, &A_FULL_PIECE);

            assert_eq!(row.data, A_FULL_PIECE);
        }
    }

    mod with_one_byte_more_than_a_piece {
        use super::*;

        #[test]
        #[should_panic(expected = "piece is too long")]
        fn it_panics() {
            Row::plain(0, &A_PIECE_ONE_BYTE_LONG);
        }
    }
}

mod xor_assign {
    use super::*;

    mod with_the_empty_row {
        use super::*;

        #[test]
        fn it_leaves_the_row_unchanged() {
            let mut row = a_row();

            row ^= &Row::EMPTY;

            assert_eq!(row, a_row());
        }
    }

    mod with_itself {
        use super::*;

        #[test]
        fn it_gives_the_empty_row() {
            let mut row = a_row();

            row ^= &a_row();

            assert_eq!(row, Row::EMPTY);
        }
    }

    mod with_another_row {
        use super::*;

        #[test]
        fn it_xors_the_masks() {
            let mut row = a_row();

            row ^= &another_row();

            assert_eq!(row.mask, a_row_xor_another_row().mask);
        }

        #[test]
        fn it_xors_the_data_byte_by_byte() {
            let mut row = a_row();

            row ^= &another_row();

            assert_eq!(row.data, a_row_xor_another_row().data);
        }

        #[test]
        fn it_gives_the_same_row_in_either_order() {
            let mut one_way = a_row();
            let mut other_way = another_row();

            one_way ^= &another_row();
            other_way ^= &a_row();

            assert_eq!(one_way, other_way);
        }

        #[test]
        fn it_leaves_the_other_row_unchanged() {
            let mut row = a_row();
            let other = another_row();

            row ^= &other;

            assert_eq!(other, another_row());
        }
    }

    mod with_the_same_row_twice {
        use super::*;

        #[test]
        fn it_restores_the_original_row() {
            let mut row = a_row();

            row ^= &another_row();
            row ^= &another_row();

            assert_eq!(row, a_row());
        }
    }

    mod with_three_rows_in_turn {
        use super::*;

        #[test]
        fn it_xors_all_of_them_together() {
            let mut row = a_row();

            row ^= &another_row();
            row ^= &a_third_row();

            assert_eq!(row, a_row_xor_another_row_xor_a_third_row());
        }
    }
}

mod is_empty {
    use super::*;

    mod when_the_mask_and_data_are_zero {
        use super::*;

        #[test]
        fn it_is_true() {
            let row = Row { mask: 0, data: ZERO_DATA };

            assert!(row.is_empty());
        }
    }

    mod when_the_mask_is_zero_but_the_data_is_not {
        use super::*;

        #[test]
        fn it_is_true() {
            let row = Row { mask: 0, data: NONZERO_DATA };

            assert!(row.is_empty());
        }
    }

    mod when_only_bit_zero_is_set {
        use super::*;

        #[test]
        fn it_is_false() {
            let row = Row { mask: 1, data: ZERO_DATA };

            assert!(!row.is_empty());
        }
    }

    mod when_only_bit_127_is_set {
        use super::*;

        #[test]
        fn it_is_false() {
            let row = Row { mask: TOP_BIT, data: ZERO_DATA };

            assert!(!row.is_empty());
        }
    }

    mod when_every_bit_is_set {
        use super::*;

        #[test]
        fn it_is_false() {
            let row = Row { mask: u128::MAX, data: ZERO_DATA };

            assert!(!row.is_empty());
        }
    }
}
