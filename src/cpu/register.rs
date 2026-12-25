use super::flags_register::FlagsRegister;

pub(super) struct Registers {
    pub(super) a: u8,
    pub(super) b: u8,
    pub(super) c: u8,
    pub(super) d: u8,
    pub(super) e: u8,
    pub(super) f: FlagsRegister,
    pub(super) h: u8,
    pub(super) l: u8,
}

impl Registers {
    pub(super) fn new() -> Registers {
        Registers {
            a: 0,
            b: 0,
            c: 0,
            d: 0,
            e: 0,
            f: FlagsRegister{zero: false, subtract: false, half_carry: false, carry: false},
            h: 0,
            l: 0,
        }
    }
    pub(super) fn get_af(&self) -> u16 {
        (self.a as u16) << 8
        | (u8::from(self.f) as u16)
    }
    pub(super) fn set_af(&mut self, value: u16) {
        self.a = ((value & 0xFF00) >> 8) as u8;
        self.f = FlagsRegister::from((value & 0xFF) as u8);
    }
    pub(super) fn get_bc(&self) -> u16 {
        (self.b as u16) << 8
            | self.c as u16
    }
    pub(super) fn set_bc(&mut self, value: u16) {
        self.b = ((value & 0xFF00) >> 8) as u8;
        self.c = (value & 0xFF) as u8;
    }
    pub(super) fn get_de(&self) -> u16 {
        (self.d as u16) << 8
            | self.e as u16
    }
    pub(super) fn set_de(&mut self, value: u16) {
        self.d = ((value & 0xFF00) >> 8) as u8;
        self.e = (value & 0xFF) as u8;
    }
    pub(super) fn get_hl(&self) -> u16 {
        (self.h as u16) << 8
            | self.l as u16
    }
    pub(super) fn set_hl(&mut self, value: u16) {
        self.h = ((value & 0xFF00) >> 8) as u8;
        self.l = (value & 0xFF) as u8;
    }
}