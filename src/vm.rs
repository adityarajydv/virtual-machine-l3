//! Top-level LC-3 Virtual Machine coordinating Fetch -> Decode -> Execute.

use std::path::Path;

use crate::cpu::Cpu;
use crate::error::Result;
use crate::memory::Memory;
use crate::terminal::IoDevice;

/// Complete LC-3 Virtual Machine instance parameterized over an [`IoDevice`].
pub struct Vm<I: IoDevice> {
    pub cpu: Cpu,
    pub memory: Memory,
    pub io: I,
    pub running: bool,
}

impl<I: IoDevice> Vm<I> {
    /// Creates a new VM with default CPU state (`PC = 0x3000`) and zeroed memory.
    pub fn new(io: I) -> Self {
        Self {
            cpu: Cpu::new(),
            memory: Memory::new(),
            io,
            running: false,
        }
    }

    /// Loads an `.obj` file into memory and sets `PC` to the image's origin address.
    pub fn load_image(&mut self, _path: &Path) -> Result<u16> {
        todo!("Load .obj file into memory and update CPU PC to origin")
    }

    /// Loads raw `.obj` bytes into memory and sets `PC` to the image's origin address.
    pub fn load_image_bytes(&mut self, _bytes: &[u8]) -> Result<u16> {
        todo!("Load .obj bytes into memory and update CPU PC to origin")
    }

    /// Executes a single Fetch -> Increment PC -> Decode & Execute cycle.
    pub fn step(&mut self) -> Result<()> {
        todo!("Fetch instruction at PC, increment PC, and dispatch opcode")
    }

    /// Runs the VM loop until `HALT` (`running == false`) or an error occurs.
    pub fn run(&mut self) -> Result<()> {
        todo!("Run step() in loop while self.running is true")
    }
}
