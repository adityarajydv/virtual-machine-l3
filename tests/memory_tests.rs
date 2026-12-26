//! Integration tests for `lc3_vm::memory` (16-bit word access and KBSR/KBDR MMIO).

use lc3_vm::memory::Memory;

#[test]
#[ignore = "enable once src/memory.rs is implemented"]
fn memory_read_and_write_roundtrip() {
    let _mem = Memory::new();
}
