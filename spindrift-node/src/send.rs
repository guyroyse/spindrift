use std::io;

use spindrift_core::transfer::Transfer;

use crate::link::Link;
use crate::random::Random;
use crate::timing::{Every, Pace};

pub fn stream_forever(mut transfer: Transfer, link: &impl Link, rate: u32) -> io::Result<()> {
    let mut random = Random::from_the_os();
    let mut pace = Pace::per_second(rate);
    let mut report = Every::seconds(5);
    let mut sent: u64 = 0;
    loop {
        let packet = transfer.next_packet(&mut || random.next_u128()).expect("a sender holds every piece");
        link.send(&packet.encode())?;
        sent += 1;
        if report.due() {
            println!("sent {sent} packets");
        }
        pace.wait();
    }
}
