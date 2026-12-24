const ZERO_FLAG_BYTE_POS: u8 = 7;
const SUBTRACT_FLAG_BYTE_POS: u8 = 6;
const HALF_FLAG_BYTE_POS: u8 = 5;
const CARRY_FLAG_BYTE_POS: u8 = 4;

#[derive(Clone, Copy)]
pub(super) struct FlagsRegister{
    pub(super) zero: bool,
    pub(super) subtract: bool,
    pub(super) half_carry: bool,
    pub(super) carry: bool,
}

impl std::convert::From<FlagsRegister> for u8 {
    fn from(flag: FlagsRegister) -> u8 {
        (if flag.zero       { 1 } else { 0 }) << ZERO_FLAG_BYTE_POS |
            (if flag.subtract   { 1 } else { 0 }) << SUBTRACT_FLAG_BYTE_POS |
            (if flag.half_carry { 1 } else { 0 }) << HALF_FLAG_BYTE_POS |
            (if flag.carry      { 1 } else { 0 }) << CARRY_FLAG_BYTE_POS
    }
}

impl std::convert::From<u8> for FlagsRegister {
    fn from(byte: u8) -> Self {
        let zero = ((byte >> ZERO_FLAG_BYTE_POS) & 0b1) != 0;
        let subtract = ((byte >> SUBTRACT_FLAG_BYTE_POS) & 0b1) != 0;
        let half_carry = ((byte >> HALF_FLAG_BYTE_POS) & 0b1) != 0;
        let carry = ((byte >> CARRY_FLAG_BYTE_POS) & 0b1) != 0;

        FlagsRegister {
            zero,
            subtract,
            half_carry,
            carry
        }
    }
}