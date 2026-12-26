//! Integration tests for `lc3_vm::cpu` and `lc3_vm::instruction`.

use lc3_vm::constants::PC_START;
use lc3_vm::cpu::{ConditionFlag, Cpu, Register};
use lc3_vm::error::VmError;
use lc3_vm::instruction::{decode_opcode, Opcode};

#[test]
fn cpu_initializes_at_pc_start_with_zero_flag() {
    let cpu = Cpu::new();
    assert_eq!(cpu.pc, PC_START);
    assert_eq!(cpu.cond, ConditionFlag::Zro);
    assert_eq!(cpu.regs, [0; 8]);
}

#[test]
fn cpu_register_read_write_and_flag_transitions() {
    let mut cpu = Cpu::new();

    // Positive value (0x0042) -> Pos
    cpu.set_reg(Register::R3 as u16, 0x0042);
    assert_eq!(cpu.reg(3), 0x0042);
    cpu.update_flags(3);
    assert_eq!(cpu.cond, ConditionFlag::Pos);

    // Max positive 16-bit signed value (0x7FFF = +32767) -> Pos
    cpu.set_reg(0, 0x7FFF);
    cpu.update_flags(0);
    assert_eq!(cpu.cond, ConditionFlag::Pos);

    // Negative values (bit 15 == 1: 0x8000 = -32768, 0xFFFF = -1) -> Neg
    cpu.set_reg(1, 0x8000);
    cpu.update_flags(1);
    assert_eq!(cpu.cond, ConditionFlag::Neg);

    cpu.set_reg(7, 0xFFFF);
    cpu.update_flags(7);
    assert_eq!(cpu.cond, ConditionFlag::Neg);

    // Zero value (0x0000) -> Zro
    cpu.set_reg(7, 0x0000);
    cpu.update_flags(7);
    assert_eq!(cpu.cond, ConditionFlag::Zro);
}

#[test]
fn decode_all_16_lc3_opcodes_and_reject_invalid_raw() {
    let expected = [
        (0x0, Opcode::Br),
        (0x1, Opcode::Add),
        (0x2, Opcode::Ld),
        (0x3, Opcode::St),
        (0x4, Opcode::Jsr),
        (0x5, Opcode::And),
        (0x6, Opcode::Ldr),
        (0x7, Opcode::Str),
        (0x8, Opcode::Rti),
        (0x9, Opcode::Not),
        (0xA, Opcode::Ldi),
        (0xB, Opcode::Sti),
        (0xC, Opcode::Jmp),
        (0xD, Opcode::Res),
        (0xE, Opcode::Lea),
        (0xF, Opcode::Trap),
    ];

    for (nibble, op) in expected {
        let instr = (nibble << 12) | 0x0ABC;
        assert_eq!(decode_opcode(instr).unwrap(), op);
    }

    assert!(matches!(
        Opcode::try_from(0x10),
        Err(VmError::InvalidOpcode(0x10))
    ));
}
