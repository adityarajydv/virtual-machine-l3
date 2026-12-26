//! `LEA` (`1110`): Load effective address (`DR = PC + sext(PCoffset9)`), updates condition flags.

use crate::cpu::Cpu;
use crate::error::Result;

pub fn execute(_instr: u16, _cpu: &mut Cpu) -> Result<()> {
    todo!("Implement LEA instruction and update flags")
}
