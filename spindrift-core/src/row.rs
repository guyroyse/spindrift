use core::ops::BitXorAssign;

pub const PIECE_SIZE: usize = 223;
pub const MAX_PIECES: usize = 128;

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct Row {
    pub mask: u128,
    pub data: [u8; PIECE_SIZE],
}

impl Row {
    pub const EMPTY: Row = Row { mask: 0, data: [0; PIECE_SIZE] };

    pub fn plain(index: usize, bytes: &[u8]) -> Row {
        assert!(index < MAX_PIECES, "piece index out of range");
        assert!(bytes.len() <= PIECE_SIZE, "piece is too long");

        let mut data = [0; PIECE_SIZE];
        data[..bytes.len()].copy_from_slice(bytes);
        Row { mask: 1 << index, data }
    }

    pub fn is_empty(&self) -> bool {
        self.mask == 0
    }
}

impl BitXorAssign<&Row> for Row {
    fn bitxor_assign(&mut self, other: &Row) {
        self.mask ^= other.mask;
        for (byte, other_byte) in self.data.iter_mut().zip(other.data) {
            *byte ^= other_byte;
        }
    }
}

#[cfg(test)]
mod tests;
