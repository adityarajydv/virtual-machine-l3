//! `ST` (`0011`): PC-relative store (`mem[PC + sext(PCoffset9)] = SR`).

use crate::cpu::Cpu;
use crate::error::Result;
use crate::memory::Memory;

pub fn execute(_instr: u16, _cpu: &Cpu, _memory: &mut Memory) -> Result<()> {
    todo!("Implement ST instruction")
}
