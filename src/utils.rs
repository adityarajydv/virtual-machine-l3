//! Bit-manipulation utilities (sign extension and bit-field extraction).

/// Sign-extends a `bit_count`-bit two's complement integer stored in `x` to 16 bits.
///
/// Any bits in `x` above `bit_count` are masked off before checking the sign bit
/// at position `bit_count - 1`.
///
/// # Examples
/// ```
/// use lc3_vm::utils::sign_extend;
///
/// // 5-bit -1 (0b11111) -> 16-bit -1 (0xFFFF)
/// assert_eq!(sign_extend(0b1_1111, 5), 0xFFFF);
/// // 5-bit +15 (0b01111) -> 16-bit +15 (0x000F)
/// assert_eq!(sign_extend(0b0_1111, 5), 0x000F);
/// ```
pub fn sign_extend(x: u16, bit_count: u8) -> u16 {
    debug_assert!(
        (1..=16).contains(&bit_count),
        "bit_count must be between 1 and 16, got {bit_count}"
    );
    if bit_count >= 16 {
        return x;
    }

    let mask = (1u16 << bit_count) - 1;
    let masked = x & mask;
    let sign_bit = (masked >> (bit_count - 1)) & 1;

    if sign_bit != 0 {
        masked | (0xFFFFu16 << bit_count)
    } else {
        masked
    }
}

/// Extracts `width` bits from `instr` starting at bit position `low` (0-indexed from LSB).
///
/// # Examples
/// ```
/// use lc3_vm::utils::extract_bits;
///
/// // ADD R2, R5, #-1 -> 0b0001_010_101_1_11111 (0x157F)
/// let instr = 0b0001_010_101_1_11111;
/// assert_eq!(extract_bits(instr, 12, 4), 0b0001); // opcode
/// assert_eq!(extract_bits(instr, 9, 3), 2);       // DR  = R2
/// assert_eq!(extract_bits(instr, 6, 3), 5);       // SR1 = R5
/// assert_eq!(extract_bits(instr, 5, 1), 1);       // imm flag
/// assert_eq!(extract_bits(instr, 0, 5), 0x1F);    // imm5
/// ```
pub fn extract_bits(instr: u16, low: u8, width: u8) -> u16 {
    debug_assert!(
        width <= 16 && low < 16 && low + width <= 16,
        "bit slice out of 16-bit bounds: low={low}, width={width}"
    );
    if width == 0 || low >= 16 {
        return 0;
    }

    let mask = ((1u32 << width) - 1) as u16;
    (instr >> low) & mask
}
