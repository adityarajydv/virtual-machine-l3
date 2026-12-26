//! LC-3 CPU state: general-purpose registers (`R0`-`R7`), `PC`, and condition flags (`N`, `Z`, `P`).

use crate::constants::PC_START;

/// Condition flags stored in the `COND` register indicating the sign of the last result.
///
/// Bit positions match the `n` (bit 2), `z` (bit 1), and `p` (bit 0) mask in `BR` (`[11:9]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u16)]
pub enum ConditionFlag {
    Pos = 1 << 0, // P (Positive: > 0 in 16-bit two's complement)
    Zro = 1 << 1, // Z (Zero: == 0)
    Neg = 1 << 2, // N (Negative: bit 15 == 1)
}

/// General-purpose register indices (`R0` through `R7`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u16)]
pub enum Register {
    R0 = 0,
    R1 = 1,
    R2 = 2,
    R3 = 3,
    R4 = 4,
    R5 = 5,
    R6 = 6,
    R7 = 7,
}

/// LC-3 CPU register file.
#[derive(Debug, Clone)]
pub struct Cpu {
    /// 8 general-purpose 16-bit registers (`R0`..=`R7`).
    pub regs: [u16; 8],
    /// 16-bit Program Counter (`PC`).
    pub pc: u16,
    /// Active condition flag (`N`, `Z`, or `P`).
    pub cond: ConditionFlag,
}

impl Default for Cpu {
    fn default() -> Self {
        Self::new()
    }
}

impl Cpu {
    /// Creates a reset CPU with `PC = 0x3000`, zeroed `R0`..=`R7`, and `COND = ZRO`.
    pub fn new() -> Self {
        Self {
            regs: [0; 8],
            pc: PC_START,
            cond: ConditionFlag::Zro,
        }
    }

    /// Reads general-purpose register `r` (`0..=7`).
    pub fn reg(&self, r: u16) -> u16 {
        debug_assert!(r < 8, "register index out of bounds: {r}");
        self.regs[(r & 0x7) as usize]
    }

    /// Writes `val` into general-purpose register `r` (`0..=7`).
    pub fn set_reg(&mut self, r: u16, val: u16) {
        debug_assert!(r < 8, "register index out of bounds: {r}");
        self.regs[(r & 0x7) as usize] = val;
    }

    /// Updates `self.cond` (`Neg`, `Zro`, `Pos`) based on the 16-bit two's complement value in register `r`.
    pub fn update_flags(&mut self, r: u16) {
        let val = self.reg(r);
        self.cond = if val == 0 {
            ConditionFlag::Zro
        } else if (val >> 15) == 1 {
            ConditionFlag::Neg
        } else {
            ConditionFlag::Pos
        };
    }
}
