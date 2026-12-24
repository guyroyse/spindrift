#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct Settings {
    pub imin: u64,
    pub imax: u64,
    pub k: u32,
}

/// One file's announce timer, after RFC 6206. Times are milliseconds since
/// any epoch the caller picks.
pub struct Trickle {
    settings: Settings,
    interval: u64,
    began: u64,
    fire_time: u64,
    decided: bool,
    heard: u32,
}

impl Trickle {
    pub fn start(settings: Settings, now: u64, random: &mut impl FnMut() -> u64) -> Trickle {
        check(settings);
        Trickle {
            settings,
            interval: settings.imin,
            began: now,
            fire_time: fire_time(now, settings.imin, random()),
            decided: false,
            heard: 0,
        }
    }

    pub fn heard(&mut self) {
        self.heard = self.heard.saturating_add(1);
    }

    pub fn poll(&mut self, now: u64, random: &mut impl FnMut() -> u64) -> bool {
        let announce = self.decide(now);
        if now >= self.end() {
            let doubled = self.interval.saturating_mul(2).min(self.settings.imax);
            self.begin(now, doubled, random);
        }
        announce
    }

    pub fn reset(&mut self, now: u64, random: &mut impl FnMut() -> u64) {
        if self.interval > self.settings.imin {
            self.begin(now, self.settings.imin, random);
        }
    }

    pub fn next_deadline(&self) -> u64 {
        if self.decided { self.end() } else { self.fire_time }
    }

    pub fn interval(&self) -> u64 {
        self.interval
    }

    fn begin(&mut self, now: u64, interval: u64, random: &mut impl FnMut() -> u64) {
        self.interval = interval;
        self.began = now;
        self.fire_time = fire_time(now, interval, random());
        self.decided = false;
        self.heard = 0;
    }

    fn decide(&mut self, now: u64) -> bool {
        if self.decided || now < self.fire_time {
            return false;
        }
        self.decided = true;
        self.heard < self.settings.k
    }

    fn end(&self) -> u64 {
        self.began.saturating_add(self.interval)
    }
}

fn fire_time(began: u64, interval: u64, random: u64) -> u64 {
    let first_half = interval / 2;
    began.saturating_add(first_half + random % (interval - first_half))
}

fn check(settings: Settings) {
    assert!(settings.imin >= 1, "imin must be at least 1 ms");
    assert!(settings.imax >= settings.imin, "imax must not be below imin");
    assert!(settings.k >= 1, "k must be at least 1");
}

#[cfg(test)]
mod tests;
