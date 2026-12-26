//! `AND` (`0101`): Bitwise logical AND (register or `imm5` mode), updates condition flags.

use crate::cpu::Cpu;
use crate::error::Result;

pub fn execute(_instr: u16, _cpu: &mut Cpu) -> Result<()> {
    todo!("Implement AND instruction (DR = SR1 & SR2 or SR1 & sext(imm5)) and update flags")
}
