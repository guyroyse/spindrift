//! Random linear coding over GF(2): every packet is the XOR of some pieces of a block,
//! plus a mask with one bit per piece saying which ones.

pub const MAX_PIECES: usize = 128;
pub const PIECE: usize = 196;

#[derive(Clone, Copy)]
pub struct Packet {
    pub mask: u128,
    pub data: [u8; PIECE],
}

impl Packet {
    const EMPTY: Packet = Packet { mask: 0, data: [0; PIECE] };

    fn xor(&mut self, other: &Packet) {
        self.mask ^= other.mask;
        for (a, b) in self.data.iter_mut().zip(&other.data) {
            *a ^= b;
        }
    }
}

/// Holds what a node knows about one block. Row `i`, if present, has `i` as its lowest set bit.
pub struct Block {
    rows: [Packet; MAX_PIECES],
    pieces: usize,
    rank: usize,
}

impl Block {
    pub fn empty(pieces: usize) -> Block {
        assert!((1..=MAX_PIECES).contains(&pieces));
        Block { rows: [Packet::EMPTY; MAX_PIECES], pieces, rank: 0 }
    }

    /// Loads up to MAX_PIECES * PIECE bytes. The last piece is padded with zeros.
    pub fn from_bytes(bytes: &[u8]) -> Block {
        let mut block = Block::empty(bytes.len().div_ceil(PIECE));
        for (i, chunk) in bytes.chunks(PIECE).enumerate() {
            block.rows[i].mask = 1 << i;
            block.rows[i].data[..chunk.len()].copy_from_slice(chunk);
        }
        block.rank = block.pieces;
        block
    }

    /// Mixes the rows chosen by `choice`. Works at any time, finished or not.
    /// Returns None if `choice` picked no rows we hold; try another random choice.
    pub fn mix(&self, choice: u128) -> Option<Packet> {
        let mut out = Packet::EMPTY;
        for (i, row) in self.rows.iter().enumerate() {
            if row.mask != 0 && choice >> i & 1 == 1 {
                out.xor(row);
            }
        }
        (out.mask != 0).then_some(out)
    }

    /// Returns true if the packet taught us something new.
    pub fn add(&mut self, mut packet: Packet) -> bool {
        if self.pieces < MAX_PIECES && packet.mask >> self.pieces != 0 {
            return false;
        }
        while packet.mask != 0 {
            let i = packet.mask.trailing_zeros() as usize;
            if self.rows[i].mask == 0 {
                self.rows[i] = packet;
                self.rank += 1;
                return true;
            }
            packet.xor(&self.rows[i]);
        }
        false
    }

    pub fn is_complete(&self) -> bool {
        self.rank == self.pieces
    }

    /// Back-substitutes so that row `i` holds exactly piece `i`.
    pub fn solve(&mut self) -> bool {
        if !self.is_complete() {
            return false;
        }
        for i in (0..self.pieces).rev() {
            let mut row = self.rows[i];
            for j in i + 1..self.pieces {
                if row.mask >> j & 1 == 1 {
                    row.xor(&self.rows[j]);
                }
            }
            self.rows[i] = row;
        }
        true
    }

    /// Only meaningful after `solve` has returned true.
    pub fn piece(&self, i: usize) -> &[u8; PIECE] {
        &self.rows[i].data
    }

    pub fn rank(&self) -> usize {
        self.rank
    }
}