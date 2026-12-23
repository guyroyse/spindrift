//! The test vectors published in docs/protocol.md. If one of these fails,
//! either the code or the specification is wrong, and other implementations
//! are checking themselves against the specification.

use spindrift_core::layout::Layout;
use spindrift_core::packet::Packet;
use spindrift_core::row::Row;

const A_FILE_LENGTH: usize = 400;

const ITS_SHA_256: &str = "358dece80234759cc7cceb5771b653fc80b6c0374757c3d6d1511eef6e40742b";

/// Data packet for block 0 with mask 0b101: piece 0 XOR piece 2.
const ITS_PACKET: &str = "\
    01358dece80234759cc7cceb5771b653fc80b6c0374757c3d6d1511eef6e4074\
    2b000001900000000000000000000000000000000000058d8f8d939597959308\
    090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f202122232425262728\
    292a2b2c2d2e2f303132333435363738393a3b3c3d3e3f404142434445464748\
    494a4b4c4d4e4f505152535455565758595a5b5c5d5e5f606162636465666768\
    696a6b6c6d6e6f707172737475767778797a7b7c7d7e7f808182838485868788\
    898a8b8c8d8e8f909192939495969798999a9b9c9d9e9fa0a1a2a3a4a5a6a7a8\
    a9aaabacadaeafb0b1b2b3b4b5b6b7b8b9babbbcbdbebfc0c1c2c32b866e04";

mod the_data_packet_vector {
    use super::*;

    #[test]
    fn it_is_what_encode_writes() {
        assert_eq!(the_packet().encode().to_vec(), bytes_of(ITS_PACKET));
    }

    #[test]
    fn it_decodes_to_the_packet() {
        assert_eq!(Packet::decode(&bytes_of(ITS_PACKET)), Ok(the_packet()));
    }
}

fn the_packet() -> Packet {
    let file = a_file();
    let mut row = Row::plain(0, &file[0..196]);
    row ^= &Row::plain(2, &file[392..400]);
    let hash = bytes_of(ITS_SHA_256).try_into().expect("32 bytes");
    let layout = Layout::for_length(A_FILE_LENGTH).expect("a valid length");
    Packet { hash, layout, block: 0, row }
}

/// Byte i of the file is i mod 251.
fn a_file() -> Vec<u8> {
    (0..A_FILE_LENGTH).map(|position| (position % 251) as u8).collect()
}

fn bytes_of(hex: &str) -> Vec<u8> {
    (0..hex.len()).step_by(2).map(|at| u8::from_str_radix(&hex[at..at + 2], 16).expect("hex")).collect()
}
