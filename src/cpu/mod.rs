pub mod register;
pub mod instructions;
pub mod flags_register;

use crate::cpu::instructions::JumpTest;
use crate::cpu::register::Registers;
use self::instructions::{ADDHLTarget, ArithmeticTarget, Instruction, LoadType, LoadByteSource, LoadByteTarget, LoadWordTarget, LoadWordSource};
use crate::memory_bus::{MemoryBus};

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
            match $register {
                _ => ($self.pc.wrapping_add(1), 4)
            }
        }
    }
}

struct CPU {
    registers: register::Registers,
    sp: u16,
    pc: u16,
    bus: MemoryBus,
}
impl CPU {
    fn new() -> CPU {
        CPU {
            registers: Registers::new(),
            sp: 0,
            pc: 0,
            bus: MemoryBus::new()
        }
    }
    fn step(&mut self) -> u8 {
        let mut instruction_byte = self.bus.read_byte(self.pc);

        let prefixed = instruction_byte == 0xCB;
        if prefixed {
            instruction_byte = self.bus.read_byte(self.pc + 1);
        }
        let (next_pc, mut cycles) = if let Some(instruction) = Instruction::from_byte(instruction_byte, prefixed) {
            self.execute(instruction)
        } else {
            panic!("Unknown instruction found for: 0x{:x}", instruction_byte)
        };

        self.pc = next_pc;

        self.bus.step(cycles);
        cycles
    }
    fn execute(&mut self, instruction: Instruction) -> (u16, u8) {
        match instruction {
            Instruction::ADD(target) => {
                arithmetic_instruction!(target, self.add_without_carry => a)
            }
            Instruction::ADC(target) => {
                arithmetic_instruction!(target, self.add_with_carry => a)
            }
            Instruction::ADDHL(target) => {
                let value = match target {
                    ADDHLTarget::BC => self.registers.get_bc(),
                    ADDHLTarget::DE => self.registers.get_de(),
                    ADDHLTarget::HL => self.registers.get_hl(),
                    ADDHLTarget::SP => self.sp,
                };
                let result = self.addhl(value);
                self.registers.set_hl(result);
                (self.pc.wrapping_add(1), 8)
            }
            Instruction::SUB(target) => {
                arithmetic_instruction!(target, self.sub_without_carry => a)
            }
            Instruction::SBC(target) => {
                arithmetic_instruction!(target, self.sub_with_carry => a)
            }
            Instruction::JP(test) => {
                let jump_condition = match test {
                    JumpTest::NotZero => !self.registers.f.zero,
                    JumpTest::NotCarry => !self.registers.f.carry,
                    JumpTest::Zero => self.registers.f.zero,
                    JumpTest::Carry => self.registers.f.carry,
                    JumpTest::Always => true
                };
                self.jump(jump_condition)
            }
            Instruction::LD(load_type) => {
                match load_type {
                    LoadType::Byte(target, source) => {
                        let source_value = match source {
                            LoadByteSource::A => self.registers.a,
                            LoadByteSource::B => self.registers.b,
                            LoadByteSource::C => self.registers.c,
                            LoadByteSource::D => self.registers.d,
                            LoadByteSource::E => self.registers.e,
                            LoadByteSource::H => self.registers.h,
                            LoadByteSource::L => self.registers.l,
                            LoadByteSource::D8 => self.read_next_byte(),
                            LoadByteSource::HLI => self.bus.read_byte(self.registers.get_hl()),
                        };
                        match target {
                            LoadByteTarget::A => self.registers.a = source_value,
                            LoadByteTarget::B => self.registers.b = source_value,
                            LoadByteTarget::C => self.registers.c = source_value,
                            LoadByteTarget::D => self.registers.d = source_value,
                            LoadByteTarget::E => self.registers.e = source_value,
                            LoadByteTarget::H => self.registers.h = source_value,
                            LoadByteTarget::L => self.registers.l = source_value,
                            LoadByteTarget::HLI => self.bus.write_byte(self.registers.get_hl(), source_value),
                        };
                        match source {
                            LoadByteSource::D8 => (self.pc.wrapping_add(2), 8),
                            LoadByteSource::HLI => (self.pc.wrapping_add(1), 8),
                            _                  => (self.pc.wrapping_add(1), 4)
                        }

                    }
                    LoadType::Word(target, source) => {
                        let source_value = match source {
                            LoadWordSource::BC => self.registers.get_bc(),
                            LoadWordSource::DE => self.registers.get_de(),
                            LoadWordSource::HL => self.registers.get_hl(),
                            LoadWordSource::SP => self.sp,
                            LoadWordSource::D8 => self.read_next_byte() as u16,
                            LoadWordSource::HLI => self.bus.read_byte(self.registers.get_hl()) as u16
                        };
                        match target {
                            LoadWordTarget::BC => self.registers.set_bc(source_value),
                            LoadWordTarget::DE => self.registers.set_de(source_value),
                            LoadWordTarget::HL => self.registers.set_hl(source_value),
                            LoadWordTarget::SP => self.sp = source_value,
                            LoadWordTarget::HLI => self.bus.write_byte(self.registers.get_hl(), source_value)
                        };
                        match source {
                            LoadWordSource::D8 => (self.pc.wrapping_add(2), 8),
                            LoadWordSource::HLI => (self.pc.wrapping_add(1), 8),
                            _                  => (self.pc.wrapping_add(1), 4)
                        }
                    }
                }
            }
        }

    }
    #[inline(always)]
    fn read_next_byte(&mut self) -> u8 {
        self.bus.read_byte(self.pc + 1)
    }
    #[inline(always)]
    fn jump(&mut self, should_jump: bool) -> (u16, u8) {
        if should_jump {
            let least_significant_byte = self.bus.read_byte(self.pc + 1) as u16;
            let most_significant_byte = self.bus.read_byte(self.pc + 2) as u16;
            ((most_significant_byte << 8) | least_significant_byte, 2)
        } else {
            (self.pc.wrapping_add(3), 2)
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
    fn addhl(&mut self, value: u16) -> u16 {
        let hl = self.registers.get_hl();
        let (addhl, carry) = hl.overflowing_add(value);
        self.registers.f.subtract = false;
        self.registers.f.carry = carry;
        self.registers.f.half_carry =
            ((self.registers.get_hl() & 0x0FFF) + (value & 0x0FFF)) > 0x0FFF;
        addhl
    }
    #[inline(always)]
    fn sub_without_carry(&mut self, value: u8) -> u8 {
        self.sub(value, false)
    }
    #[inline(always)]
    fn sub_with_carry(&mut self, value: u8) -> u8 {
        self.sub(value, true)
    }
    #[inline(always)]
    fn sub(&mut self, value: u8, sub_carry: bool) -> u8 {
        let additional_carry = if sub_carry &&  self.registers.f.carry {
            1
        } else {
            0
        };
        let (sub, carry) = self.registers.a.overflowing_sub(value);
        let (sub2, carry2) = sub.overflowing_sub(additional_carry);
        self.registers.f.zero = sub2 == 0;
        self.registers.f.subtract = true;
        self.registers.f.carry = carry || carry2; //if borrowing from bit4
        self.registers.f.half_carry = (self.registers.a & 0xF) < (value & 0xF) + additional_carry; //set if borrow e.g. if A < r8
        sub2
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_add_without_carry() {
        let mut cpu = CPU::new();
        cpu.bus.write_byte(0xC000, 0x80);
        cpu.pc = 0xC000;
        cpu.registers.a = 5;
        cpu.registers.b = 3;
        cpu.step();
        assert_eq!(cpu.registers.a, 8);
    }
    #[test]
    fn test_pc_incrementing() {
        let mut cpu = CPU::new();
        cpu.bus.write_byte(0xC000, 0x80);
        cpu.pc = 0xC000;
        let old_pc = cpu.pc;
        cpu.registers.a = 5;
        cpu.registers.b = 3;
        cpu.step();
        assert_eq!(cpu.pc, old_pc + 1);
    }
    #[test]
    fn test_add_with_carry() {
        let mut cpu = CPU::new();
        cpu.bus.write_byte(0xC000, 0x88);
        cpu.pc = 0xC000;
        cpu.registers.a = 3;
        cpu.registers.b = 5;
        cpu.registers.f.carry = true;
        cpu.step();
        assert_eq!(cpu.registers.a, 9);
    }
}