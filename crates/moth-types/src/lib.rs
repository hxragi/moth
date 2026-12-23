#![no_std]

//! Core chess primitive types for the `moth` engine

pub mod castling;
pub mod color;
pub mod packed_move;
pub mod piece;
pub mod piece_type;
pub mod square;

#[cfg(test)]
mod test_utils;

pub use packed_move::Move;
