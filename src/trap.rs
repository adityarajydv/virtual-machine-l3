//! LC-3 TRAP system call vectors (`0x20`..=`0x25`) and service routines.

use crate::cpu::Cpu;
use crate::error::{Result, VmError};
use crate::memory::Memory;
use crate::terminal::IoDevice;

/// Standard LC-3 TRAP vector codes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u16)]
pub enum TrapCode {
    Getc = 0x20,  // Read single char from keyboard (no echo) into R0
    Out = 0x21,   // Output character in R0[7:0]
    Puts = 0x22,  // Output null-terminated word string starting at address in R0
    In = 0x23,    // Prompt, read, and echo single character into R0
    Putsp = 0x24, // Output packed (2 chars per 16-bit word) null-terminated string at R0
    Halt = 0x25,  // Halt execution
}

impl TryFrom<u16> for TrapCode {
    type Error = VmError;

    fn try_from(_vect: u16) -> Result<Self> {
        todo!("Convert 8-bit trap vector into TrapCode")
    }
}

/// Executes the TRAP routine selected by `trap_vect`.
pub fn execute_trap(
    _trap_vect: u16,
    _cpu: &mut Cpu,
    _memory: &mut Memory,
    _io: &mut dyn IoDevice,
    _running: &mut bool,
) -> Result<()> {
    todo!("Dispatch and execute GETC, OUT, PUTS, IN, PUTSP, and HALT traps")
}
