use super::*;
use crate::layout::MAX_FILE_LENGTH;
use crate::row::{MAX_PIECES, PIECE_SIZE};

const AN_ID: [u8; 8] = [0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08];

const A_PIECE: [u8; PIECE_SIZE] = counting_from(0x40);
const ANOTHER_PIECE: [u8; PIECE_SIZE] = counting_from(0x90);

const A_MASK: u128 = 0x0123_4567_89AB_CDEF_FEDC_BA98_7654_3210;
const ANOTHER_MASK: u128 = 0x0000_0000_0000_0001_0000_0000_0000_0003;
const EVERY_BIT: u128 = u128::MAX;
const TOP_BIT: u128 = 1 << 127;
const NO_BITS: u128 = 0;
const ONLY_PIECE_ZERO: u128 = 0b1;

const A_LENGTH: usize = 1_000_000;
const A_BLOCK: usize = 35;

/// Version 1, type 0, block 35 and a length of 1,000,000, worked out by hand.
const A_HEADER_WORD: [u8; 4] = [0x22, 0x3F, 0x42, 0x3F];
const A_HEADER_WORD_OF_ONLY_THE_VERSION: [u8; 4] = [0x20, 0x00, 0x00, 0x00];
const A_HEADER_WORD_WITH_A_LENGTH_FIELD_OF_ALL_ONES: [u8; 4] = [0x20, 0x0F, 0xFF, 0xFF];
const A_HEADER_WORD_FOR_BLOCK_SIXTEEN_OF_THE_MAXIMUM_FILE: [u8; 4] = [0x21, 0x0F, 0xFF, 0xFF];
const A_MASK_FIELD_OF_ONLY_PIECE_ZERO: [u8; 16] = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1];

const THE_SMALLEST_LENGTH_FIELD: u32 = 0;
const THE_LARGEST_LENGTH_FIELD: u32 = 0xF_FFFF;
const ONE_BYTE_LONG: usize = 1;

const BLOCK_SIXTEEN: usize = 16;
const BLOCKS_IN_THE_MAXIMUM_FILE: usize = 37;
const LAST_BLOCK_OF_THE_MAXIMUM_FILE: usize = 36;
const THE_LARGEST_BLOCK_NUMBER: usize = 63;

const AN_UNKNOWN_VERSION: u32 = 2;
const TYPE_ONE: u32 = 1;
const TYPE_FOUR: u32 = 4;

const THREE_PIECES_LENGTH_FIELD: u32 = (3 * PIECE_SIZE - 1) as u32;
const THREE_PIECES: u128 = 0b111;
const FOUR_PIECES: u128 = 0b1111;
const ONE_FULL_BLOCK_LONG: usize = MAX_PIECES * PIECE_SIZE;

const HEADER_WORD_BYTES: core::ops::Range<usize> = 0..4;
const MASK_BYTES: core::ops::Range<usize> = 12..28;
const CHECKSUMMED_BYTES: core::ops::Range<usize> = 0..251;
const CHECKSUM_BYTES: core::ops::Range<usize> = 251..255;
const LAST_DATA_BYTE: usize = 250;
const FIRST_BYTE: usize = 0;
const A_VERSION_BIT_OF_THE_FIRST_BYTE: u8 = 0x40;

const A_HEADER: Header = Header {
    version: 1,
    kind: 0,
    block: A_BLOCK as u32,
    length_field: (A_LENGTH - 1) as u32,
};

const A_RAW_PACKET: RawPacket = RawPacket {
    header: A_HEADER_WORD,
    id: AN_ID,
    mask: A_MASK,
    data: A_PIECE,
};

const ANOTHER_RAW_PACKET: RawPacket = RawPacket {
    mask: ANOTHER_MASK,
    data: ANOTHER_PIECE,
    ..A_RAW_PACKET
};

fn a_packet() -> Packet {
    Packet {
        id: AN_ID,
        layout: layout_of(A_LENGTH),
        block: A_BLOCK,
        row: Row { mask: A_MASK, data: A_PIECE },
    }
}

fn another_packet() -> Packet {
    Packet {
        row: Row { mask: ANOTHER_MASK, data: ANOTHER_PIECE },
        ..a_packet()
    }
}

fn a_full_block_packet() -> Packet {
    Packet {
        id: AN_ID,
        layout: layout_of(ONE_FULL_BLOCK_LONG),
        block: 0,
        row: Row { mask: EVERY_BIT, data: A_PIECE },
    }
}

fn layout_of(length: usize) -> Layout {
    Layout::for_length(length).unwrap()
}

/// The header word's fields, before they're packed into 32 bits.
#[derive(Copy, Clone)]
struct Header {
    version: u32,
    kind: u32,
    block: u32,
    length_field: u32,
}

impl Header {
    const fn bytes(&self) -> [u8; 4] {
        let word = self.version << 29 | self.kind << 26 | self.block << 20 | self.length_field;
        word.to_be_bytes()
    }
}

#[derive(Copy, Clone)]
struct RawPacket {
    header: [u8; 4],
    id: [u8; 8],
    mask: u128,
    data: [u8; PIECE_SIZE],
}

impl RawPacket {
    fn sealed(&self) -> [u8; 255] {
        let mut bytes = self.unsealed();
        let checksum = crc32fast::hash(&bytes[CHECKSUMMED_BYTES]);
        bytes[CHECKSUM_BYTES].copy_from_slice(&checksum.to_be_bytes());
        bytes
    }

    fn unsealed(&self) -> [u8; 255] {
        let mut bytes = [0; 255];
        bytes[0..4].copy_from_slice(&self.header);
        bytes[4..12].copy_from_slice(&self.id);
        bytes[12..28].copy_from_slice(&self.mask.to_be_bytes());
        bytes[28..251].copy_from_slice(&self.data);
        bytes
    }
}

const fn counting_from(start: u8) -> [u8; PIECE_SIZE] {
    let mut bytes = [0; PIECE_SIZE];
    let mut index = 0;
    while index < PIECE_SIZE {
        bytes[index] = start.wrapping_add(index as u8);
        index += 1;
    }
    bytes
}

mod packet_size {
    use super::*;

    #[test]
    fn it_is_255_bytes() {
        assert_eq!(PACKET_SIZE, 255);
    }
}

mod version {
    use super::*;

    #[test]
    fn it_is_one() {
        assert_eq!(VERSION, 1);
    }
}

mod encode {
    use super::*;

    #[test]
    fn it_writes_each_field_at_its_offset_and_seals_it_with_a_checksum() {
        let packet = a_packet();

        let bytes = packet.encode();

        assert_eq!(bytes, A_RAW_PACKET.sealed());
    }

    #[test]
    fn it_packs_the_version_type_block_and_length_less_one_into_a_big_endian_header_word() {
        let packet = a_packet();

        let bytes = packet.encode();

        assert_eq!(bytes[HEADER_WORD_BYTES], A_HEADER_WORD);
    }

    mod with_block_zero_of_a_one_byte_file {
        use super::*;

        #[test]
        fn it_writes_a_header_word_of_only_the_version() {
            let packet = Packet { layout: layout_of(ONE_BYTE_LONG), block: 0, ..a_packet() };

            let bytes = packet.encode();

            assert_eq!(bytes[HEADER_WORD_BYTES], A_HEADER_WORD_OF_ONLY_THE_VERSION);
        }
    }

    mod with_block_zero_of_a_file_of_the_maximum_length {
        use super::*;

        #[test]
        fn it_writes_a_length_field_of_all_ones() {
            let packet = Packet { layout: layout_of(MAX_FILE_LENGTH), block: 0, ..a_packet() };

            let bytes = packet.encode();

            assert_eq!(bytes[HEADER_WORD_BYTES], A_HEADER_WORD_WITH_A_LENGTH_FIELD_OF_ALL_ONES);
        }
    }

    mod with_block_sixteen {
        use super::*;

        #[test]
        fn it_sets_the_lowest_bit_of_the_first_byte() {
            let packet = Packet {
                layout: layout_of(MAX_FILE_LENGTH),
                block: BLOCK_SIXTEEN,
                ..a_packet()
            };

            let bytes = packet.encode();

            assert_eq!(
                bytes[HEADER_WORD_BYTES],
                A_HEADER_WORD_FOR_BLOCK_SIXTEEN_OF_THE_MAXIMUM_FILE
            );
        }
    }

    mod with_only_piece_zero_in_its_mask {
        use super::*;

        #[test]
        fn it_sets_only_the_lowest_bit_of_byte_27() {
            let packet = Packet { row: Row { mask: ONLY_PIECE_ZERO, data: A_PIECE }, ..a_packet() };

            let bytes = packet.encode();

            assert_eq!(bytes[MASK_BYTES], A_MASK_FIELD_OF_ONLY_PIECE_ZERO);
        }
    }

    mod with_two_packets_that_differ_only_in_their_row {
        use super::*;

        #[test]
        fn it_writes_different_checksums() {
            let packet = a_packet();
            let remixed = another_packet();

            let bytes = packet.encode();
            let remixed_bytes = remixed.encode();

            assert_ne!(bytes[CHECKSUM_BYTES], remixed_bytes[CHECKSUM_BYTES]);
        }

        #[test]
        fn it_seals_the_remixed_packet_with_the_checksum_of_its_own_bytes() {
            let remixed = another_packet();

            let bytes = remixed.encode();

            assert_eq!(bytes, ANOTHER_RAW_PACKET.sealed());
        }
    }
}

mod decode {
    use super::*;

    mod with_a_valid_packet {
        use super::*;

        #[test]
        fn it_reads_each_field_from_its_offset() {
            let bytes = A_RAW_PACKET.sealed();

            let packet = Packet::decode(&bytes);

            assert_eq!(packet, Ok(a_packet()));
        }
    }

    mod with_an_encoded_packet {
        use super::*;

        #[test]
        fn it_returns_the_packet_that_was_encoded() {
            let bytes = a_packet().encode();

            let packet = Packet::decode(&bytes);

            assert_eq!(packet, Ok(a_packet()));
        }
    }

    mod with_an_encoded_packet_that_uses_every_piece_of_a_full_block {
        use super::*;

        #[test]
        fn it_returns_the_packet_that_was_encoded() {
            let bytes = a_full_block_packet().encode();

            let packet = Packet::decode(&bytes);

            assert_eq!(packet, Ok(a_full_block_packet()));
        }
    }

    mod with_an_empty_slice {
        use super::*;

        #[test]
        fn it_rejects_the_size() {
            let packet = Packet::decode(&[]);

            assert_eq!(packet, Err(Rejected::WrongSize));
        }
    }

    mod with_254_bytes {
        use super::*;

        #[test]
        fn it_rejects_the_size() {
            let bytes = A_RAW_PACKET.sealed();

            let packet = Packet::decode(&bytes[..254]);

            assert_eq!(packet, Err(Rejected::WrongSize));
        }
    }

    mod with_256_bytes {
        use super::*;

        #[test]
        fn it_rejects_the_size() {
            let mut bytes = [0; 256];
            bytes[..255].copy_from_slice(&A_RAW_PACKET.sealed());

            let packet = Packet::decode(&bytes);

            assert_eq!(packet, Err(Rejected::WrongSize));
        }
    }

    mod with_the_wrong_size_and_a_bad_checksum {
        use super::*;

        #[test]
        fn it_rejects_the_size() {
            let bytes = [0; 256];

            let packet = Packet::decode(&bytes);

            assert_eq!(packet, Err(Rejected::WrongSize));
        }
    }

    mod with_a_damaged_last_data_byte {
        use super::*;

        #[test]
        fn it_rejects_the_checksum() {
            let mut bytes = A_RAW_PACKET.sealed();
            bytes[LAST_DATA_BYTE] ^= 1;

            let packet = Packet::decode(&bytes);

            assert_eq!(packet, Err(Rejected::BadChecksum));
        }
    }

    mod with_a_damaged_version_bit {
        use super::*;

        #[test]
        fn it_rejects_the_checksum_before_the_version() {
            let mut bytes = A_RAW_PACKET.sealed();
            bytes[FIRST_BYTE] ^= A_VERSION_BIT_OF_THE_FIRST_BYTE;

            let packet = Packet::decode(&bytes);

            assert_eq!(packet, Err(Rejected::BadChecksum));
        }
    }

    mod with_version_zero {
        use super::*;

        #[test]
        fn it_rejects_the_version() {
            let header = Header { version: 0, ..A_HEADER }.bytes();
            let bytes = RawPacket { header, ..A_RAW_PACKET }.sealed();

            let packet = Packet::decode(&bytes);

            assert_eq!(packet, Err(Rejected::UnknownVersion));
        }
    }

    mod with_version_two {
        use super::*;

        #[test]
        fn it_rejects_the_version() {
            let header = Header { version: AN_UNKNOWN_VERSION, ..A_HEADER }.bytes();
            let bytes = RawPacket { header, ..A_RAW_PACKET }.sealed();

            let packet = Packet::decode(&bytes);

            assert_eq!(packet, Err(Rejected::UnknownVersion));
        }
    }

    mod with_an_unknown_version_and_type_one {
        use super::*;

        #[test]
        fn it_rejects_the_version_before_the_type() {
            let header = Header { version: AN_UNKNOWN_VERSION, kind: TYPE_ONE, ..A_HEADER }.bytes();
            let bytes = RawPacket { header, ..A_RAW_PACKET }.sealed();

            let packet = Packet::decode(&bytes);

            assert_eq!(packet, Err(Rejected::UnknownVersion));
        }
    }

    mod with_type_one {
        use super::*;

        #[test]
        fn it_rejects_the_type() {
            let header = Header { kind: TYPE_ONE, ..A_HEADER }.bytes();
            let bytes = RawPacket { header, ..A_RAW_PACKET }.sealed();

            let packet = Packet::decode(&bytes);

            assert_eq!(packet, Err(Rejected::WrongType));
        }
    }

    mod with_type_four {
        use super::*;

        #[test]
        fn it_rejects_the_type() {
            let header = Header { kind: TYPE_FOUR, ..A_HEADER }.bytes();
            let bytes = RawPacket { header, ..A_RAW_PACKET }.sealed();

            let packet = Packet::decode(&bytes);

            assert_eq!(packet, Err(Rejected::WrongType));
        }
    }

    mod with_type_one_and_a_block_out_of_range {
        use super::*;

        #[test]
        fn it_rejects_the_type_before_the_block() {
            let header = Header {
                kind: TYPE_ONE,
                block: THE_LARGEST_BLOCK_NUMBER as u32,
                ..A_HEADER
            }
            .bytes();
            let bytes = RawPacket { header, ..A_RAW_PACKET }.sealed();

            let packet = Packet::decode(&bytes);

            assert_eq!(packet, Err(Rejected::WrongType));
        }
    }

    mod with_a_length_field_of_zero {
        use super::*;

        #[test]
        fn it_reads_a_length_of_one_byte() {
            let header = Header {
                block: 0,
                length_field: THE_SMALLEST_LENGTH_FIELD,
                ..A_HEADER
            }
            .bytes();
            let bytes = RawPacket { header, mask: ONLY_PIECE_ZERO, ..A_RAW_PACKET }.sealed();

            let packet = Packet::decode(&bytes);

            assert_eq!(packet.map(|packet| packet.layout), Ok(layout_of(ONE_BYTE_LONG)));
        }
    }

    mod with_a_length_field_of_all_ones {
        use super::*;

        #[test]
        fn it_reads_the_maximum_length() {
            let header = Header {
                block: 0,
                length_field: THE_LARGEST_LENGTH_FIELD,
                ..A_HEADER
            }
            .bytes();
            let bytes = RawPacket { header, mask: THREE_PIECES, ..A_RAW_PACKET }.sealed();

            let packet = Packet::decode(&bytes);

            assert_eq!(packet.map(|packet| packet.layout), Ok(layout_of(MAX_FILE_LENGTH)));
        }
    }

    mod with_block_sixteen {
        use super::*;

        #[test]
        fn it_reads_the_blocks_bit_from_the_lowest_bit_of_the_first_byte() {
            let bytes = RawPacket {
                header: A_HEADER_WORD_FOR_BLOCK_SIXTEEN_OF_THE_MAXIMUM_FILE,
                mask: THREE_PIECES,
                ..A_RAW_PACKET
            }
            .sealed();

            let packet = Packet::decode(&bytes);

            assert_eq!(packet.map(|packet| packet.block), Ok(BLOCK_SIXTEEN));
        }
    }

    mod with_the_last_block {
        use super::*;

        #[test]
        fn it_accepts_the_block() {
            let header = Header {
                block: LAST_BLOCK_OF_THE_MAXIMUM_FILE as u32,
                length_field: THE_LARGEST_LENGTH_FIELD,
                ..A_HEADER
            }
            .bytes();
            let bytes = RawPacket { header, mask: THREE_PIECES, ..A_RAW_PACKET }.sealed();

            let packet = Packet::decode(&bytes);

            assert_eq!(packet.map(|packet| packet.block), Ok(LAST_BLOCK_OF_THE_MAXIMUM_FILE));
        }
    }

    mod with_a_block_one_past_the_last {
        use super::*;

        #[test]
        fn it_rejects_the_block() {
            let header = Header {
                block: BLOCKS_IN_THE_MAXIMUM_FILE as u32,
                length_field: THE_LARGEST_LENGTH_FIELD,
                ..A_HEADER
            }
            .bytes();
            let bytes = RawPacket { header, mask: THREE_PIECES, ..A_RAW_PACKET }.sealed();

            let packet = Packet::decode(&bytes);

            assert_eq!(packet, Err(Rejected::BlockOutOfRange));
        }
    }

    mod with_the_largest_block_number {
        use super::*;

        #[test]
        fn it_rejects_the_block() {
            let header = Header {
                block: THE_LARGEST_BLOCK_NUMBER as u32,
                length_field: THE_LARGEST_LENGTH_FIELD,
                ..A_HEADER
            }
            .bytes();
            let bytes = RawPacket { header, mask: THREE_PIECES, ..A_RAW_PACKET }.sealed();

            let packet = Packet::decode(&bytes);

            assert_eq!(packet, Err(Rejected::BlockOutOfRange));
        }
    }

    mod with_a_block_out_of_range_and_an_empty_mask {
        use super::*;

        #[test]
        fn it_rejects_the_block() {
            let header = Header {
                block: BLOCKS_IN_THE_MAXIMUM_FILE as u32,
                length_field: THE_LARGEST_LENGTH_FIELD,
                ..A_HEADER
            }
            .bytes();
            let bytes = RawPacket { header, mask: NO_BITS, ..A_RAW_PACKET }.sealed();

            let packet = Packet::decode(&bytes);

            assert_eq!(packet, Err(Rejected::BlockOutOfRange));
        }
    }

    mod with_an_empty_mask {
        use super::*;

        #[test]
        fn it_rejects_the_mask() {
            let bytes = RawPacket { mask: NO_BITS, ..A_RAW_PACKET }.sealed();

            let packet = Packet::decode(&bytes);

            assert_eq!(packet, Err(Rejected::EmptyMask));
        }
    }

    mod with_a_mask_of_exactly_the_blocks_pieces {
        use super::*;

        #[test]
        fn it_accepts_the_mask() {
            let header = Header {
                block: 0,
                length_field: THREE_PIECES_LENGTH_FIELD,
                ..A_HEADER
            }
            .bytes();
            let bytes = RawPacket { header, mask: THREE_PIECES, ..A_RAW_PACKET }.sealed();

            let packet = Packet::decode(&bytes);

            assert_eq!(packet.map(|packet| packet.row.mask), Ok(THREE_PIECES));
        }
    }

    mod with_a_mask_one_bit_past_the_blocks_pieces {
        use super::*;

        #[test]
        fn it_rejects_the_mask() {
            let header = Header {
                block: 0,
                length_field: THREE_PIECES_LENGTH_FIELD,
                ..A_HEADER
            }
            .bytes();
            let bytes = RawPacket { header, mask: FOUR_PIECES, ..A_RAW_PACKET }.sealed();

            let packet = Packet::decode(&bytes);

            assert_eq!(packet, Err(Rejected::MaskOutOfRange));
        }
    }

    mod with_only_the_top_mask_bit_in_a_small_block {
        use super::*;

        #[test]
        fn it_rejects_the_mask() {
            let header = Header {
                block: 0,
                length_field: THREE_PIECES_LENGTH_FIELD,
                ..A_HEADER
            }
            .bytes();
            let bytes = RawPacket { header, mask: TOP_BIT, ..A_RAW_PACKET }.sealed();

            let packet = Packet::decode(&bytes);

            assert_eq!(packet, Err(Rejected::MaskOutOfRange));
        }
    }

    mod with_the_top_mask_bit_in_a_last_block_one_piece_smaller_than_the_first {
        use super::*;

        #[test]
        fn it_rejects_the_mask() {
            let header = Header {
                block: LAST_BLOCK_OF_THE_MAXIMUM_FILE as u32,
                length_field: THE_LARGEST_LENGTH_FIELD,
                ..A_HEADER
            }
            .bytes();
            let bytes = RawPacket { header, mask: TOP_BIT, ..A_RAW_PACKET }.sealed();

            let packet = Packet::decode(&bytes);

            assert_eq!(packet, Err(Rejected::MaskOutOfRange));
        }
    }
}
