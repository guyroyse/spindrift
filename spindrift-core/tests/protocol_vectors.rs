//! The test vectors published in docs/protocol.md. If one of these fails,
//! either the code or the specification is wrong, and other implementations
//! are checking themselves against the specification.

use spindrift_core::layout::Layout;
use spindrift_core::packet::Packet;
use spindrift_core::row::Row;
use spindrift_core::transfer::Key;

const A_FILE_LENGTH: usize = 500;

const ITS_SHA_256: &str = "f6b8396506ad2ac31bfe6d73fa0155e090b62b4321043dafe308090296b28d84";

/// Data packet for block 0 with mask 0b101: piece 0 XOR piece 2.
const ITS_PACKET: &str = "\
    200001f3f6b8396506ad2ac300000000000000000000000000000005c3c5c7c5\
    c3cdcfcdc3c5c7c5c3dddfddc3c5c7c5c3cdcfcdc3c5c7c5c3fdfffdc3c5c7c5\
    c3cdcfcdc3c5c7c5c3dddfddc3c5c7c5c3cd363738393a3b3c3d3e3f40414243\
    4445464748494a4b4c4d4e4f505152535455565758595a5b5c5d5e5f60616263\
    6465666768696a6b6c6d6e6f707172737475767778797a7b7c7d7e7f80818283\
    8485868788898a8b8c8d8e8f909192939495969798999a9b9c9d9e9fa0a1a2a3\
    a4a5a6a7a8a9aaabacadaeafb0b1b2b3b4b5b6b7b8b9babbbcbdbebfc0c1c2c3\
    c4c5c6c7c8c9cacbcccdcecfd0d1d2d3d4d5d6d7d8d9dadbdcdddedcfda740";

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
    let mut row = Row::plain(0, &file[0..223]);
    row ^= &Row::plain(2, &file[446..500]);
    let hash = bytes_of(ITS_SHA_256).try_into().expect("32 bytes");
    let id = Key { hash, length: A_FILE_LENGTH }.id();
    let layout = Layout::for_length(A_FILE_LENGTH).expect("a valid length");
    Packet { id, layout, block: 0, row }
}

/// Byte i of the file is i mod 251.
fn a_file() -> Vec<u8> {
    (0..A_FILE_LENGTH).map(|position| (position % 251) as u8).collect()
}

fn bytes_of(hex: &str) -> Vec<u8> {
    (0..hex.len()).step_by(2).map(|at| u8::from_str_radix(&hex[at..at + 2], 16).expect("hex")).collect()
}
