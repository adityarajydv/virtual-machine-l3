//! `STR` (`0111`): Base + offset6 store (`mem[BaseR + sext(offset6)] = SR`).
//!
//! Named `str_op` to avoid shadowing Rust's primitive `str` type.

use crate::cpu::Cpu;
use crate::error::Result;
use crate::memory::Memory;

pub fn execute(_instr: u16, _cpu: &Cpu, _memory: &mut Memory) -> Result<()> {
    todo!("Implement STR instruction")
}
