//! `JMP` / `RET` (`1100`): Unconditional jump to address in `BaseR` (`RET` when `BaseR == R7`).

use crate::cpu::Cpu;
use crate::error::Result;

pub fn execute(_instr: u16, _cpu: &mut Cpu) -> Result<()> {
    todo!("Implement JMP / RET instruction (PC = BaseR)")
}
