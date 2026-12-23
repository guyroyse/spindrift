use core::ops::Range;

use crate::layout::Layout;
use crate::row::{MAX_PIECES, Row};

pub const PACKET_SIZE: usize = 255;
pub const VERSION: u8 = 1;

const VERSION_BYTE: usize = 0;
const HASH_BYTES: Range<usize> = 1..33;
const LENGTH_BYTES: Range<usize> = 33..37;
const BLOCK_BYTES: Range<usize> = 37..39;
const MASK_BYTES: Range<usize> = 39..55;
const PIECE_BYTES: Range<usize> = 55..251;
const CHECKSUMMED_BYTES: Range<usize> = 0..251;
const CHECKSUM_BYTES: Range<usize> = 251..255;

type Bytes = [u8; PACKET_SIZE];

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct Packet {
    pub hash: [u8; 32],
    pub layout: Layout,
    pub block: usize,
    pub row: Row,
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Rejected {
    WrongSize,
    BadChecksum,
    UnknownVersion,
    BadLength,
    BlockOutOfRange,
    EmptyMask,
    MaskOutOfRange,
}

impl Packet {
    pub fn encode(&self) -> Bytes {
        let mut bytes = self.unsealed();
        let checksum = checksum_of(&bytes);
        bytes[CHECKSUM_BYTES].copy_from_slice(&checksum.to_be_bytes());
        bytes
    }

    pub fn decode(bytes: &[u8]) -> Result<Packet, Rejected> {
        let bytes: &Bytes = bytes.try_into().map_err(|_| Rejected::WrongSize)?;
        check_checksum(bytes)?;
        check_version(bytes)?;
        read_contents(bytes)
    }

    // Our own senders only build packets for files of at most 1 MiB, so the
    // length fits a u32 and the block number fits a u16.
    fn unsealed(&self) -> Bytes {
        let mut bytes = [0; PACKET_SIZE];
        bytes[VERSION_BYTE] = VERSION;
        bytes[HASH_BYTES].copy_from_slice(&self.hash);
        bytes[LENGTH_BYTES].copy_from_slice(&(self.layout.length() as u32).to_be_bytes());
        bytes[BLOCK_BYTES].copy_from_slice(&(self.block as u16).to_be_bytes());
        bytes[MASK_BYTES].copy_from_slice(&self.row.mask.to_be_bytes());
        bytes[PIECE_BYTES].copy_from_slice(&self.row.data);
        bytes
    }
}

fn check_checksum(bytes: &Bytes) -> Result<(), Rejected> {
    let stored = u32::from_be_bytes(field(bytes, CHECKSUM_BYTES));
    let matches = stored == checksum_of(bytes);
    matches.then_some(()).ok_or(Rejected::BadChecksum)
}

fn check_version(bytes: &Bytes) -> Result<(), Rejected> {
    let known = bytes[VERSION_BYTE] == VERSION;
    known.then_some(()).ok_or(Rejected::UnknownVersion)
}

fn read_contents(bytes: &Bytes) -> Result<Packet, Rejected> {
    let layout = read_layout(bytes)?;
    let (block, pieces) = read_block(bytes, &layout)?;
    let row = Row { mask: read_mask(bytes, pieces)?, data: field(bytes, PIECE_BYTES) };
    Ok(Packet { hash: field(bytes, HASH_BYTES), layout, block, row })
}

fn read_layout(bytes: &Bytes) -> Result<Layout, Rejected> {
    let length = u32::from_be_bytes(field(bytes, LENGTH_BYTES));
    Layout::for_length(length as usize).ok_or(Rejected::BadLength)
}

fn read_block(bytes: &Bytes, layout: &Layout) -> Result<(usize, usize), Rejected> {
    let block = u16::from_be_bytes(field(bytes, BLOCK_BYTES)) as usize;
    let pieces = layout.pieces_in(block).ok_or(Rejected::BlockOutOfRange)?;
    Ok((block, pieces))
}

fn read_mask(bytes: &Bytes, pieces: usize) -> Result<u128, Rejected> {
    let mask = u128::from_be_bytes(field(bytes, MASK_BYTES));
    let pieces_mask = u128::MAX >> (MAX_PIECES - pieces);
    if mask == 0 {
        return Err(Rejected::EmptyMask);
    }
    if mask & !pieces_mask != 0 {
        return Err(Rejected::MaskOutOfRange);
    }
    Ok(mask)
}

fn checksum_of(bytes: &Bytes) -> u32 {
    crc32fast::hash(&bytes[CHECKSUMMED_BYTES])
}

fn field<const N: usize>(bytes: &Bytes, range: Range<usize>) -> [u8; N] {
    bytes[range].try_into().expect("field ranges match their sizes")
}

#[cfg(test)]
mod tests;
