use alloc::vec::Vec;

use sha2::{Digest, Sha256};

use crate::block::{Added, Block};
use crate::layout::Layout;
use crate::packet::Packet;
use crate::row::Row;

#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
pub struct Key {
    pub hash: [u8; 32],
    pub length: usize,
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum NotRebuilt {
    Incomplete,
    Corrupt,
}

/// The blocks live on the heap, since each one is about 29 KB.
pub struct Transfer {
    hash: [u8; 32],
    layout: Layout,
    blocks: Vec<Block>,
    next_turn: Option<usize>,
}

impl Key {
    pub fn id(&self) -> [u8; 8] {
        self.hash[..8].try_into().expect("a hash is longer than an id")
    }
}

impl Transfer {
    pub fn sending(file: &[u8]) -> Option<Transfer> {
        let layout = Layout::for_length(file.len())?;
        let mut transfer = Transfer::new(hash_of(file), layout);
        transfer.hold_every_piece_of(file);
        Some(transfer)
    }

    pub fn receiving(key: Key) -> Option<Transfer> {
        let layout = Layout::for_length(key.length)?;
        Some(Transfer::new(key.hash, layout))
    }

    pub fn key(&self) -> Key {
        Key { hash: self.hash, length: self.layout.length() }
    }

    pub fn pieces(&self) -> usize {
        self.blocks.iter().map(Block::pieces).sum()
    }

    pub fn rank(&self) -> usize {
        self.blocks.iter().map(Block::rank).sum()
    }

    pub fn is_complete(&self) -> bool {
        self.blocks.iter().all(Block::is_complete)
    }

    pub fn needed_blocks(&self) -> u64 {
        self.blocks
            .iter()
            .enumerate()
            .filter(|(_, block)| !block.is_complete())
            .fold(0, |needed, (index, _)| needed | (1 << index))
    }

    pub fn receive(&mut self, packet: &Packet) -> Added {
        if !self.belongs_here(packet) {
            return Added::OutOfRange;
        }
        match self.blocks.get_mut(packet.block) {
            Some(block) => block.add(packet.row),
            None => Added::OutOfRange,
        }
    }

    pub fn next_packet(
        &mut self,
        wanted: u64,
        random: &mut impl FnMut() -> u128,
    ) -> Option<Packet> {
        let turn = self.next_turn.unwrap_or_else(|| self.block_chosen_by(random()));
        let block = self.first_sendable_from(turn, wanted)?;
        self.next_turn = Some(block + 1);
        let row = self.mix(block, random())?;
        Some(Packet { id: self.key().id(), layout: self.layout, block, row })
    }

    pub fn rebuild(&self) -> Result<Vec<u8>, NotRebuilt> {
        if !self.is_complete() {
            return Err(NotRebuilt::Incomplete);
        }
        let file = self.joined_pieces();
        if hash_of(&file) != self.hash {
            return Err(NotRebuilt::Corrupt);
        }
        Ok(file)
    }

    fn new(hash: [u8; 32], layout: Layout) -> Transfer {
        let blocks = (0..layout.blocks())
            .filter_map(|block| layout.pieces_in(block))
            .map(Block::new)
            .collect();
        Transfer { hash, layout, blocks, next_turn: None }
    }

    fn belongs_here(&self, packet: &Packet) -> bool {
        let key = self.key();
        packet.id == key.id() && packet.layout.length() == key.length
    }

    fn hold_every_piece_of(&mut self, file: &[u8]) {
        for (index, block) in self.blocks.iter_mut().enumerate() {
            for piece in 0..block.pieces() {
                if let Some(bytes) = self.layout.piece_bytes(index, piece) {
                    block.add(Row::plain(piece, &file[bytes]));
                }
            }
        }
    }

    fn block_chosen_by(&self, number: u128) -> usize {
        (number % self.blocks.len() as u128) as usize
    }

    /// Wraps past the last block, so a turn may start one past the end.
    fn first_sendable_from(&self, start: usize, wanted: u64) -> Option<usize> {
        (0..self.blocks.len())
            .map(|offset| (start + offset) % self.blocks.len())
            .find(|&block| wanted & (1 << block) != 0 && self.blocks[block].rank() > 0)
    }

    /// A choice that names only rows the block lacks mixes nothing, so it
    /// falls back to mixing every row rather than asking for another number.
    fn mix(&self, block: usize, choice: u128) -> Option<Row> {
        let block = &self.blocks[block];
        block.mix(choice).or_else(|| block.mix(u128::MAX))
    }

    fn joined_pieces(&self) -> Vec<u8> {
        let mut file: Vec<u8> = self
            .blocks
            .iter()
            .flat_map(|block| (0..block.pieces()).filter_map(|piece| block.piece(piece)))
            .flatten()
            .copied()
            .collect();
        file.truncate(self.layout.length());
        file
    }
}

fn hash_of(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}

#[cfg(test)]
mod tests;
