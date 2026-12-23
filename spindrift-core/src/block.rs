use crate::row::{MAX_PIECES, PIECE_SIZE, Row};

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Added {
    Useful,
    Redundant,
    OutOfRange,
}

/// Row `i`, when held, has `i` as its lowest mask bit. Once the block is
/// complete, row `i` holds exactly piece `i`.
pub struct Block {
    rows: [Row; MAX_PIECES],
    pieces: usize,
    rank: usize,
}

impl Block {
    pub fn new(pieces: usize) -> Block {
        assert!((1..=MAX_PIECES).contains(&pieces), "pieces out of range");
        Block { rows: [Row::EMPTY; MAX_PIECES], pieces, rank: 0 }
    }

    pub fn pieces(&self) -> usize {
        self.pieces
    }

    pub fn rank(&self) -> usize {
        self.rank
    }

    pub fn is_complete(&self) -> bool {
        self.rank == self.pieces
    }

    pub fn add(&mut self, row: Row) -> Added {
        if row.mask & !self.mask_in_range() != 0 {
            return Added::OutOfRange;
        }
        match self.reduce(row) {
            Some(reduced) => self.store(reduced),
            None => Added::Redundant,
        }
    }

    pub fn piece(&self, index: usize) -> Option<&[u8; PIECE_SIZE]> {
        let readable = self.is_complete() && index < self.pieces;
        readable.then(|| &self.rows[index].data)
    }

    pub fn mix(&self, choice: u128) -> Option<Row> {
        let mut mixed = Row::EMPTY;
        for (index, row) in self.rows.iter().enumerate() {
            if names(choice, index) {
                mixed ^= row;
            }
        }
        (!mixed.is_empty()).then_some(mixed)
    }

    fn mask_in_range(&self) -> u128 {
        u128::MAX >> (MAX_PIECES - self.pieces)
    }

    fn reduce(&self, mut row: Row) -> Option<Row> {
        while !row.is_empty() {
            let held = &self.rows[lowest_bit(row.mask)];
            if held.is_empty() {
                return Some(row);
            }
            row ^= held;
        }
        None
    }

    fn store(&mut self, row: Row) -> Added {
        self.rows[lowest_bit(row.mask)] = row;
        self.rank += 1;
        if self.is_complete() {
            self.back_substitute();
        }
        Added::Useful
    }

    /// Works from the last row up, so every higher row is already a plain
    /// piece by the time a lower row cancels it out.
    fn back_substitute(&mut self) {
        for index in (0..self.pieces).rev() {
            let mut row = self.rows[index];
            for higher in index + 1..self.pieces {
                if names(row.mask, higher) {
                    row ^= &self.rows[higher];
                }
            }
            self.rows[index] = row;
        }
    }
}

fn names(mask: u128, index: usize) -> bool {
    mask >> index & 1 == 1
}

fn lowest_bit(mask: u128) -> usize {
    mask.trailing_zeros() as usize
}

#[cfg(test)]
mod tests;
