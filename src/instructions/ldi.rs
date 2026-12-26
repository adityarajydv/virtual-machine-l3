//! `LDI` (`1010`): Indirect load (`DR = mem[mem[PC + sext(PCoffset9)]]`), updates condition flags.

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
    todo!("Implement LDI instruction and update flags")
}
