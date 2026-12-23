use spindrift_core::block::Added;
use spindrift_core::packet::{Packet, Rejected};
use spindrift_core::transfer::{Key, NotRebuilt, Transfer};

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Heard {
    Dropped,
    Rejected(Rejected),
    Elsewhere,
    Useful,
    Redundant,
    Rebuilt { key: Key, file: Vec<u8> },
    Corrupt,
}

/// Follows the transfer of the first file it hears, ignoring every other.
pub struct Node {
    loss_percent: u8,
    transfer: Option<Transfer>,
}

impl Node {
    pub fn with_loss(loss_percent: u8) -> Node {
        Node { loss_percent, transfer: None }
    }

    pub fn seeding(file: &[u8], loss_percent: u8) -> Option<Node> {
        let transfer = Transfer::sending(file)?;
        Some(Node { loss_percent, transfer: Some(transfer) })
    }

    pub fn progress(&self) -> Option<(usize, usize)> {
        self.transfer.as_ref().map(|transfer| (transfer.rank(), transfer.pieces()))
    }

    pub fn hear(&mut self, bytes: &[u8], roll: u8) -> Heard {
        if roll < self.loss_percent {
            return Heard::Dropped;
        }
        match Packet::decode(bytes) {
            Ok(packet) => self.receive(&packet),
            Err(reason) => Heard::Rejected(reason),
        }
    }

    pub fn next_packet(&mut self, random: &mut impl FnMut() -> u128) -> Option<Packet> {
        self.transfer.as_mut()?.next_packet(random)
    }

    fn receive(&mut self, packet: &Packet) -> Heard {
        let Some(transfer) = self.following(Key::of(packet)) else {
            return Heard::Elsewhere;
        };
        let heard = match transfer.receive(packet) {
            Added::Useful => after_a_useful_packet(transfer),
            _ => Heard::Redundant,
        };
        if heard == Heard::Corrupt {
            self.transfer = None;
        }
        heard
    }

    /// Starts following the transfer for `key` if it follows none yet.
    fn following(&mut self, key: Key) -> Option<&mut Transfer> {
        if self.transfer.is_none() {
            self.transfer = Transfer::receiving(key);
        }
        self.transfer.as_mut().filter(|transfer| transfer.key() == key)
    }
}

fn after_a_useful_packet(transfer: &Transfer) -> Heard {
    match transfer.rebuild() {
        Ok(file) => Heard::Rebuilt { key: transfer.key(), file },
        Err(NotRebuilt::Incomplete) => Heard::Useful,
        Err(NotRebuilt::Corrupt) => Heard::Corrupt,
    }
}

#[cfg(test)]
mod tests;
