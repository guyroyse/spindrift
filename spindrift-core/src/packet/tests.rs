use super::*;
use crate::layout::MAX_FILE_LENGTH;
use crate::row::{MAX_PIECES, PIECE_SIZE};

const A_HASH: [u8; 32] = [
    0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0A, 0x0B, 0x0C, 0x0D, 0x0E, 0x0F, 0x10,
    0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1A, 0x1B, 0x1C, 0x1D, 0x1E, 0x1F, 0x20,
];

const A_PIECE: [u8; PIECE_SIZE] = counting_from(0x40);
const ANOTHER_PIECE: [u8; PIECE_SIZE] = counting_from(0x90);

const A_MASK: u128 = 0x0123_4567_89AB_CDEF_FEDC_BA98_7654_3210;
const ANOTHER_MASK: u128 = 0x0000_0000_0000_0001_0000_0000_0000_0003;
const EVERY_BIT: u128 = u128::MAX;
const TOP_BIT: u128 = 1 << 127;
const NO_BITS: u128 = 0;

const A_LENGTH: u32 = 1_000_000;
const A_BLOCK: u16 = 39;
const A_BLOCK_NUMBER_WITH_ITS_HIGH_BYTE_SET: u16 = 0x0101;

const THE_MAXIMUM_LENGTH: u32 = MAX_FILE_LENGTH as u32;
const ONE_OVER_THE_MAXIMUM_LENGTH: u32 = MAX_FILE_LENGTH as u32 + 1;
const A_LENGTH_WITH_ITS_HIGH_BYTE_SET: u32 = 0x0100_0001;
const BLOCKS_IN_THE_MAXIMUM_FILE: u16 = 42;
const LAST_BLOCK_OF_THE_MAXIMUM_FILE: u16 = 41;

const THREE_PIECES_LONG: u32 = 3 * PIECE_SIZE as u32;
const THREE_PIECES: u128 = 0b111;
const FOUR_PIECES: u128 = 0b1111;
const ONE_FULL_BLOCK_LONG: u32 = (MAX_PIECES * PIECE_SIZE) as u32;

const CHECKSUMMED_BYTES: core::ops::Range<usize> = 0..251;
const CHECKSUM_BYTES: core::ops::Range<usize> = 251..255;
const LAST_PIECE_BYTE: usize = 250;
const VERSION_BYTE: usize = 0;

const A_RAW_PACKET: RawPacket = RawPacket {
    version: 1,
    hash: A_HASH,
    length: A_LENGTH,
    block: A_BLOCK,
    mask: A_MASK,
    piece: A_PIECE,
};

const ANOTHER_RAW_PACKET: RawPacket = RawPacket {
    mask: ANOTHER_MASK,
    piece: ANOTHER_PIECE,
    ..A_RAW_PACKET
};

fn a_packet() -> Packet {
    Packet {
        hash: A_HASH,
        layout: Layout::for_length(A_LENGTH as usize).unwrap(),
        block: A_BLOCK as usize,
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
        hash: A_HASH,
        layout: Layout::for_length(ONE_FULL_BLOCK_LONG as usize).unwrap(),
        block: 0,
        row: Row { mask: EVERY_BIT, data: A_PIECE },
    }
}

#[derive(Copy, Clone)]
struct RawPacket {
    version: u8,
    hash: [u8; 32],
    length: u32,
    block: u16,
    mask: u128,
    piece: [u8; PIECE_SIZE],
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
        bytes[0] = self.version;
        bytes[1..33].copy_from_slice(&self.hash);
        bytes[33..37].copy_from_slice(&self.length.to_be_bytes());
        bytes[37..39].copy_from_slice(&self.block.to_be_bytes());
        bytes[39..55].copy_from_slice(&self.mask.to_be_bytes());
        bytes[55..251].copy_from_slice(&self.piece);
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
    fn it_writes_each_field_big_endian_at_its_offset_and_seals_it_with_a_checksum() {
        let packet = a_packet();

        let bytes = packet.encode();

        assert_eq!(bytes, A_RAW_PACKET.sealed());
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
        fn it_reads_each_field_big_endian_from_its_offset() {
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

    mod with_a_damaged_last_piece_byte {
        use super::*;

        #[test]
        fn it_rejects_the_checksum() {
            let mut bytes = A_RAW_PACKET.sealed();
            bytes[LAST_PIECE_BYTE] ^= 1;

            let packet = Packet::decode(&bytes);

            assert_eq!(packet, Err(Rejected::BadChecksum));
        }
    }

    mod with_a_damaged_version_byte {
        use super::*;

        #[test]
        fn it_rejects_the_checksum_before_the_version() {
            let mut bytes = A_RAW_PACKET.sealed();
            bytes[VERSION_BYTE] ^= 1;

            let packet = Packet::decode(&bytes);

            assert_eq!(packet, Err(Rejected::BadChecksum));
        }
    }

    mod with_version_zero {
        use super::*;

        #[test]
        fn it_rejects_the_version() {
            let bytes = RawPacket { version: 0, ..A_RAW_PACKET }.sealed();

            let packet = Packet::decode(&bytes);

            assert_eq!(packet, Err(Rejected::UnknownVersion));
        }
    }

    mod with_version_two {
        use super::*;

        #[test]
        fn it_rejects_the_version() {
            let bytes = RawPacket { version: 2, ..A_RAW_PACKET }.sealed();

            let packet = Packet::decode(&bytes);

            assert_eq!(packet, Err(Rejected::UnknownVersion));
        }
    }

    mod with_an_unknown_version_and_a_length_of_zero {
        use super::*;

        #[test]
        fn it_rejects_the_version() {
            let bytes = RawPacket { version: 2, length: 0, ..A_RAW_PACKET }.sealed();

            let packet = Packet::decode(&bytes);

            assert_eq!(packet, Err(Rejected::UnknownVersion));
        }
    }

    mod with_a_length_of_zero {
        use super::*;

        #[test]
        fn it_rejects_the_length() {
            let bytes = RawPacket { length: 0, block: 0, ..A_RAW_PACKET }.sealed();

            let packet = Packet::decode(&bytes);

            assert_eq!(packet, Err(Rejected::BadLength));
        }
    }

    mod with_the_maximum_length {
        use super::*;

        #[test]
        fn it_accepts_the_length() {
            let bytes = RawPacket {
                length: THE_MAXIMUM_LENGTH,
                block: 0,
                mask: THREE_PIECES,
                ..A_RAW_PACKET
            }
            .sealed();

            let packet = Packet::decode(&bytes);

            assert_eq!(packet.map(|packet| packet.layout.length()), Ok(MAX_FILE_LENGTH));
        }
    }

    mod with_a_length_one_over_the_maximum {
        use super::*;

        #[test]
        fn it_rejects_the_length() {
            let bytes = RawPacket {
                length: ONE_OVER_THE_MAXIMUM_LENGTH,
                block: 0,
                mask: THREE_PIECES,
                ..A_RAW_PACKET
            }
            .sealed();

            let packet = Packet::decode(&bytes);

            assert_eq!(packet, Err(Rejected::BadLength));
        }
    }

    mod with_a_length_whose_high_byte_is_set {
        use super::*;

        #[test]
        fn it_rejects_the_length() {
            let bytes = RawPacket {
                length: A_LENGTH_WITH_ITS_HIGH_BYTE_SET,
                block: 0,
                mask: THREE_PIECES,
                ..A_RAW_PACKET
            }
            .sealed();

            let packet = Packet::decode(&bytes);

            assert_eq!(packet, Err(Rejected::BadLength));
        }
    }

    mod with_the_last_block {
        use super::*;

        #[test]
        fn it_accepts_the_block() {
            let bytes = RawPacket {
                length: THE_MAXIMUM_LENGTH,
                block: LAST_BLOCK_OF_THE_MAXIMUM_FILE,
                mask: THREE_PIECES,
                ..A_RAW_PACKET
            }
            .sealed();

            let packet = Packet::decode(&bytes);

            assert_eq!(
                packet.map(|packet| packet.block),
                Ok(LAST_BLOCK_OF_THE_MAXIMUM_FILE as usize)
            );
        }
    }

    mod with_a_block_one_past_the_last {
        use super::*;

        #[test]
        fn it_rejects_the_block() {
            let bytes = RawPacket {
                length: THE_MAXIMUM_LENGTH,
                block: BLOCKS_IN_THE_MAXIMUM_FILE,
                mask: THREE_PIECES,
                ..A_RAW_PACKET
            }
            .sealed();

            let packet = Packet::decode(&bytes);

            assert_eq!(packet, Err(Rejected::BlockOutOfRange));
        }
    }

    mod with_a_block_number_whose_high_byte_is_set {
        use super::*;

        #[test]
        fn it_rejects_the_block() {
            let bytes = RawPacket {
                block: A_BLOCK_NUMBER_WITH_ITS_HIGH_BYTE_SET,
                ..A_RAW_PACKET
            }
            .sealed();

            let packet = Packet::decode(&bytes);

            assert_eq!(packet, Err(Rejected::BlockOutOfRange));
        }
    }

    mod with_a_block_out_of_range_and_an_empty_mask {
        use super::*;

        #[test]
        fn it_rejects_the_block() {
            let bytes = RawPacket {
                length: THE_MAXIMUM_LENGTH,
                block: BLOCKS_IN_THE_MAXIMUM_FILE,
                mask: NO_BITS,
                ..A_RAW_PACKET
            }
            .sealed();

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
            let bytes = RawPacket {
                length: THREE_PIECES_LONG,
                block: 0,
                mask: THREE_PIECES,
                ..A_RAW_PACKET
            }
            .sealed();

            let packet = Packet::decode(&bytes);

            assert_eq!(packet.map(|packet| packet.row.mask), Ok(THREE_PIECES));
        }
    }

    mod with_a_mask_one_bit_past_the_blocks_pieces {
        use super::*;

        #[test]
        fn it_rejects_the_mask() {
            let bytes = RawPacket {
                length: THREE_PIECES_LONG,
                block: 0,
                mask: FOUR_PIECES,
                ..A_RAW_PACKET
            }
            .sealed();

            let packet = Packet::decode(&bytes);

            assert_eq!(packet, Err(Rejected::MaskOutOfRange));
        }
    }

    mod with_only_the_top_mask_bit_in_a_small_block {
        use super::*;

        #[test]
        fn it_rejects_the_mask() {
            let bytes = RawPacket {
                length: THREE_PIECES_LONG,
                block: 0,
                mask: TOP_BIT,
                ..A_RAW_PACKET
            }
            .sealed();

            let packet = Packet::decode(&bytes);

            assert_eq!(packet, Err(Rejected::MaskOutOfRange));
        }
    }

    mod with_the_top_mask_bit_in_a_last_block_one_piece_smaller_than_the_first {
        use super::*;

        #[test]
        fn it_rejects_the_mask() {
            let bytes = RawPacket {
                length: THE_MAXIMUM_LENGTH,
                block: LAST_BLOCK_OF_THE_MAXIMUM_FILE,
                mask: TOP_BIT,
                ..A_RAW_PACKET
            }
            .sealed();

            let packet = Packet::decode(&bytes);

            assert_eq!(packet, Err(Rejected::MaskOutOfRange));
        }
    }
}
