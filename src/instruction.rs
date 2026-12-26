//! LC-3 16-bit instruction opcodes and decoding.

use crate::error::{Result, VmError};

/// 4-bit LC-3 instruction opcodes (bits `[15:12]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u16)]
pub enum Opcode {
    Br = 0b0000,   // Conditional branch
    Add = 0b0001,  // Addition
    Ld = 0b0010,   // Load PC-relative
    St = 0b0011,   // Store PC-relative
    Jsr = 0b0100,  // Jump to subroutine
    And = 0b0101,  // Bitwise AND
    Ldr = 0b0110,  // Load base + offset
    Str = 0b0111,  // Store base + offset
    Rti = 0b1000,  // Return from interrupt (unused/supervisor)
    Not = 0b1001,  // Bitwise NOT
    Ldi = 0b1010,  // Load indirect
    Sti = 0b1011,  // Store indirect
    Jmp = 0b1100,  // Jump / Return from subroutine
    Res = 0b1101,  // Reserved (illegal)
    Lea = 0b1110,  // Load effective address
    Trap = 0b1111, // System call / trap
}

impl TryFrom<u16> for Opcode {
    type Error = VmError;

    fn try_from(raw_opcode: u16) -> Result<Self> {
        match raw_opcode {
            0b0000 => Ok(Self::Br),
            0b0001 => Ok(Self::Add),
            0b0010 => Ok(Self::Ld),
            0b0011 => Ok(Self::St),
            0b0100 => Ok(Self::Jsr),
            0b0101 => Ok(Self::And),
            0b0110 => Ok(Self::Ldr),
            0b0111 => Ok(Self::Str),
            0b1000 => Ok(Self::Rti),
            0b1001 => Ok(Self::Not),
            0b1010 => Ok(Self::Ldi),
            0b1011 => Ok(Self::Sti),
            0b1100 => Ok(Self::Jmp),
            0b1101 => Ok(Self::Res),
            0b1110 => Ok(Self::Lea),
            0b1111 => Ok(Self::Trap),
            other => Err(VmError::InvalidOpcode(other)),
        }
    }
}

/// Extracts bits `[15:12]` of `instr` and decodes the [`Opcode`].
pub fn decode_opcode(instr: u16) -> Result<Opcode> {
    Opcode::try_from(instr >> 12)
}
