//! LC-3 65,536-word memory array with memory-mapped I/O (`KBSR` / `KBDR`) interception.

use crate::constants::MEMORY_MAX;
use crate::error::Result;
use crate::terminal::IoDevice;

/// 16-bit word-addressable LC-3 memory space (`0x0000`..=`0xFFFF`).
pub struct Memory {
    #[allow(dead_code)]
    cells: Box<[u16; MEMORY_MAX]>,
}

impl Default for Memory {
    fn default() -> Self {
        Self::new()
    }
}

impl Memory {
    /// Allocates zeroed 65,536-word memory on the heap.
    pub fn new() -> Self {
        Self {
            cells: Box::new([0; MEMORY_MAX]),
        }
    }

    /// Reads a 16-bit word at `addr`, handling memory-mapped keyboard polling (`MR_KBSR`).
    pub fn read(&mut self, _addr: u16, _io: &mut dyn IoDevice) -> Result<u16> {
        todo!("Implement memory read with KBSR/KBDR MMIO polling")
    }

    /// Reads a 16-bit word directly without triggering MMIO side effects (useful for inspection/tests).
    pub fn read_raw(&self, _addr: u16) -> u16 {
        todo!("Implement side-effect-free raw memory read")
    }

    /// Writes a 16-bit word `val` to `addr`.
    pub fn write(&mut self, _addr: u16, _val: u16) {
        todo!("Implement memory write")
    }
}
