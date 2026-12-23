use std::time::{Duration, Instant};

/// Spaces sends evenly at a fixed rate. Each slot is on a fixed schedule, so
/// time spent receiving doesn't make the rate drift. A node that falls behind
/// starts the schedule again from now, rather than sending a burst.
pub struct Pace {
    interval: Duration,
    next: Instant,
}

impl Pace {
    pub fn per_second(rate: u32) -> Pace {
        Pace { interval: Duration::from_secs(1) / rate, next: Instant::now() }
    }

    /// How long until the next send is due: zero once it is.
    pub fn remaining(&self) -> Duration {
        self.next.saturating_duration_since(Instant::now())
    }

    pub fn advance(&mut self) {
        self.next = (self.next + self.interval).max(Instant::now());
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
