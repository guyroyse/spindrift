//! The Spindrift codec, blocks, packet format, and file verification.
//! It never touches a network, clock, file, or random number generator.

#![no_std]

extern crate alloc;

pub mod block;
pub mod demand;
pub mod layout;
pub mod packet;
pub mod row;
pub mod transfer;
pub mod trickle;
