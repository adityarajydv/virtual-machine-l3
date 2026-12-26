//! Terminal I/O abstraction and RAII raw-terminal mode guard.

use crate::error::Result;

/// Abstraction over keyboard input and console output so the VM can run
/// against either a real POSIX terminal or deterministic mock buffers in tests.
pub trait IoDevice {
    /// Non-blocking check returning `true` if an input byte is ready to read.
    fn check_key(&mut self) -> Result<bool>;

    /// Blocking read of a single byte/character from input.
    fn get_char(&mut self) -> Result<u8>;

    /// Writes a single byte/character to output.
    fn put_char(&mut self, ch: u8) -> Result<()>;

    /// Flushes buffered output.
    fn flush(&mut self) -> Result<()>;
}

/// Standard terminal I/O device backed by host `stdin` and `stdout`.
#[derive(Debug, Default)]
pub struct TerminalIo;

impl TerminalIo {
    pub fn new() -> Self {
        Self
    }
}

impl IoDevice for TerminalIo {
    fn check_key(&mut self) -> Result<bool> {
        todo!("Implement non-blocking stdin poll (select/poll)")
    }

    fn get_char(&mut self) -> Result<u8> {
        todo!("Implement single-byte blocking stdin read")
    }

    fn put_char(&mut self, _ch: u8) -> Result<()> {
        todo!("Implement single-byte stdout write")
    }

    fn flush(&mut self) -> Result<()> {
        todo!("Implement stdout flush")
    }
}

/// RAII guard that disables canonical input buffering & echo on creation
/// and automatically restores original `termios` settings on [`Drop`].
pub struct RawModeGuard {
    _private: (),
}

impl RawModeGuard {
    /// Enters POSIX raw input mode (`~ICANON & ~ECHO`).
    pub fn enter() -> Result<Self> {
        todo!("Configure POSIX termios raw mode and store original settings")
    }
}

impl Drop for RawModeGuard {
    fn drop(&mut self) {
        // TODO: Restore saved POSIX termios attributes.
    }
}
