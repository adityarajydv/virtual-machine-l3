//! Error types and `Result` alias for the LC-3 Virtual Machine.

use std::fmt;
use std::io;

/// Unified error enum for VM execution, decoding, and image loading.
#[derive(Debug)]
pub enum VmError {
    /// Underlying host I/O failure (file reading or terminal stdin/stdout).
    Io(io::Error),
    /// Unknown or out-of-range 4-bit opcode value.
    InvalidOpcode(u16),
    /// Reserved or supervisor-only opcode (`RTI` = `0b1000`, `RES` = `0b1101`).
    UnsupportedOpcode(u16),
    /// Unknown TRAP vector code.
    InvalidTrapVector(u16),
    /// Malformed `.obj` binary image (e.g. empty/odd byte length or address overflow).
    InvalidImage(&'static str),
}

impl fmt::Display for VmError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(err) => write!(f, "I/O error: {err}"),
            Self::InvalidOpcode(op) => write!(f, "invalid opcode: {op:#06x}"),
            Self::UnsupportedOpcode(op) => write!(f, "unsupported/reserved opcode: {op:#06x}"),
            Self::InvalidTrapVector(vec) => write!(f, "invalid TRAP vector: {vec:#04x}"),
            Self::InvalidImage(msg) => write!(f, "invalid .obj image: {msg}"),
        }
    }
}

impl std::error::Error for VmError {}

impl From<io::Error> for VmError {
    fn from(err: io::Error) -> Self {
        Self::Io(err)
    }
}

/// Convenience `Result` alias using [`VmError`].
pub type Result<T> = std::result::Result<T, VmError>;
