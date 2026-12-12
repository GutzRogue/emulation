use std::u16;

struct Cpu {
    register_a: u8,
    register_b: u8,
    register_f: u8,
    program_counter: u16,
    halted: bool,
}

struct Memory {
    data: [u8; 65536],
}

enum condition {
    Z,
    NZ,
    C,
    NC,
}

impl Memory {
    fn read_byte(&self, address: u16) -> u8 {
        return self.data[address as usize];
    }

    fn write_byte(&mut self, address: u16, value: u8) {
        self.data[address as usize] = value;
    }
}

impl Cpu {
    const ZERO_FLAG: u8 = 0b1000_0000;
    const SUBTRACT_FLAG: u8 = 0b0100_0000;
    const HALF_FLAG: u8 = 0b0010_0000;
    const CARRY_FLAG: u8 = 0b0001_0000;

    fn fetch_byte(&mut self, mem: &Memory) -> u8 {
        let next = mem.read_byte(self.program_counter);
        self.program_counter += 1;
        return next;
    }

    fn fetch_two_bytes(&mut self, mem: &Memory) -> u16 {
        let low = self.fetch_byte(mem);
        let high = self.fetch_byte(mem);

        let new_pc = (high as u16) << 8 | (low as u16);
        return new_pc;
    }

    fn ld_a_immediate(&mut self, mem: &Memory) {
        self.register_a = self.fetch_byte(mem);
    }

    fn ld_b_immediate(&mut self, mem: &Memory) {
        self.register_b = self.fetch_byte(mem);
    }

    fn noop(&self) {}

    fn check_zero(&self) -> bool {
        return self.register_f & Self::ZERO_FLAG == 0;
    }

    fn check_half_carry(&self) -> bool {
        return self.register_f & Self::HALF_FLAG != 0;
    }

    fn check_carry(&self) -> bool {
        return self.register_f & Self::CARRY_FLAG != 0;
    }

    fn set_zero(&mut self, value: bool) {
        if (value == true) {
            self.register_f |= Self::ZERO_FLAG;
        } else {
            self.register_f &= !Self::ZERO_FLAG;
        }
    }

    fn set_substract(&mut self, value: bool) {
        if (value == true) {
            self.register_f |= Self::SUBTRACT_FLAG;
        } else {
            self.register_f &= !Self::SUBTRACT_FLAG;
        }
    }

    fn set_half_carry(&mut self, value: bool) {
        if (value == true) {
            self.register_f |= Self::HALF_FLAG;
        } else {
            self.register_f &= !Self::HALF_FLAG;
        }
    }

    fn set_carry(&mut self, value: bool) {
        if (value == true) {
            self.register_f |= Self::CARRY_FLAG;
        } else {
            self.register_f &= !Self::CARRY_FLAG;
        }
    }

    fn inc_b(&mut self) {
        let half_carry = (self.register_b & 0b0000_1111) == 0b0000_1111;
        self.register_b = self.register_b.wrapping_add(1);
        self.set_half_carry(half_carry);
        self.set_zero(self.register_b == 0);
        self.set_substract(false);
    }

    fn dec_b(&mut self) {
        // 0b0000_0000 is the same as writting 0
        let half_carry = (self.register_b & 0b0000_1111) == 0b0000_0000;
        self.register_b = self.register_b.wrapping_sub(1);
        self.set_half_carry(half_carry);
        self.set_substract(true);
        self.set_zero(self.register_b == 0);
    }

    fn add_a_b(&mut self) {
        let lower_a = self.register_a & 0b0000_1111;
        let lower_b = self.register_b & 0b0000_1111;

        let half_carry = (lower_a + lower_b) > 15;

        let sum = self.register_a as u16 + self.register_b as u16;

        let carry = sum > 255;

        self.register_a = self.register_a.wrapping_add(self.register_b);

        self.set_half_carry(half_carry);
        self.set_carry(carry);
        self.set_substract(false);
        self.set_zero(self.register_a == 0);
    }

    fn sub_b(&mut self) {
        let carry = self.register_b > self.register_a;

        let lower_a = self.register_a & 0b0000_1111;
        let lower_b = self.register_b & 0b0000_1111;

        let half_carry = lower_b > lower_a;

        self.register_a = self.register_a.wrapping_sub(self.register_b);

        self.set_half_carry(half_carry);
        self.set_carry(carry);
        self.set_substract(true);
        self.set_zero(false);
    }

    fn cp_b(&mut self) {
        let carry = self.register_b > self.register_a;

        let lower_a = self.register_a & 0b0000_1111;
        let lower_b = self.register_b & 0b0000_1111;

        let half_carry = lower_b > lower_a;

        self.set_half_carry(half_carry);
        self.set_carry(carry);
        self.set_substract(true);
        self.set_zero(self.register_a == 0);
    }

    fn and_b(&mut self) {
        self.register_a &= self.register_b;
        self.set_zero(self.register_a == 0);
        self.set_half_carry(true);
        self.set_carry(false);
        self.set_substract(false);
    }

    fn or_b(&mut self) {
        self.register_a |= self.register_b;
        self.set_zero(self.register_a == 0);
        self.set_half_carry(false);
        self.set_carry(false);
        self.set_substract(false);
    }

    fn xor_b(&mut self) {
        self.register_a ^= self.register_b;
        self.set_zero(self.register_a == 0);
        self.set_half_carry(false);
        self.set_carry(false);
        self.set_substract(false);
    }

    fn check_condition(&self, condition: Option<condition>) -> bool {
        match condition {
            None => true,
            Some(condition::Z) => self.check_zero(),
            Some(condition::NZ) => !self.check_zero(),
            Some(condition::C) => self.check_carry(),
            Some(condition::NC) => !self.check_carry(),
        }
    }

    fn jp_conditional(&mut self, mem: &Memory, condition: Option<condition>) {
        let jump: bool = self.check_condition(condition);
        if jump {
            self.program_counter = self.fetch_two_bytes(mem);
        } else {
            self.program_counter = self.program_counter.wrapping_add(2);
        }
    }

    fn jr_conditional(&mut self, mem: &Memory, condition: Option<condition>) {
        let jump: bool = self.check_condition(condition);
        if jump {
            let adress: i16 = self.fetch_byte(mem) as i8 as i16;
            self.program_counter = self.program_counter.wrapping_add_signed(adress);
        } else {
            self.program_counter = self.program_counter.wrapping_add(1)
        }
    }

    fn step(&mut self, mem: &Memory) {
        let opcode = self.fetch_byte(mem);
        match opcode {
            0x00 => self.noop(),
            0x3E => self.ld_a_immediate(mem),
            0x06 => self.ld_b_immediate(mem),
            0x04 => self.inc_b(),
            0x05 => self.dec_b(),
            0x80 => self.add_a_b(),
            0x90 => self.sub_b(),
            0xB8 => self.cp_b(),
            0xA0 => self.and_b(),
            0xB0 => self.or_b(),
            0xA8 => self.xor_b(),
            0xC3 => self.jp_conditional(mem, None),
            0xCA => self.jp_conditional(mem, Some(condition::Z)),
            0xC2 => self.jp_conditional(mem, Some(condition::NZ)),
            0xDA => self.jp_conditional(mem, Some(condition::C)),
            0xD2 => self.jp_conditional(mem, Some(condition::NC)),
            0x18 => self.jr_conditional(mem, None),
            _ => panic!("Unknown instruction: {:#04X}", opcode),
        }
    }
}

fn main() {
    let mut cpu = Cpu {
        register_a: 0,
        register_b: 0,
        register_f: 0,
        program_counter: 0,
        halted: false,
    };

    let mut memory = Memory { data: [0; 65536] };

    memory.data[0] = 0x3E;
    memory.data[1] = 5;
    memory.data[2] = 0x06;
    memory.data[3] = 6;
    memory.data[4] = 0x80;

    for i in 0..4 {
        cpu.step(&memory);
    }
    println!("{}", cpu.register_a)
}
