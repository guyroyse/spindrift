use core::ops::Range;

use crate::row::{MAX_PIECES, PIECE_SIZE};

pub const MAX_FILE_LENGTH: usize = 1 << 20;

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct Layout {
    length: usize,
}

impl Layout {
    pub fn for_length(length: usize) -> Option<Layout> {
        let allowed = (1..=MAX_FILE_LENGTH).contains(&length);
        allowed.then_some(Layout { length })
    }

    pub fn length(&self) -> usize {
        self.length
    }

    pub fn blocks(&self) -> usize {
        self.pieces().div_ceil(MAX_PIECES)
    }

    pub fn pieces_in(&self, block: usize) -> Option<usize> {
        let larger = block < self.larger_blocks();
        (block < self.blocks()).then(|| self.smaller_block_pieces() + usize::from(larger))
    }

    pub fn piece_bytes(&self, block: usize, piece: usize) -> Option<Range<usize>> {
        let pieces = self.pieces_in(block)?;
        (piece < pieces).then(|| self.bytes_of(self.first_piece_of(block) + piece))
    }

    fn pieces(&self) -> usize {
        self.length.div_ceil(PIECE_SIZE)
    }

    fn smaller_block_pieces(&self) -> usize {
        self.pieces() / self.blocks()
    }

    fn larger_blocks(&self) -> usize {
        self.pieces() % self.blocks()
    }

    fn first_piece_of(&self, block: usize) -> usize {
        block * self.smaller_block_pieces() + block.min(self.larger_blocks())
    }

    fn bytes_of(&self, piece: usize) -> Range<usize> {
        let start = piece * PIECE_SIZE;
        let end = (start + PIECE_SIZE).min(self.length);
        start..end
    }
}

#[cfg(test)]
mod tests;
