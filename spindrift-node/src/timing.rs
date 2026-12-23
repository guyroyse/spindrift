use std::thread;
use std::time::{Duration, Instant};

/// Spaces sends evenly at a fixed rate. Each wait aims at the next slot on a
/// fixed schedule, so time spent sending doesn't make the rate drift.
pub struct Pace {
    interval: Duration,
    next: Instant,
}

impl Pace {
    pub fn per_second(rate: u32) -> Pace {
        Pace { interval: Duration::from_secs(1) / rate, next: Instant::now() }
    }

    pub fn wait(&mut self) {
        self.next += self.interval;
        thread::sleep(self.next.saturating_duration_since(Instant::now()));
    }
}

/// Says when it's time to log again.
pub struct Every {
    interval: Duration,
    last: Instant,
}

impl Every {
    pub fn seconds(seconds: u64) -> Every {
        Every { interval: Duration::from_secs(seconds), last: Instant::now() }
    }

    pub fn due(&mut self) -> bool {
        if self.last.elapsed() < self.interval {
            return false;
        }
        self.last = Instant::now();
        true
    }
}
