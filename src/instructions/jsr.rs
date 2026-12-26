//! `JSR` / `JSRR` (`0100`): Jump to subroutine (saves return `PC` in `R7`, jumps via `PCoffset11` or `BaseR`).

use crate::cpu::Cpu;
use crate::error::Result;

pub fn execute(_instr: u16, _cpu: &mut Cpu) -> Result<()> {
    todo!("Implement JSR / JSRR instruction (save PC to R7, then branch via PCoffset11 or BaseR)")
}
