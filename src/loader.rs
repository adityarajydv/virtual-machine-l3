//! Loader for big-endian LC-3 `.obj` binary files.

use std::path::Path;

use crate::error::Result;
use crate::memory::Memory;

/// Reads a big-endian `.obj` file from disk into `memory` and returns its 16-bit origin address.
pub fn load_image_file(_path: &Path, _memory: &mut Memory) -> Result<u16> {
    todo!("Read .obj file bytes and delegate to load_image_bytes")
}

/// Parses big-endian `.obj` bytes (2-byte origin header + 16-bit words) into `memory`,
/// returning the 16-bit origin address.
pub fn load_image_bytes(_bytes: &[u8], _memory: &mut Memory) -> Result<u16> {
    todo!("Decode big-endian origin and load words into Memory")
}
