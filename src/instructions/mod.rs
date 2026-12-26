//! Per-opcode instruction handlers and central instruction dispatcher.

pub mod add;
pub mod and;
pub mod br;
pub mod jmp;
pub mod jsr;
pub mod ld;
pub mod ldi;
pub mod ldr;
pub mod lea;
pub mod not;
pub mod st;
pub mod sti;
pub mod str_op;
pub mod trap_instr;

use crate::cpu::Cpu;
use crate::error::Result;
use crate::memory::Memory;
use crate::terminal::IoDevice;

/// Decodes the opcode of `instr` and dispatches execution to the corresponding handler.
pub fn execute(
    _instr: u16,
    _cpu: &mut Cpu,
    _memory: &mut Memory,
    _io: &mut dyn IoDevice,
    _running: &mut bool,
) -> Result<()> {
    todo!("Decode instruction opcode and dispatch to per-opcode handler (or return UnsupportedOpcode for RTI/RES)")
}
