//! The parts of flint that need nothing from the firmware. They can be
//! tested on any computer: `cargo test --package flint`.

#![cfg_attr(not(test), no_std)]

pub mod canvas;
pub mod elf;
pub mod memory_map;
pub mod settings;
pub mod sha256;
pub mod tries;
