//! Architectural constants for the LC-3 Virtual Machine.

/// Total addressable 16-bit words in LC-3 memory (2^16 = 65,536 words = 128 KB).
pub const MEMORY_MAX: usize = 1 << 16;

/// Default Program Counter (PC) starting address for user programs.
pub const PC_START: u16 = 0x3000;

/// Memory-Mapped I/O: Keyboard Status Register (bit 15 indicates key ready).
pub const MR_KBSR: u16 = 0xFE00;

/// Memory-Mapped I/O: Keyboard Data Register (bits [7:0] hold ASCII character).
pub const MR_KBDR: u16 = 0xFE02;
