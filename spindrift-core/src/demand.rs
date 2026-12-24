use alloc::vec::Vec;

use crate::transfer::Key;

const BLOCKS: usize = 64;

/// Files are kept in the order they became in demand, and a file drops out
/// once none of its blocks is in demand, so memory follows what's wanted now.
pub struct Demand {
    hold: u64,
    wanted: Vec<Wanted>,
}

struct Wanted {
    key: Key,
    expiries: [u64; BLOCKS],
}

impl Demand {
    pub fn new(hold: u64) -> Demand {
        Demand { hold, wanted: Vec::new() }
    }

    pub fn request(&mut self, key: Key, blocks: u64, now: u64) {
        self.forget_expired(now);
        let until = now.saturating_add(self.hold);
        self.wanted_for(key).hold_until(blocks, until);
    }

    pub fn blocks(&self, key: &Key, now: u64) -> u64 {
        match self.wanted.iter().find(|wanted| wanted.key == *key) {
            Some(wanted) => wanted.blocks_at(now),
            None => 0,
        }
    }

    pub fn files(&self, now: u64) -> Vec<Key> {
        self.wanted
            .iter()
            .filter(|wanted| wanted.in_demand_at(now))
            .map(|wanted| wanted.key)
            .collect()
    }

    fn forget_expired(&mut self, now: u64) {
        self.wanted.retain(|wanted| wanted.in_demand_at(now));
    }

    fn wanted_for(&mut self, key: Key) -> &mut Wanted {
        let position = match self.wanted.iter().position(|wanted| wanted.key == key) {
            Some(position) => position,
            None => {
                self.wanted.push(Wanted { key, expiries: [0; BLOCKS] });
                self.wanted.len() - 1
            }
        };
        &mut self.wanted[position]
    }
}

impl Wanted {
    fn hold_until(&mut self, blocks: u64, until: u64) {
        for block in named(blocks) {
            self.expiries[block] = self.expiries[block].max(until);
        }
    }

    fn blocks_at(&self, now: u64) -> u64 {
        (0..BLOCKS)
            .filter(|&block| self.expiries[block] > now)
            .fold(0, |blocks, block| blocks | 1 << block)
    }

    fn in_demand_at(&self, now: u64) -> bool {
        self.blocks_at(now) != 0
    }
}

fn named(blocks: u64) -> impl Iterator<Item = usize> {
    (0..BLOCKS).filter(move |&block| blocks & 1 << block != 0)
}

#[cfg(test)]
mod tests;
