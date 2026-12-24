use core::ops::Range;

use crate::layout::Layout;
use crate::row::{MAX_PIECES, Row};

pub const PACKET_SIZE: usize = 255;
pub const VERSION: u8 = 1;

const HEADER_BYTES: Range<usize> = 0..4;
const ID_BYTES: Range<usize> = 4..12;
const MASK_BYTES: Range<usize> = 12..28;
const PIECE_BYTES: Range<usize> = 28..251;
const CHECKSUMMED_BYTES: Range<usize> = 0..251;
const CHECKSUM_BYTES: Range<usize> = 251..255;

const VERSION_SHIFT: u32 = 29;
const TYPE_SHIFT: u32 = 26;
const BLOCK_SHIFT: u32 = 20;
const TYPE_BITS: u32 = 0b111;
const BLOCK_BITS: u32 = 0b11_1111;
const LENGTH_BITS: u32 = 0xF_FFFF;

const DATA_TYPE: u32 = 0;
const DATA_HEADER: u32 = (VERSION as u32) << VERSION_SHIFT | DATA_TYPE << TYPE_SHIFT;

type Bytes = [u8; PACKET_SIZE];

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct Packet {
    pub id: [u8; 8],
    pub layout: Layout,
    pub block: usize,
    pub row: Row,
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Rejected {
    WrongSize,
    BadChecksum,
    UnknownVersion,
    WrongType,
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
        let header = u32::from_be_bytes(field(bytes, HEADER_BYTES));
        check_header(header)?;
        read_contents(bytes, header)
    }

    fn unsealed(&self) -> Bytes {
        let mut bytes = [0; PACKET_SIZE];
        bytes[HEADER_BYTES].copy_from_slice(&self.header().to_be_bytes());
        bytes[ID_BYTES].copy_from_slice(&self.id);
        bytes[MASK_BYTES].copy_from_slice(&self.row.mask.to_be_bytes());
        bytes[PIECE_BYTES].copy_from_slice(&self.row.data);
        bytes
    }

    // Our own senders only build packets from a layout for 1 byte to 1 MiB,
    // and for one of its blocks, so the block number fits 6 bits and the
    // length less one fits 20.
    fn header(&self) -> u32 {
        let block = (self.block as u32) << BLOCK_SHIFT;
        let length_field = (self.layout.length() - 1) as u32;
        DATA_HEADER | block | length_field
    }
}

fn check_checksum(bytes: &Bytes) -> Result<(), Rejected> {
    let stored = u32::from_be_bytes(field(bytes, CHECKSUM_BYTES));
    let matches = stored == checksum_of(bytes);
    matches.then_some(()).ok_or(Rejected::BadChecksum)
}

fn check_header(header: u32) -> Result<(), Rejected> {
    let known_version = header >> VERSION_SHIFT == VERSION as u32;
    known_version.then_some(()).ok_or(Rejected::UnknownVersion)?;
    let data = (header >> TYPE_SHIFT) & TYPE_BITS == DATA_TYPE;
    data.then_some(()).ok_or(Rejected::WrongType)
}

fn read_contents(bytes: &Bytes, header: u32) -> Result<Packet, Rejected> {
    let layout = read_layout(header);
    let (block, pieces) = read_block(header, &layout)?;
    let row = Row { mask: read_mask(bytes, pieces)?, data: field(bytes, PIECE_BYTES) };
    Ok(Packet { id: field(bytes, ID_BYTES), layout, block, row })
}

fn read_layout(header: u32) -> Layout {
    let length = (header & LENGTH_BITS) as usize + 1;
    Layout::for_length(length).expect("every length field holds a valid length")
}

fn read_block(header: u32, layout: &Layout) -> Result<(usize, usize), Rejected> {
    let block = ((header >> BLOCK_SHIFT) & BLOCK_BITS) as usize;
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
