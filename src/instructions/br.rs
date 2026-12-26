//! `BR` (`0000`): Conditional branch testing `N`, `Z`, `P` condition flags with `PCoffset9`.

use crate::cpu::Cpu;
use crate::error::Result;

pub fn execute(_instr: u16, _cpu: &mut Cpu) -> Result<()> {
    todo!("Implement BR instruction (if cond_flags & cpu.cond != 0, PC += sext(PCoffset9))")
}
