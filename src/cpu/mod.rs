pub mod register;
pub mod instructions;
pub mod flags_register;
use self::instructions::{ArithmeticTarget, Instruction};

macro_rules! manipulate_8bit_register {
    ($self:ident : $getter:ident => $inst:ident) => {
        {
            let value = $self.registers.$getter;
            $self.$inst(value)
        }
    };

    ($self:ident : $getter:ident => $inst:ident => $setter:ident) => {
        {
            let result = manipulate_8bit_register!($self: $getter => $inst);
            $self.registers.$setter = result;
        }
    };
}

macro_rules! arithmetic_instruction {
    // Macro pattern for matching a register and then manipulating it
    ( $register:ident, $self:ident.$inst:ident => a) => {
        {
            match $register {
                ArithmeticTarget::A => manipulate_8bit_register!($self: a => $inst => a),
                ArithmeticTarget::B => manipulate_8bit_register!($self: b => $inst => a),
                ArithmeticTarget::C => manipulate_8bit_register!($self: c => $inst => a),
                ArithmeticTarget::D => manipulate_8bit_register!($self: d => $inst => a),
                ArithmeticTarget::E => manipulate_8bit_register!($self: e => $inst => a),
                ArithmeticTarget::H => manipulate_8bit_register!($self: h => $inst => a),
                ArithmeticTarget::L => manipulate_8bit_register!($self: l => $inst => a),
            }
        }
    }
}

struct CPU {
    registers: register::Registers,
}

impl CPU {
    fn execute(&mut self, instruction: Instruction) {
        match instruction {
            Instruction::ADD(target) => {
                arithmetic_instruction!(target, self.add_without_carry => a)
            }
            _ => { /* TODO: support more instructions */ }
        }
    }
    #[inline(always)]
    fn add_without_carry(&mut self, value: u8) -> u8 {
        self.add(value, false)
    }
    #[inline(always)]
    fn add_with_carry(&mut self, value: u8) -> u8 {
        self.add(value, true)
    }
    #[inline(always)]
    fn add(&mut self, value: u8, add_carry: bool) -> u8 {
        let additional_carry = if add_carry &&  self.registers.f.carry {
            1
        } else {
            0
        };
        let (add, carry) = self.registers.a.overflowing_add(value);
        let (add2, carry2) = add.overflowing_add(additional_carry);
        self.registers.f.zero = add2 == 0;
        self.registers.f.subtract = false;
        self.registers.f.carry = carry || carry2;
        self.registers.f.half_carry =
            ((self.registers.a & 0xF) + (value & 0xF) + additional_carry) > 0xF;
        add2
    }
}