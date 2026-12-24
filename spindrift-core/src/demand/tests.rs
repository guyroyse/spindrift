extern crate std;

use std::vec;

use super::*;

const A_HOLD: u64 = 5_000;
const NO_HOLD: u64 = 0;

const A_TIME: u64 = 1_000_000;
const A_LATER_TIME: u64 = A_TIME + 1_000;
const A_STILL_LATER_TIME: u64 = A_TIME + 2_000;
const AN_EARLIER_TIME: u64 = A_TIME - 1_000;
const THE_END_OF_A_TIMES_HOLD: u64 = A_TIME + A_HOLD;
const JUST_BEFORE_THE_END_OF_A_TIMES_HOLD: u64 = A_TIME + A_HOLD - 1;
const JUST_BEFORE_THE_END_OF_TIME: u64 = u64::MAX - 1;
const THE_END_OF_TIME: u64 = u64::MAX;

const NO_BLOCKS: u64 = 0;
const BLOCK_ZERO: u64 = 0b1;
const BLOCK_ONE: u64 = 0b10;
const BLOCKS_ZERO_AND_ONE: u64 = 0b11;
const BLOCKS_ZERO_TWO_AND_FIVE: u64 = 0b10_0101;
const BLOCKS_ONE_AND_THREE: u64 = 0b1010;
const BLOCKS_FOUR_AND_SIX: u64 = 0b101_0000;
const EVERY_BLOCK: u64 = u64::MAX;

const A_KEY: Key = Key {
    hash: [0x33; 32],
    length: 1_000,
};
const ANOTHER_KEY: Key = Key {
    hash: [0x11; 32],
    length: 2_000,
};
const A_THIRD_KEY: Key = Key {
    hash: [0x22; 32],
    length: 3_000,
};

fn a_demand() -> Demand {
    Demand::new(A_HOLD)
}

mod new {
    use super::*;

    mod with_a_hold_of_zero {
        use super::*;

        #[test]
        fn it_keeps_no_blocks_in_demand_even_at_the_time_they_were_requested() {
            let mut demand = Demand::new(NO_HOLD);
            demand.request(A_KEY, BLOCKS_ZERO_TWO_AND_FIVE, A_TIME);

            let blocks = demand.blocks(&A_KEY, A_TIME);

            assert_eq!(blocks, NO_BLOCKS);
        }

        #[test]
        fn it_lists_no_files_even_at_the_time_they_were_requested() {
            let mut demand = Demand::new(NO_HOLD);
            demand.request(A_KEY, BLOCKS_ZERO_TWO_AND_FIVE, A_TIME);

            let files = demand.files(A_TIME);

            assert_eq!(files, vec![]);
        }
    }
}

mod blocks {
    use super::*;

    mod when_the_file_was_never_requested {
        use super::*;

        #[test]
        fn it_returns_no_blocks() {
            let demand = a_demand();

            let blocks = demand.blocks(&A_KEY, A_TIME);

            assert_eq!(blocks, NO_BLOCKS);
        }
    }

    mod when_the_file_was_requested_with_no_blocks {
        use super::*;

        #[test]
        fn it_returns_no_blocks() {
            let mut demand = a_demand();
            demand.request(A_KEY, NO_BLOCKS, A_TIME);

            let blocks = demand.blocks(&A_KEY, A_TIME);

            assert_eq!(blocks, NO_BLOCKS);
        }
    }

    mod when_one_block_was_requested {
        use super::*;

        #[test]
        fn it_returns_that_block() {
            let mut demand = a_demand();
            demand.request(A_KEY, BLOCK_ONE, A_TIME);

            let blocks = demand.blocks(&A_KEY, A_TIME);

            assert_eq!(blocks, BLOCK_ONE);
        }
    }

    mod when_three_blocks_were_requested {
        use super::*;

        #[test]
        fn it_returns_those_blocks() {
            let mut demand = a_demand();
            demand.request(A_KEY, BLOCKS_ZERO_TWO_AND_FIVE, A_TIME);

            let blocks = demand.blocks(&A_KEY, A_TIME);

            assert_eq!(blocks, BLOCKS_ZERO_TWO_AND_FIVE);
        }

        #[test]
        fn it_keeps_them_in_demand_one_millisecond_before_the_hold_ends() {
            let mut demand = a_demand();
            demand.request(A_KEY, BLOCKS_ZERO_TWO_AND_FIVE, A_TIME);

            let blocks = demand.blocks(&A_KEY, JUST_BEFORE_THE_END_OF_A_TIMES_HOLD);

            assert_eq!(blocks, BLOCKS_ZERO_TWO_AND_FIVE);
        }

        #[test]
        fn it_drops_them_when_the_hold_ends() {
            let mut demand = a_demand();
            demand.request(A_KEY, BLOCKS_ZERO_TWO_AND_FIVE, A_TIME);

            let blocks = demand.blocks(&A_KEY, THE_END_OF_A_TIMES_HOLD);

            assert_eq!(blocks, NO_BLOCKS);
        }
    }

    mod when_every_block_was_requested {
        use super::*;

        #[test]
        fn it_returns_all_64_blocks() {
            let mut demand = a_demand();
            demand.request(A_KEY, EVERY_BLOCK, A_TIME);

            let blocks = demand.blocks(&A_KEY, A_TIME);

            assert_eq!(blocks, EVERY_BLOCK);
        }
    }

    mod when_three_files_were_requested {
        use super::*;

        #[test]
        fn it_returns_only_the_blocks_requested_for_that_file() {
            let mut demand = a_demand();
            demand.request(A_KEY, BLOCKS_ZERO_AND_ONE, A_TIME);
            demand.request(ANOTHER_KEY, BLOCKS_ONE_AND_THREE, A_TIME);
            demand.request(A_THIRD_KEY, BLOCKS_FOUR_AND_SIX, A_TIME);

            let blocks = demand.blocks(&ANOTHER_KEY, A_TIME);

            assert_eq!(blocks, BLOCKS_ONE_AND_THREE);
        }
    }

    mod when_requested_so_late_that_the_hold_runs_past_the_end_of_time {
        use super::*;

        #[test]
        fn it_keeps_them_in_demand_one_millisecond_before_the_end_of_time() {
            let mut demand = a_demand();
            demand.request(A_KEY, BLOCKS_ZERO_TWO_AND_FIVE, JUST_BEFORE_THE_END_OF_TIME);

            let blocks = demand.blocks(&A_KEY, JUST_BEFORE_THE_END_OF_TIME);

            assert_eq!(blocks, BLOCKS_ZERO_TWO_AND_FIVE);
        }

        #[test]
        fn it_drops_them_at_the_end_of_time() {
            let mut demand = a_demand();
            demand.request(A_KEY, BLOCKS_ZERO_TWO_AND_FIVE, JUST_BEFORE_THE_END_OF_TIME);

            let blocks = demand.blocks(&A_KEY, THE_END_OF_TIME);

            assert_eq!(blocks, NO_BLOCKS);
        }
    }

    mod when_the_same_blocks_are_requested_again_later {
        use super::*;

        #[test]
        fn it_extends_their_hold() {
            let mut demand = a_demand();
            demand.request(A_KEY, BLOCKS_ZERO_TWO_AND_FIVE, A_TIME);
            demand.request(A_KEY, BLOCKS_ZERO_TWO_AND_FIVE, A_LATER_TIME);

            let blocks = demand.blocks(&A_KEY, THE_END_OF_A_TIMES_HOLD);

            assert_eq!(blocks, BLOCKS_ZERO_TWO_AND_FIVE);
        }
    }

    mod when_the_same_blocks_are_requested_again_with_an_earlier_time {
        use super::*;

        #[test]
        fn it_keeps_the_later_end_of_their_hold() {
            let mut demand = a_demand();
            demand.request(A_KEY, BLOCKS_ZERO_TWO_AND_FIVE, A_TIME);
            demand.request(A_KEY, BLOCKS_ZERO_TWO_AND_FIVE, AN_EARLIER_TIME);

            let blocks = demand.blocks(&A_KEY, JUST_BEFORE_THE_END_OF_A_TIMES_HOLD);

            assert_eq!(blocks, BLOCKS_ZERO_TWO_AND_FIVE);
        }
    }

    mod when_other_blocks_of_the_file_are_requested_later {
        use super::*;

        #[test]
        fn it_keeps_the_earlier_blocks_in_demand_too() {
            let mut demand = a_demand();
            demand.request(A_KEY, BLOCK_ZERO, A_TIME);
            demand.request(A_KEY, BLOCK_ONE, A_LATER_TIME);

            let blocks = demand.blocks(&A_KEY, A_LATER_TIME);

            assert_eq!(blocks, BLOCKS_ZERO_AND_ONE);
        }

        #[test]
        fn it_drops_the_earlier_blocks_when_their_own_hold_ends() {
            let mut demand = a_demand();
            demand.request(A_KEY, BLOCK_ZERO, A_TIME);
            demand.request(A_KEY, BLOCK_ONE, A_LATER_TIME);

            let blocks = demand.blocks(&A_KEY, THE_END_OF_A_TIMES_HOLD);

            assert_eq!(blocks, BLOCK_ONE);
        }
    }

    mod when_a_request_with_no_blocks_comes_later {
        use super::*;

        #[test]
        fn it_does_not_extend_the_hold() {
            let mut demand = a_demand();
            demand.request(A_KEY, BLOCKS_ZERO_TWO_AND_FIVE, A_TIME);
            demand.request(A_KEY, NO_BLOCKS, A_LATER_TIME);

            let blocks = demand.blocks(&A_KEY, THE_END_OF_A_TIMES_HOLD);

            assert_eq!(blocks, NO_BLOCKS);
        }
    }
}

mod files {
    use super::*;

    mod when_nothing_was_requested {
        use super::*;

        #[test]
        fn it_lists_no_files() {
            let demand = a_demand();

            let files = demand.files(A_TIME);

            assert_eq!(files, vec![]);
        }
    }

    mod when_a_file_was_requested_with_no_blocks {
        use super::*;

        #[test]
        fn it_lists_no_files() {
            let mut demand = a_demand();
            demand.request(A_KEY, NO_BLOCKS, A_TIME);

            let files = demand.files(A_TIME);

            assert_eq!(files, vec![]);
        }
    }

    mod when_one_file_was_requested {
        use super::*;

        #[test]
        fn it_lists_that_file() {
            let mut demand = a_demand();
            demand.request(A_KEY, BLOCKS_ZERO_TWO_AND_FIVE, A_TIME);

            let files = demand.files(A_TIME);

            assert_eq!(files, vec![A_KEY]);
        }
    }

    mod when_three_files_were_requested {
        use super::*;

        #[test]
        fn it_lists_them_in_the_order_they_were_requested() {
            let mut demand = a_demand();
            demand.request(A_KEY, BLOCK_ZERO, A_TIME);
            demand.request(ANOTHER_KEY, BLOCK_ZERO, A_TIME);
            demand.request(A_THIRD_KEY, BLOCK_ZERO, A_TIME);

            let files = demand.files(A_TIME);

            assert_eq!(files, vec![A_KEY, ANOTHER_KEY, A_THIRD_KEY]);
        }
    }

    mod when_a_file_has_expired {
        use super::*;

        #[test]
        fn it_leaves_that_file_out() {
            let mut demand = a_demand();
            demand.request(A_KEY, BLOCK_ZERO, A_TIME);
            demand.request(ANOTHER_KEY, BLOCK_ZERO, A_LATER_TIME);

            let files = demand.files(THE_END_OF_A_TIMES_HOLD);

            assert_eq!(files, vec![ANOTHER_KEY]);
        }
    }

    mod when_a_file_is_requested_again_one_millisecond_before_it_expires {
        use super::*;

        #[test]
        fn it_keeps_that_files_place() {
            let mut demand = a_demand();
            demand.request(A_KEY, BLOCK_ZERO, A_TIME);
            demand.request(ANOTHER_KEY, BLOCK_ZERO, A_LATER_TIME);
            demand.request(A_KEY, BLOCK_ZERO, JUST_BEFORE_THE_END_OF_A_TIMES_HOLD);

            let files = demand.files(JUST_BEFORE_THE_END_OF_A_TIMES_HOLD);

            assert_eq!(files, vec![A_KEY, ANOTHER_KEY]);
        }
    }

    mod when_a_file_is_requested_again_as_it_expires {
        use super::*;

        #[test]
        fn it_lists_that_file_after_the_others() {
            let mut demand = a_demand();
            demand.request(A_KEY, BLOCK_ZERO, A_TIME);
            demand.request(ANOTHER_KEY, BLOCK_ZERO, A_LATER_TIME);
            demand.request(A_KEY, BLOCK_ZERO, THE_END_OF_A_TIMES_HOLD);

            let files = demand.files(THE_END_OF_A_TIMES_HOLD);

            assert_eq!(files, vec![ANOTHER_KEY, A_KEY]);
        }
    }

    mod when_a_file_with_some_blocks_expired_is_requested_again {
        use super::*;

        #[test]
        fn it_keeps_that_files_place() {
            let mut demand = a_demand();
            demand.request(A_KEY, BLOCK_ZERO, A_TIME);
            demand.request(ANOTHER_KEY, BLOCK_ZERO, A_LATER_TIME);
            demand.request(A_KEY, BLOCK_ONE, A_STILL_LATER_TIME);
            demand.request(A_KEY, BLOCK_ZERO, THE_END_OF_A_TIMES_HOLD);

            let files = demand.files(THE_END_OF_A_TIMES_HOLD);

            assert_eq!(files, vec![A_KEY, ANOTHER_KEY]);
        }
    }

    mod when_a_file_was_requested_with_no_blocks_before_it_was_requested_with_some {
        use super::*;

        #[test]
        fn it_places_that_file_by_the_request_with_some() {
            let mut demand = a_demand();
            demand.request(A_KEY, NO_BLOCKS, A_TIME);
            demand.request(ANOTHER_KEY, BLOCK_ZERO, A_LATER_TIME);
            demand.request(A_KEY, BLOCK_ZERO, A_STILL_LATER_TIME);

            let files = demand.files(A_STILL_LATER_TIME);

            assert_eq!(files, vec![ANOTHER_KEY, A_KEY]);
        }
    }
}
