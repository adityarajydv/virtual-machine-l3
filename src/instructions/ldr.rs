//! `LDR` (`0110`): Base + offset6 load (`DR = mem[BaseR + sext(offset6)]`), updates condition flags.

use crate::cpu::Cpu;
use crate::error::Result;
use crate::memory::Memory;
use crate::terminal::IoDevice;

pub fn execute(
    _instr: u16,
    _cpu: &mut Cpu,
    _memory: &mut Memory,
    _io: &mut dyn IoDevice,
) -> Result<()> {
    todo!("Implement LDR instruction and update flags")
}
