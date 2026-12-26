//! LC-3 Virtual Machine library crate.
//!
//! Exposes all architectural modules for the CLI binary and integration tests.

pub mod constants;
pub mod cpu;
pub mod error;
pub mod instruction;
pub mod instructions;
pub mod loader;
pub mod memory;
pub mod terminal;
pub mod trap;
pub mod utils;
pub mod vm;
