//! The Spindrift codec, blocks, packet format, and file verification.
//! It never touches a network, clock, file, or random number generator.

#![no_std]

pub mod block;
pub mod layout;
pub mod packet;
pub mod row;
