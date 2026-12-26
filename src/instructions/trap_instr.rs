//! `TRAP` (`1111`): Saves return `PC` into `R7` and delegates to [`crate::trap::execute_trap`].

use crate::cpu::Cpu;
use crate::error::Result;
use crate::memory::Memory;
use crate::terminal::IoDevice;

pub fn execute(
    _instr: u16,
    _cpu: &mut Cpu,
    _memory: &mut Memory,
    _io: &mut dyn IoDevice,
    _running: &mut bool,
) -> Result<()> {
    todo!("Save cpu.pc into R7, extract 8-bit trapvect8, and call trap::execute_trap")
}
