mod register;
mod instructions;
pub mod flags_register;

struct CPU {
    registers: register::Registers
}