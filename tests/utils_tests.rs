//! Integration tests for `lc3_vm::utils` (sign extension and bit extraction).

use lc3_vm::utils::{extract_bits, sign_extend};

#[test]
fn sign_extend_5bit_imm5_values() {
    assert_eq!(sign_extend(0b0_0000, 5), 0x0000); // 0
    assert_eq!(sign_extend(0b0_0001, 5), 0x0001); // +1
    assert_eq!(sign_extend(0b0_1111, 5), 0x000F); // +15 (max 5-bit signed)
    assert_eq!(sign_extend(0b1_1111, 5), 0xFFFF); // -1
    assert_eq!(sign_extend(0b1_0000, 5), 0xFFF0); // -16 (min 5-bit signed)
    assert_eq!(sign_extend(0b1_0000, 5) as i16, -16);
}

#[test]
fn sign_extend_masks_upper_unmasked_instruction_bits() {
    // Passing a full 16-bit ADD immediate instruction without pre-masking low 5 bits:
    let instr_neg1 = 0b0001_010_001_1_11111;
    let instr_pos3 = 0b0001_010_001_1_00011;
    assert_eq!(sign_extend(instr_neg1, 5), 0xFFFF);
    assert_eq!(sign_extend(instr_pos3, 5), 0x0003);
}

#[test]
fn sign_extend_6bit_9bit_and_11bit_offsets() {
    // offset6: -32 (0b10_0000) and +31 (0b01_1111)
    assert_eq!(sign_extend(0b10_0000, 6) as i16, -32);
    assert_eq!(sign_extend(0b01_1111, 6) as i16, 31);

    // PCoffset9: -256 (0x100) and +255 (0x0FF)
    assert_eq!(sign_extend(0x0100, 9) as i16, -256);
    assert_eq!(sign_extend(0x00FF, 9) as i16, 255);

    // PCoffset11: -1024 (0x400) and +1023 (0x3FF)
    assert_eq!(sign_extend(0x0400, 11) as i16, -1024);
    assert_eq!(sign_extend(0x03FF, 11) as i16, 1023);
}

#[test]
fn extract_bits_decodes_lc3_instruction_fields() {
    // LDR R4, R6, #-5 -> 0110 | 100 | 110 | 111011
    let instr: u16 = 0b0110_100_110_111011;
    assert_eq!(extract_bits(instr, 12, 4), 0b0110); // LDR opcode
    assert_eq!(extract_bits(instr, 9, 3), 4);       // DR = R4
    assert_eq!(extract_bits(instr, 6, 3), 6);       // BaseR = R6
    assert_eq!(extract_bits(instr, 0, 6), 0b111011);
    assert_eq!(extract_bits(instr, 0, 16), instr);
}
