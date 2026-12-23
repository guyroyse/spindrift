use super::*;
use crate::row::{MAX_PIECES, PIECE_SIZE};

const ONE_BYTE: usize = 1;
const ONE_PIECE: usize = PIECE_SIZE;
const ONE_PIECE_AND_ONE_BYTE: usize = PIECE_SIZE + 1;
const ONE_BLOCK: usize = PIECE_SIZE * MAX_PIECES;
const ONE_BLOCK_AND_ONE_BYTE: usize = PIECE_SIZE * MAX_PIECES + 1;

fn layout_of(length: usize) -> Layout {
    Layout::for_length(length).unwrap()
}

mod max_file_length {
    use super::*;

    #[test]
    fn it_is_one_mebibyte() {
        assert_eq!(MAX_FILE_LENGTH, 1_048_576);
    }
}

mod for_length {
    use super::*;

    mod with_zero {
        use super::*;

        #[test]
        fn it_returns_none() {
            let layout = Layout::for_length(0);

            assert_eq!(layout, None);
        }
    }

    mod with_one_byte {
        use super::*;

        #[test]
        fn it_keeps_the_length() {
            let layout = Layout::for_length(ONE_BYTE);

            assert_eq!(layout.map(|layout| layout.length()), Some(ONE_BYTE));
        }
    }

    mod with_max_file_length {
        use super::*;

        #[test]
        fn it_keeps_the_length() {
            let layout = Layout::for_length(MAX_FILE_LENGTH);

            assert_eq!(layout.map(|layout| layout.length()), Some(MAX_FILE_LENGTH));
        }
    }

    mod with_one_more_than_max_file_length {
        use super::*;

        #[test]
        fn it_returns_none() {
            let layout = Layout::for_length(MAX_FILE_LENGTH + 1);

            assert_eq!(layout, None);
        }
    }

    mod with_the_largest_usize {
        use super::*;

        #[test]
        fn it_returns_none() {
            let layout = Layout::for_length(usize::MAX);

            assert_eq!(layout, None);
        }
    }
}

mod a_one_byte_file {
    use super::*;

    #[test]
    fn it_has_one_block() {
        let layout = layout_of(ONE_BYTE);

        assert_eq!(layout.blocks(), 1);
    }

    #[test]
    fn its_block_has_one_piece() {
        let layout = layout_of(ONE_BYTE);

        assert_eq!(layout.pieces_in(0), Some(1));
    }

    #[test]
    fn its_piece_is_trimmed_to_the_one_byte() {
        let layout = layout_of(ONE_BYTE);

        assert_eq!(layout.piece_bytes(0, 0), Some(0..1));
    }
}

mod a_one_piece_file {
    use super::*;

    #[test]
    fn its_block_has_one_piece() {
        let layout = layout_of(ONE_PIECE);

        assert_eq!(layout.pieces_in(0), Some(1));
    }

    #[test]
    fn its_piece_is_a_full_piece() {
        let layout = layout_of(ONE_PIECE);

        assert_eq!(layout.piece_bytes(0, 0), Some(0..196));
    }
}

mod a_file_one_byte_over_one_piece {
    use super::*;

    #[test]
    fn its_block_has_two_pieces() {
        let layout = layout_of(ONE_PIECE_AND_ONE_BYTE);

        assert_eq!(layout.pieces_in(0), Some(2));
    }

    #[test]
    fn its_second_piece_holds_the_last_byte() {
        let layout = layout_of(ONE_PIECE_AND_ONE_BYTE);

        assert_eq!(layout.piece_bytes(0, 1), Some(196..197));
    }
}

mod a_one_block_file {
    use super::*;

    #[test]
    fn it_has_one_block() {
        let layout = layout_of(ONE_BLOCK);

        assert_eq!(layout.blocks(), 1);
    }

    #[test]
    fn its_block_has_max_pieces() {
        let layout = layout_of(ONE_BLOCK);

        assert_eq!(layout.pieces_in(0), Some(128));
    }

    #[test]
    fn its_last_piece_ends_at_the_length() {
        let layout = layout_of(ONE_BLOCK);

        assert_eq!(layout.piece_bytes(0, 127), Some(24_892..25_088));
    }
}

mod a_file_one_byte_over_one_block {
    use super::*;

    #[test]
    fn it_has_two_blocks() {
        let layout = layout_of(ONE_BLOCK_AND_ONE_BYTE);

        assert_eq!(layout.blocks(), 2);
    }

    #[test]
    fn its_first_block_has_65_pieces() {
        let layout = layout_of(ONE_BLOCK_AND_ONE_BYTE);

        assert_eq!(layout.pieces_in(0), Some(65));
    }

    #[test]
    fn its_second_block_has_64_pieces() {
        let layout = layout_of(ONE_BLOCK_AND_ONE_BYTE);

        assert_eq!(layout.pieces_in(1), Some(64));
    }

    #[test]
    fn it_has_no_pieces_in_a_third_block() {
        let layout = layout_of(ONE_BLOCK_AND_ONE_BYTE);

        assert_eq!(layout.pieces_in(2), None);
    }

    #[test]
    fn its_second_block_starts_after_the_first_blocks_pieces() {
        let layout = layout_of(ONE_BLOCK_AND_ONE_BYTE);

        assert_eq!(layout.piece_bytes(1, 0), Some(12_740..12_936));
    }

    #[test]
    fn its_last_piece_holds_the_last_byte() {
        let layout = layout_of(ONE_BLOCK_AND_ONE_BYTE);

        assert_eq!(layout.piece_bytes(1, 63), Some(25_088..25_089));
    }

    #[test]
    fn it_has_no_bytes_past_the_second_blocks_last_piece() {
        let layout = layout_of(ONE_BLOCK_AND_ONE_BYTE);

        assert_eq!(layout.piece_bytes(1, 64), None);
    }

    #[test]
    fn it_has_no_bytes_in_a_third_block() {
        let layout = layout_of(ONE_BLOCK_AND_ONE_BYTE);

        assert_eq!(layout.piece_bytes(2, 0), None);
    }
}

mod a_max_length_file {
    use super::*;

    #[test]
    fn it_has_42_blocks() {
        let layout = layout_of(MAX_FILE_LENGTH);

        assert_eq!(layout.blocks(), 42);
    }

    #[test]
    fn its_sixteenth_block_has_128_pieces() {
        let layout = layout_of(MAX_FILE_LENGTH);

        assert_eq!(layout.pieces_in(15), Some(128));
    }

    #[test]
    fn its_seventeenth_block_has_127_pieces() {
        let layout = layout_of(MAX_FILE_LENGTH);

        assert_eq!(layout.pieces_in(16), Some(127));
    }

    #[test]
    fn its_last_piece_ends_at_the_length() {
        let layout = layout_of(MAX_FILE_LENGTH);

        assert_eq!(layout.piece_bytes(41, 126), Some(1_048_404..1_048_576));
    }
}
