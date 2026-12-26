//! `STI` (`1011`): Indirect store (`mem[mem[PC + sext(PCoffset9)]] = SR`).

use crate::cpu::Cpu;
use crate::error::Result;
use crate::memory::Memory;
use crate::terminal::IoDevice;

pub fn execute(
    _instr: u16,
    _cpu: &Cpu,
    _memory: &mut Memory,
    _io: &mut dyn IoDevice,
) -> Result<()> {
    todo!("Implement STI instruction")
}
