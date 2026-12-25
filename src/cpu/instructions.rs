
pub enum Instruction {
    ADD(ArithmeticTarget),
    ADC(ArithmeticTarget),
    ADDHL(ADDHLTarget),
    SUB(ArithmeticTarget),
    SBC(ArithmeticTarget),
}

pub enum ADDHLTarget {
    BC, DE, HL, SP
}
pub enum ArithmeticTarget {
    A, B, C, D, E, H, L,
}