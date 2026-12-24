use super::*;

const A_START: u64 = 1_000;

const A_SETTINGS: Settings = Settings {
    imin: 101,
    imax: 808,
    k: 3,
};
const SETTINGS_WITH_IMAX_EQUAL_TO_IMIN: Settings = Settings {
    imin: 101,
    imax: 101,
    k: 3,
};
const SETTINGS_WITH_IMAX_BELOW_DOUBLE_IMIN: Settings = Settings {
    imin: 101,
    imax: 150,
    k: 3,
};
const SETTINGS_WITH_AN_IMIN_OF_ONE: Settings = Settings {
    imin: 1,
    imax: 808,
    k: 3,
};
const SETTINGS_WITH_EVERY_INTERVAL_ONE_MS: Settings = Settings {
    imin: 1,
    imax: 1,
    k: 3,
};
const SETTINGS_THAT_DOUBLE_PAST_THE_LARGEST_TIME: Settings = Settings {
    imin: 1 << 63,
    imax: u64::MAX,
    k: 3,
};

const THE_EARLIEST: u64 = 0;
const THE_LATEST: u64 = 50;
const ONE_PAST_THE_LATEST: u64 = 51;
const A_LITTLE_LATE: u64 = 7;

const THE_FIRST_FIRE_TIME: u64 = A_START + 50;
const THE_FIRST_END: u64 = A_START + 101;
const THE_SECOND_FIRE_TIME: u64 = THE_FIRST_END + 101;
const A_TIME_IN_THE_SECOND_INTERVAL: u64 = THE_FIRST_END + 49;

mod settings {
    use super::*;

    #[test]
    fn it_can_be_copied_and_compared() {
        let copy = copied(A_SETTINGS);

        assert_eq!(copy, A_SETTINGS);
    }
}

mod start {
    use super::*;

    mod with_an_imin_of_zero {
        use super::*;

        #[test]
        #[should_panic(expected = "imin must be at least 1 ms")]
        fn it_panics() {
            let settings = Settings {
                imin: 0,
                ..A_SETTINGS
            };

            Trickle::start(settings, A_START, &mut always(THE_EARLIEST));
        }
    }

    mod with_an_imin_of_one {
        use super::*;

        #[test]
        fn it_fires_at_the_start() {
            let trickle = Trickle::start(
                SETTINGS_WITH_AN_IMIN_OF_ONE,
                A_START,
                &mut always(THE_EARLIEST),
            );

            assert_eq!(trickle.next_deadline(), A_START);
        }
    }

    mod with_imax_below_imin {
        use super::*;

        #[test]
        #[should_panic(expected = "imax must not be below imin")]
        fn it_panics() {
            let settings = Settings {
                imax: 100,
                ..A_SETTINGS
            };

            Trickle::start(settings, A_START, &mut always(THE_EARLIEST));
        }
    }

    mod with_imax_equal_to_imin {
        use super::*;

        #[test]
        fn it_starts_with_an_interval_of_imin() {
            let trickle = Trickle::start(
                SETTINGS_WITH_IMAX_EQUAL_TO_IMIN,
                A_START,
                &mut always(THE_EARLIEST),
            );

            assert_eq!(trickle.interval(), 101);
        }
    }

    mod with_a_k_of_zero {
        use super::*;

        #[test]
        #[should_panic(expected = "k must be at least 1")]
        fn it_panics() {
            let settings = Settings { k: 0, ..A_SETTINGS };

            Trickle::start(settings, A_START, &mut always(THE_EARLIEST));
        }
    }

    mod with_valid_settings {
        use super::*;

        #[test]
        fn it_starts_with_an_interval_of_imin() {
            let trickle = a_trickle();

            assert_eq!(trickle.interval(), 101);
        }

        #[test]
        fn it_calls_random_once() {
            let mut calls = 0;
            let mut counting = || {
                calls += 1;
                THE_EARLIEST
            };

            Trickle::start(A_SETTINGS, A_START, &mut counting);

            assert_eq!(calls, 1);
        }
    }

    mod with_the_lowest_random_number {
        use super::*;

        #[test]
        fn it_fires_halfway_through_the_interval() {
            let trickle = Trickle::start(A_SETTINGS, A_START, &mut always(THE_EARLIEST));

            assert_eq!(trickle.next_deadline(), A_START + 50);
        }
    }

    mod with_the_highest_random_number_that_fits_the_second_half {
        use super::*;

        #[test]
        fn it_fires_one_ms_before_the_end_of_the_interval() {
            let trickle = Trickle::start(A_SETTINGS, A_START, &mut always(THE_LATEST));

            assert_eq!(trickle.next_deadline(), A_START + 100);
        }
    }

    mod with_a_random_number_one_past_the_second_half {
        use super::*;

        #[test]
        fn it_wraps_around_to_halfway_through_the_interval() {
            let trickle = Trickle::start(A_SETTINGS, A_START, &mut always(ONE_PAST_THE_LATEST));

            assert_eq!(trickle.next_deadline(), A_START + 50);
        }
    }

    mod near_the_largest_time {
        use super::*;

        #[test]
        fn it_fires_at_the_largest_time() {
            let trickle = Trickle::start(A_SETTINGS, u64::MAX - 10, &mut always(THE_EARLIEST));

            assert_eq!(trickle.next_deadline(), u64::MAX);
        }
    }
}

mod poll {
    use super::*;

    mod before_the_fire_time {
        use super::*;

        #[test]
        fn it_returns_false() {
            let mut trickle = a_trickle();

            let announce = trickle.poll(THE_FIRST_FIRE_TIME - 1, &mut always(THE_EARLIEST));

            assert!(!announce);
        }

        #[test]
        fn it_does_not_call_random() {
            let mut trickle = a_trickle();
            let mut calls = 0;
            let mut counting = || {
                calls += 1;
                THE_EARLIEST
            };

            trickle.poll(THE_FIRST_FIRE_TIME - 1, &mut counting);

            assert_eq!(calls, 0);
        }

        #[test]
        fn it_still_announces_at_the_fire_time() {
            let mut trickle = a_trickle();
            trickle.poll(THE_FIRST_FIRE_TIME - 1, &mut always(THE_EARLIEST));

            let announce = trickle.poll(THE_FIRST_FIRE_TIME, &mut always(THE_EARLIEST));

            assert!(announce);
        }
    }

    mod at_the_fire_time {
        use super::*;

        mod without_hearing_an_announce {
            use super::*;

            #[test]
            fn it_returns_true() {
                let mut trickle = a_trickle();

                let announce = trickle.poll(THE_FIRST_FIRE_TIME, &mut always(THE_EARLIEST));

                assert!(announce);
            }
        }

        mod after_hearing_one_fewer_announce_than_k {
            use super::*;

            #[test]
            fn it_returns_true() {
                let mut trickle = a_trickle();
                hear(&mut trickle, 2);

                let announce = trickle.poll(THE_FIRST_FIRE_TIME, &mut always(THE_EARLIEST));

                assert!(announce);
            }
        }

        mod after_hearing_k_announces {
            use super::*;

            #[test]
            fn it_returns_false() {
                let mut trickle = a_trickle();
                hear(&mut trickle, 3);

                let announce = trickle.poll(THE_FIRST_FIRE_TIME, &mut always(THE_EARLIEST));

                assert!(!announce);
            }
        }

        mod near_the_largest_time {
            use super::*;

            #[test]
            fn it_ends_the_interval_at_the_largest_time() {
                let mut trickle =
                    Trickle::start(A_SETTINGS, u64::MAX - 60, &mut always(THE_EARLIEST));

                trickle.poll(u64::MAX - 10, &mut always(THE_EARLIEST));

                assert_eq!(trickle.next_deadline(), u64::MAX);
            }
        }

        #[test]
        fn it_waits_next_for_the_end_of_the_interval() {
            let mut trickle = a_trickle();

            trickle.poll(THE_FIRST_FIRE_TIME, &mut always(THE_EARLIEST));

            assert_eq!(trickle.next_deadline(), THE_FIRST_END);
        }
    }

    mod after_the_fire_time_was_decided {
        use super::*;

        #[test]
        fn it_returns_false() {
            let mut trickle = a_trickle_that_announced();

            let announce = trickle.poll(THE_FIRST_FIRE_TIME + 1, &mut always(THE_EARLIEST));

            assert!(!announce);
        }

        #[test]
        fn it_keeps_the_interval_until_its_end() {
            let mut trickle = a_trickle_that_announced();

            trickle.poll(THE_FIRST_END - 1, &mut always(THE_EARLIEST));

            assert_eq!(trickle.interval(), 101);
        }
    }

    mod at_the_end_of_the_interval {
        use super::*;

        #[test]
        fn it_returns_false() {
            let mut trickle = a_trickle_that_announced();

            let announce = trickle.poll(THE_FIRST_END, &mut always(THE_EARLIEST));

            assert!(!announce);
        }

        #[test]
        fn it_doubles_the_interval() {
            let mut trickle = a_trickle_that_announced();

            trickle.poll(THE_FIRST_END, &mut always(THE_EARLIEST));

            assert_eq!(trickle.interval(), 202);
        }

        #[test]
        fn it_calls_random_once() {
            let mut trickle = a_trickle_that_announced();
            let mut calls = 0;
            let mut counting = || {
                calls += 1;
                THE_EARLIEST
            };

            trickle.poll(THE_FIRST_END, &mut counting);

            assert_eq!(calls, 1);
        }

        #[test]
        fn it_waits_next_for_the_new_fire_time() {
            let mut trickle = a_trickle_that_announced();

            trickle.poll(THE_FIRST_END, &mut always(A_LITTLE_LATE));

            assert_eq!(trickle.next_deadline(), THE_FIRST_END + 101 + A_LITTLE_LATE);
        }

        #[test]
        fn it_forgets_the_announces_it_heard() {
            let mut trickle = a_trickle();
            hear(&mut trickle, 3);
            trickle.poll(THE_FIRST_FIRE_TIME, &mut always(THE_EARLIEST));
            trickle.poll(THE_FIRST_END, &mut always(THE_EARLIEST));

            let announce = trickle.poll(THE_SECOND_FIRE_TIME, &mut always(THE_EARLIEST));

            assert!(announce);
        }

        mod with_imax_equal_to_imin {
            use super::*;

            #[test]
            fn it_keeps_the_interval_at_imin() {
                let mut trickle = Trickle::start(
                    SETTINGS_WITH_IMAX_EQUAL_TO_IMIN,
                    A_START,
                    &mut always(THE_EARLIEST),
                );
                trickle.poll(THE_FIRST_FIRE_TIME, &mut always(THE_EARLIEST));

                trickle.poll(THE_FIRST_END, &mut always(THE_EARLIEST));

                assert_eq!(trickle.interval(), 101);
            }
        }

        mod with_imax_below_the_doubled_interval {
            use super::*;

            #[test]
            fn it_caps_the_interval_at_imax() {
                let mut trickle = Trickle::start(
                    SETTINGS_WITH_IMAX_BELOW_DOUBLE_IMIN,
                    A_START,
                    &mut always(THE_EARLIEST),
                );
                trickle.poll(THE_FIRST_FIRE_TIME, &mut always(THE_EARLIEST));

                trickle.poll(THE_FIRST_END, &mut always(THE_EARLIEST));

                assert_eq!(trickle.interval(), 150);
            }
        }

        mod with_every_interval_one_ms_long {
            use super::*;

            #[test]
            fn it_leaves_the_new_interval_for_the_next_poll() {
                let mut trickle = Trickle::start(
                    SETTINGS_WITH_EVERY_INTERVAL_ONE_MS,
                    A_START,
                    &mut always(THE_EARLIEST),
                );
                trickle.poll(A_START, &mut always(THE_EARLIEST));

                let announce = trickle.poll(A_START + 1, &mut always(THE_EARLIEST));

                assert!(!announce);
            }
        }

        mod with_a_doubled_interval_past_the_largest_time {
            use super::*;

            #[test]
            fn it_saturates_the_interval_at_the_largest_time() {
                let mut trickle = Trickle::start(
                    SETTINGS_THAT_DOUBLE_PAST_THE_LARGEST_TIME,
                    0,
                    &mut always(THE_EARLIEST),
                );
                trickle.poll(1 << 62, &mut always(THE_EARLIEST));

                trickle.poll(1 << 63, &mut always(THE_EARLIEST));

                assert_eq!(trickle.interval(), u64::MAX);
            }
        }
    }

    mod past_the_end_of_the_interval {
        use super::*;

        #[test]
        fn it_starts_the_new_interval_at_now() {
            let mut trickle = a_trickle_that_announced();

            trickle.poll(THE_FIRST_END + 30, &mut always(THE_EARLIEST));

            assert_eq!(trickle.next_deadline(), THE_FIRST_END + 30 + 101);
        }

        #[test]
        fn it_starts_only_one_new_interval() {
            let mut trickle = a_trickle_that_announced();

            trickle.poll(A_START + 10 * 101, &mut always(THE_EARLIEST));

            assert_eq!(trickle.interval(), 202);
        }
    }

    mod past_the_end_before_the_fire_time_was_decided {
        use super::*;

        #[test]
        fn it_announces_late() {
            let mut trickle = a_trickle();

            let announce = trickle.poll(THE_FIRST_END, &mut always(THE_EARLIEST));

            assert!(announce);
        }

        #[test]
        fn it_doubles_the_interval() {
            let mut trickle = a_trickle();

            trickle.poll(THE_FIRST_END, &mut always(THE_EARLIEST));

            assert_eq!(trickle.interval(), 202);
        }
    }
}

mod reset {
    use super::*;

    mod in_an_interval_longer_than_imin {
        use super::*;

        #[test]
        fn it_returns_the_interval_to_imin() {
            let mut trickle = a_trickle_in_its_second_interval();

            trickle.reset(A_TIME_IN_THE_SECOND_INTERVAL, &mut always(THE_EARLIEST));

            assert_eq!(trickle.interval(), 101);
        }

        #[test]
        fn it_starts_an_undecided_interval_at_now() {
            let mut trickle = a_trickle_in_its_second_interval();
            trickle.poll(THE_SECOND_FIRE_TIME, &mut always(THE_EARLIEST));

            trickle.reset(THE_SECOND_FIRE_TIME + 48, &mut always(A_LITTLE_LATE));

            assert_eq!(
                trickle.next_deadline(),
                THE_SECOND_FIRE_TIME + 48 + 50 + A_LITTLE_LATE
            );
        }

        #[test]
        fn it_calls_random_once() {
            let mut trickle = a_trickle_in_its_second_interval();
            let mut calls = 0;
            let mut counting = || {
                calls += 1;
                THE_EARLIEST
            };

            trickle.reset(A_TIME_IN_THE_SECOND_INTERVAL, &mut counting);

            assert_eq!(calls, 1);
        }

        #[test]
        fn it_forgets_the_announces_it_heard() {
            let mut trickle = a_trickle_in_its_second_interval();
            hear(&mut trickle, 3);
            trickle.reset(A_TIME_IN_THE_SECOND_INTERVAL, &mut always(THE_EARLIEST));

            let announce = trickle.poll(
                A_TIME_IN_THE_SECOND_INTERVAL + 50,
                &mut always(THE_EARLIEST),
            );

            assert!(announce);
        }
    }

    mod in_an_interval_of_imin {
        use super::*;

        #[test]
        fn it_does_not_call_random() {
            let mut trickle = a_trickle();
            let mut calls = 0;
            let mut counting = || {
                calls += 1;
                THE_EARLIEST
            };

            trickle.reset(A_START + 20, &mut counting);

            assert_eq!(calls, 0);
        }

        #[test]
        fn it_keeps_the_fire_time() {
            let mut trickle = a_trickle();

            trickle.reset(A_START + 20, &mut always(A_LITTLE_LATE));

            assert_eq!(trickle.next_deadline(), THE_FIRST_FIRE_TIME);
        }

        #[test]
        fn it_keeps_the_announces_it_heard() {
            let mut trickle = a_trickle();
            hear(&mut trickle, 3);
            trickle.reset(A_START + 20, &mut always(THE_EARLIEST));

            let announce = trickle.poll(THE_FIRST_FIRE_TIME, &mut always(THE_EARLIEST));

            assert!(!announce);
        }
    }
}

/// Starts at A_START, firing at THE_FIRST_FIRE_TIME and ending at THE_FIRST_END.
fn a_trickle() -> Trickle {
    Trickle::start(A_SETTINGS, A_START, &mut always(THE_EARLIEST))
}

fn a_trickle_that_announced() -> Trickle {
    let mut trickle = a_trickle();
    trickle.poll(THE_FIRST_FIRE_TIME, &mut always(THE_EARLIEST));
    trickle
}

/// Starts its second interval, of 202 ms, at THE_FIRST_END, firing at
/// THE_SECOND_FIRE_TIME.
fn a_trickle_in_its_second_interval() -> Trickle {
    let mut trickle = a_trickle_that_announced();
    trickle.poll(THE_FIRST_END, &mut always(THE_EARLIEST));
    trickle
}

fn hear(trickle: &mut Trickle, announces: usize) {
    for _ in 0..announces {
        trickle.heard();
    }
}

fn always(number: u64) -> impl FnMut() -> u64 {
    move || number
}

fn copied<T: Copy + Clone + Eq + core::fmt::Debug>(value: T) -> T {
    value
}
