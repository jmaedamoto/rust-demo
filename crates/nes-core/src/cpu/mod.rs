pub mod flags;

pub use flags::StatusFlags;

use crate::{Bus, NesError, NesResult};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cpu {
    pub a: u8,
    pub x: u8,
    pub y: u8,
    pub sp: u8,
    pub pc: u16,
    pub p: StatusFlags,
    pub cycles: u64,
}

impl Default for Cpu {
    fn default() -> Self {
        Self {
            a: 0,
            x: 0,
            y: 0,
            sp: 0xfd,
            pc: 0,
            p: StatusFlags::default(),
            cycles: 0,
        }
    }
}

impl Cpu {
    pub fn reset(&mut self, bus: &Bus) {
        self.a = 0;
        self.x = 0;
        self.y = 0;
        self.sp = 0xfd;
        self.p = StatusFlags::INTERRUPT_DISABLE | StatusFlags::UNUSED;
        self.pc = bus.read_u16(0xfffc);
        self.cycles = 7;
    }

    pub fn step(&mut self, bus: &mut Bus) -> NesResult<u8> {
        let opcode_pc = self.pc;
        let opcode = self.fetch_u8(bus);
        let cycles = match opcode {
            0x18 => {
                self.p.set(StatusFlags::CARRY, false);
                2
            }
            0x38 => {
                self.p.set(StatusFlags::CARRY, true);
                2
            }
            0x58 => {
                self.p.set(StatusFlags::INTERRUPT_DISABLE, false);
                2
            }
            0x78 => {
                self.p.set(StatusFlags::INTERRUPT_DISABLE, true);
                2
            }
            0xb8 => {
                self.p.set(StatusFlags::OVERFLOW, false);
                2
            }
            0xd8 => {
                self.p.set(StatusFlags::DECIMAL, false);
                2
            }
            0xf8 => {
                self.p.set(StatusFlags::DECIMAL, true);
                2
            }
            0x24 => {
                let addr = self.addr_zero_page(bus);
                self.bit(bus.cpu_read(addr));
                3
            }
            0x2c => {
                let addr = self.addr_absolute(bus);
                self.bit(bus.cpu_read(addr));
                4
            }
            0x09 => {
                let value = self.fetch_u8(bus);
                self.ora(value);
                2
            }
            0x05 => {
                let addr = self.addr_zero_page(bus);
                self.ora(bus.cpu_read(addr));
                3
            }
            0x0d => {
                let addr = self.addr_absolute(bus);
                self.ora(bus.cpu_read(addr));
                4
            }
            0x15 => {
                let addr = self.addr_zero_page_indexed(bus, self.x);
                self.ora(bus.cpu_read(addr));
                4
            }
            0x01 => {
                let addr = self.addr_indexed_indirect(bus);
                self.ora(bus.cpu_read(addr));
                6
            }
            0x11 => {
                let (addr, crossed) = self.addr_indirect_indexed(bus);
                self.ora(bus.cpu_read(addr));
                if crossed { 6 } else { 5 }
            }
            0x1d => {
                let (addr, crossed) = self.addr_absolute_indexed(bus, self.x);
                self.ora(bus.cpu_read(addr));
                if crossed { 5 } else { 4 }
            }
            0x19 => {
                let (addr, crossed) = self.addr_absolute_indexed(bus, self.y);
                self.ora(bus.cpu_read(addr));
                if crossed { 5 } else { 4 }
            }
            0x29 => {
                let value = self.fetch_u8(bus);
                self.and(value);
                2
            }
            0x25 => {
                let addr = self.addr_zero_page(bus);
                self.and(bus.cpu_read(addr));
                3
            }
            0x2d => {
                let addr = self.addr_absolute(bus);
                self.and(bus.cpu_read(addr));
                4
            }
            0x35 => {
                let addr = self.addr_zero_page_indexed(bus, self.x);
                self.and(bus.cpu_read(addr));
                4
            }
            0x21 => {
                let addr = self.addr_indexed_indirect(bus);
                self.and(bus.cpu_read(addr));
                6
            }
            0x31 => {
                let (addr, crossed) = self.addr_indirect_indexed(bus);
                self.and(bus.cpu_read(addr));
                if crossed { 6 } else { 5 }
            }
            0x3d => {
                let (addr, crossed) = self.addr_absolute_indexed(bus, self.x);
                self.and(bus.cpu_read(addr));
                if crossed { 5 } else { 4 }
            }
            0x39 => {
                let (addr, crossed) = self.addr_absolute_indexed(bus, self.y);
                self.and(bus.cpu_read(addr));
                if crossed { 5 } else { 4 }
            }
            0x49 => {
                let value = self.fetch_u8(bus);
                self.eor(value);
                2
            }
            0x45 => {
                let addr = self.addr_zero_page(bus);
                self.eor(bus.cpu_read(addr));
                3
            }
            0x4d => {
                let addr = self.addr_absolute(bus);
                self.eor(bus.cpu_read(addr));
                4
            }
            0x55 => {
                let addr = self.addr_zero_page_indexed(bus, self.x);
                self.eor(bus.cpu_read(addr));
                4
            }
            0x41 => {
                let addr = self.addr_indexed_indirect(bus);
                self.eor(bus.cpu_read(addr));
                6
            }
            0x51 => {
                let (addr, crossed) = self.addr_indirect_indexed(bus);
                self.eor(bus.cpu_read(addr));
                if crossed { 6 } else { 5 }
            }
            0x5d => {
                let (addr, crossed) = self.addr_absolute_indexed(bus, self.x);
                self.eor(bus.cpu_read(addr));
                if crossed { 5 } else { 4 }
            }
            0x59 => {
                let (addr, crossed) = self.addr_absolute_indexed(bus, self.y);
                self.eor(bus.cpu_read(addr));
                if crossed { 5 } else { 4 }
            }
            0x69 => {
                let value = self.fetch_u8(bus);
                self.adc(value);
                2
            }
            0x65 => {
                let addr = self.addr_zero_page(bus);
                self.adc(bus.cpu_read(addr));
                3
            }
            0x6d => {
                let addr = self.addr_absolute(bus);
                self.adc(bus.cpu_read(addr));
                4
            }
            0x75 => {
                let addr = self.addr_zero_page_indexed(bus, self.x);
                self.adc(bus.cpu_read(addr));
                4
            }
            0x61 => {
                let addr = self.addr_indexed_indirect(bus);
                self.adc(bus.cpu_read(addr));
                6
            }
            0x71 => {
                let (addr, crossed) = self.addr_indirect_indexed(bus);
                self.adc(bus.cpu_read(addr));
                if crossed { 6 } else { 5 }
            }
            0x7d => {
                let (addr, crossed) = self.addr_absolute_indexed(bus, self.x);
                self.adc(bus.cpu_read(addr));
                if crossed { 5 } else { 4 }
            }
            0x79 => {
                let (addr, crossed) = self.addr_absolute_indexed(bus, self.y);
                self.adc(bus.cpu_read(addr));
                if crossed { 5 } else { 4 }
            }
            0xe9 | 0xeb => {
                let value = self.fetch_u8(bus);
                self.sbc(value);
                2
            }
            0xe5 => {
                let addr = self.addr_zero_page(bus);
                self.sbc(bus.cpu_read(addr));
                3
            }
            0xed => {
                let addr = self.addr_absolute(bus);
                self.sbc(bus.cpu_read(addr));
                4
            }
            0xf5 => {
                let addr = self.addr_zero_page_indexed(bus, self.x);
                self.sbc(bus.cpu_read(addr));
                4
            }
            0xe1 => {
                let addr = self.addr_indexed_indirect(bus);
                self.sbc(bus.cpu_read(addr));
                6
            }
            0xf1 => {
                let (addr, crossed) = self.addr_indirect_indexed(bus);
                self.sbc(bus.cpu_read(addr));
                if crossed { 6 } else { 5 }
            }
            0xfd => {
                let (addr, crossed) = self.addr_absolute_indexed(bus, self.x);
                self.sbc(bus.cpu_read(addr));
                if crossed { 5 } else { 4 }
            }
            0xf9 => {
                let (addr, crossed) = self.addr_absolute_indexed(bus, self.y);
                self.sbc(bus.cpu_read(addr));
                if crossed { 5 } else { 4 }
            }
            0xa9 => {
                let value = self.fetch_u8(bus);
                self.lda(value);
                2
            }
            0xa5 => {
                let addr = self.addr_zero_page(bus);
                let value = bus.cpu_read(addr);
                self.lda(value);
                3
            }
            0xb5 => {
                let addr = self.addr_zero_page_indexed(bus, self.x);
                let value = bus.cpu_read(addr);
                self.lda(value);
                4
            }
            0xa1 => {
                let addr = self.addr_indexed_indirect(bus);
                let value = bus.cpu_read(addr);
                self.lda(value);
                6
            }
            0xb1 => {
                let (addr, crossed) = self.addr_indirect_indexed(bus);
                let value = bus.cpu_read(addr);
                self.lda(value);
                if crossed { 6 } else { 5 }
            }
            0xad => {
                let addr = self.addr_absolute(bus);
                let value = bus.cpu_read(addr);
                self.lda(value);
                4
            }
            0xbd => {
                let (addr, crossed) = self.addr_absolute_indexed(bus, self.x);
                let value = bus.cpu_read(addr);
                self.lda(value);
                if crossed { 5 } else { 4 }
            }
            0xb9 => {
                let (addr, crossed) = self.addr_absolute_indexed(bus, self.y);
                let value = bus.cpu_read(addr);
                self.lda(value);
                if crossed { 5 } else { 4 }
            }
            0xa2 => {
                let value = self.fetch_u8(bus);
                self.x = value;
                self.update_zero_negative(self.x);
                2
            }
            0xa6 => {
                let addr = self.addr_zero_page(bus);
                self.x = bus.cpu_read(addr);
                self.update_zero_negative(self.x);
                3
            }
            0xb6 => {
                let addr = self.addr_zero_page_indexed(bus, self.y);
                self.x = bus.cpu_read(addr);
                self.update_zero_negative(self.x);
                4
            }
            0xae => {
                let addr = self.addr_absolute(bus);
                self.x = bus.cpu_read(addr);
                self.update_zero_negative(self.x);
                4
            }
            0xbe => {
                let (addr, crossed) = self.addr_absolute_indexed(bus, self.y);
                self.x = bus.cpu_read(addr);
                self.update_zero_negative(self.x);
                if crossed { 5 } else { 4 }
            }
            0xa0 => {
                let value = self.fetch_u8(bus);
                self.y = value;
                self.update_zero_negative(self.y);
                2
            }
            0xa4 => {
                let addr = self.addr_zero_page(bus);
                self.y = bus.cpu_read(addr);
                self.update_zero_negative(self.y);
                3
            }
            0xb4 => {
                let addr = self.addr_zero_page_indexed(bus, self.x);
                self.y = bus.cpu_read(addr);
                self.update_zero_negative(self.y);
                4
            }
            0xac => {
                let addr = self.addr_absolute(bus);
                self.y = bus.cpu_read(addr);
                self.update_zero_negative(self.y);
                4
            }
            0xbc => {
                let (addr, crossed) = self.addr_absolute_indexed(bus, self.x);
                self.y = bus.cpu_read(addr);
                self.update_zero_negative(self.y);
                if crossed { 5 } else { 4 }
            }
            0x85 => {
                let addr = self.addr_zero_page(bus);
                bus.cpu_write(addr, self.a);
                3
            }
            0x95 => {
                let addr = self.addr_zero_page_indexed(bus, self.x);
                bus.cpu_write(addr, self.a);
                4
            }
            0x81 => {
                let addr = self.addr_indexed_indirect(bus);
                bus.cpu_write(addr, self.a);
                6
            }
            0x91 => {
                let (addr, _) = self.addr_indirect_indexed(bus);
                bus.cpu_write(addr, self.a);
                6
            }
            0x8d => {
                let addr = self.addr_absolute(bus);
                bus.cpu_write(addr, self.a);
                4
            }
            0x9d => {
                let (addr, _) = self.addr_absolute_indexed(bus, self.x);
                bus.cpu_write(addr, self.a);
                5
            }
            0x99 => {
                let (addr, _) = self.addr_absolute_indexed(bus, self.y);
                bus.cpu_write(addr, self.a);
                5
            }
            0x86 => {
                let addr = self.addr_zero_page(bus);
                bus.cpu_write(addr, self.x);
                3
            }
            0x96 => {
                let addr = self.addr_zero_page_indexed(bus, self.y);
                bus.cpu_write(addr, self.x);
                4
            }
            0x8e => {
                let addr = self.addr_absolute(bus);
                bus.cpu_write(addr, self.x);
                4
            }
            0x84 => {
                let addr = self.addr_zero_page(bus);
                bus.cpu_write(addr, self.y);
                3
            }
            0x94 => {
                let addr = self.addr_zero_page_indexed(bus, self.x);
                bus.cpu_write(addr, self.y);
                4
            }
            0x8c => {
                let addr = self.addr_absolute(bus);
                bus.cpu_write(addr, self.y);
                4
            }
            0xaa => {
                self.x = self.a;
                self.update_zero_negative(self.x);
                2
            }
            0xa8 => {
                self.y = self.a;
                self.update_zero_negative(self.y);
                2
            }
            0x8a => {
                self.lda(self.x);
                2
            }
            0x98 => {
                self.lda(self.y);
                2
            }
            0xba => {
                self.x = self.sp;
                self.update_zero_negative(self.x);
                2
            }
            0x9a => {
                self.sp = self.x;
                2
            }
            0xe8 => {
                self.x = self.x.wrapping_add(1);
                self.update_zero_negative(self.x);
                2
            }
            0xc8 => {
                self.y = self.y.wrapping_add(1);
                self.update_zero_negative(self.y);
                2
            }
            0xca => {
                self.x = self.x.wrapping_sub(1);
                self.update_zero_negative(self.x);
                2
            }
            0x88 => {
                self.y = self.y.wrapping_sub(1);
                self.update_zero_negative(self.y);
                2
            }
            0xe6 => {
                let addr = self.addr_zero_page(bus);
                self.inc_memory(bus, addr);
                5
            }
            0xf6 => {
                let addr = self.addr_zero_page_indexed(bus, self.x);
                self.inc_memory(bus, addr);
                6
            }
            0xee => {
                let addr = self.addr_absolute(bus);
                self.inc_memory(bus, addr);
                6
            }
            0xfe => {
                let (addr, _) = self.addr_absolute_indexed(bus, self.x);
                self.inc_memory(bus, addr);
                7
            }
            0xc6 => {
                let addr = self.addr_zero_page(bus);
                self.dec_memory(bus, addr);
                5
            }
            0xd6 => {
                let addr = self.addr_zero_page_indexed(bus, self.x);
                self.dec_memory(bus, addr);
                6
            }
            0xce => {
                let addr = self.addr_absolute(bus);
                self.dec_memory(bus, addr);
                6
            }
            0xde => {
                let (addr, _) = self.addr_absolute_indexed(bus, self.x);
                self.dec_memory(bus, addr);
                7
            }
            0x0a => {
                self.a = self.asl_value(self.a);
                2
            }
            0x06 => {
                let addr = self.addr_zero_page(bus);
                let value = self.asl_value(bus.cpu_read(addr));
                bus.cpu_write(addr, value);
                5
            }
            0x16 => {
                let addr = self.addr_zero_page_indexed(bus, self.x);
                let value = self.asl_value(bus.cpu_read(addr));
                bus.cpu_write(addr, value);
                6
            }
            0x0e => {
                let addr = self.addr_absolute(bus);
                let value = self.asl_value(bus.cpu_read(addr));
                bus.cpu_write(addr, value);
                6
            }
            0x1e => {
                let (addr, _) = self.addr_absolute_indexed(bus, self.x);
                let value = self.asl_value(bus.cpu_read(addr));
                bus.cpu_write(addr, value);
                7
            }
            0x4a => {
                self.a = self.lsr_value(self.a);
                2
            }
            0x46 => {
                let addr = self.addr_zero_page(bus);
                let value = self.lsr_value(bus.cpu_read(addr));
                bus.cpu_write(addr, value);
                5
            }
            0x56 => {
                let addr = self.addr_zero_page_indexed(bus, self.x);
                let value = self.lsr_value(bus.cpu_read(addr));
                bus.cpu_write(addr, value);
                6
            }
            0x4e => {
                let addr = self.addr_absolute(bus);
                let value = self.lsr_value(bus.cpu_read(addr));
                bus.cpu_write(addr, value);
                6
            }
            0x5e => {
                let (addr, _) = self.addr_absolute_indexed(bus, self.x);
                let value = self.lsr_value(bus.cpu_read(addr));
                bus.cpu_write(addr, value);
                7
            }
            0x2a => {
                self.a = self.rol_value(self.a);
                2
            }
            0x26 => {
                let addr = self.addr_zero_page(bus);
                let value = self.rol_value(bus.cpu_read(addr));
                bus.cpu_write(addr, value);
                5
            }
            0x36 => {
                let addr = self.addr_zero_page_indexed(bus, self.x);
                let value = self.rol_value(bus.cpu_read(addr));
                bus.cpu_write(addr, value);
                6
            }
            0x2e => {
                let addr = self.addr_absolute(bus);
                let value = self.rol_value(bus.cpu_read(addr));
                bus.cpu_write(addr, value);
                6
            }
            0x3e => {
                let (addr, _) = self.addr_absolute_indexed(bus, self.x);
                let value = self.rol_value(bus.cpu_read(addr));
                bus.cpu_write(addr, value);
                7
            }
            0x6a => {
                self.a = self.ror_value(self.a);
                2
            }
            0x66 => {
                let addr = self.addr_zero_page(bus);
                let value = self.ror_value(bus.cpu_read(addr));
                bus.cpu_write(addr, value);
                5
            }
            0x76 => {
                let addr = self.addr_zero_page_indexed(bus, self.x);
                let value = self.ror_value(bus.cpu_read(addr));
                bus.cpu_write(addr, value);
                6
            }
            0x6e => {
                let addr = self.addr_absolute(bus);
                let value = self.ror_value(bus.cpu_read(addr));
                bus.cpu_write(addr, value);
                6
            }
            0x7e => {
                let (addr, _) = self.addr_absolute_indexed(bus, self.x);
                let value = self.ror_value(bus.cpu_read(addr));
                bus.cpu_write(addr, value);
                7
            }
            0x48 => {
                self.push_u8(bus, self.a);
                3
            }
            0x68 => {
                self.a = self.pop_u8(bus);
                self.update_zero_negative(self.a);
                4
            }
            0x08 => {
                self.push_u8(
                    bus,
                    (self.p | StatusFlags::BREAK | StatusFlags::UNUSED).bits(),
                );
                3
            }
            0x28 => {
                self.p = StatusFlags::from_bits(self.pop_u8(bus));
                self.p.set(StatusFlags::UNUSED, true);
                self.p.set(StatusFlags::BREAK, false);
                4
            }
            0xd0 => self.branch(bus, !self.p.contains(StatusFlags::ZERO), 2),
            0xf0 => self.branch(bus, self.p.contains(StatusFlags::ZERO), 2),
            0x90 => self.branch(bus, !self.p.contains(StatusFlags::CARRY), 2),
            0xb0 => self.branch(bus, self.p.contains(StatusFlags::CARRY), 2),
            0x10 => self.branch(bus, !self.p.contains(StatusFlags::NEGATIVE), 2),
            0x30 => self.branch(bus, self.p.contains(StatusFlags::NEGATIVE), 2),
            0x50 => self.branch(bus, !self.p.contains(StatusFlags::OVERFLOW), 2),
            0x70 => self.branch(bus, self.p.contains(StatusFlags::OVERFLOW), 2),
            0xc9 => {
                let value = self.fetch_u8(bus);
                self.compare(self.a, value);
                2
            }
            0xc5 => {
                let addr = self.addr_zero_page(bus);
                self.compare(self.a, bus.cpu_read(addr));
                3
            }
            0xcd => {
                let addr = self.addr_absolute(bus);
                self.compare(self.a, bus.cpu_read(addr));
                4
            }
            0xd5 => {
                let addr = self.addr_zero_page_indexed(bus, self.x);
                self.compare(self.a, bus.cpu_read(addr));
                4
            }
            0xc1 => {
                let addr = self.addr_indexed_indirect(bus);
                self.compare(self.a, bus.cpu_read(addr));
                6
            }
            0xd1 => {
                let (addr, crossed) = self.addr_indirect_indexed(bus);
                self.compare(self.a, bus.cpu_read(addr));
                if crossed { 6 } else { 5 }
            }
            0xdd => {
                let (addr, crossed) = self.addr_absolute_indexed(bus, self.x);
                self.compare(self.a, bus.cpu_read(addr));
                if crossed { 5 } else { 4 }
            }
            0xd9 => {
                let (addr, crossed) = self.addr_absolute_indexed(bus, self.y);
                self.compare(self.a, bus.cpu_read(addr));
                if crossed { 5 } else { 4 }
            }
            0xe0 => {
                let value = self.fetch_u8(bus);
                self.compare(self.x, value);
                2
            }
            0xe4 => {
                let addr = self.addr_zero_page(bus);
                self.compare(self.x, bus.cpu_read(addr));
                3
            }
            0xec => {
                let addr = self.addr_absolute(bus);
                self.compare(self.x, bus.cpu_read(addr));
                4
            }
            0xc0 => {
                let value = self.fetch_u8(bus);
                self.compare(self.y, value);
                2
            }
            0xc4 => {
                let addr = self.addr_zero_page(bus);
                self.compare(self.y, bus.cpu_read(addr));
                3
            }
            0xcc => {
                let addr = self.addr_absolute(bus);
                self.compare(self.y, bus.cpu_read(addr));
                4
            }
            0x4c => {
                self.pc = self.addr_absolute(bus);
                3
            }
            0x6c => {
                let ptr = self.addr_absolute(bus);
                self.pc = self.read_u16_indirect_bug(bus, ptr);
                5
            }
            0x20 => {
                let target = self.addr_absolute(bus);
                let return_addr = self.pc.wrapping_sub(1);
                self.push_u16(bus, return_addr);
                self.pc = target;
                6
            }
            0x60 => {
                self.pc = self.pop_u16(bus).wrapping_add(1);
                6
            }
            0x40 => {
                self.p = StatusFlags::from_bits(self.pop_u8(bus));
                self.p.set(StatusFlags::UNUSED, true);
                self.p.set(StatusFlags::BREAK, false);
                self.pc = self.pop_u16(bus);
                6
            }
            0x00 => {
                self.pc = self.pc.wrapping_add(1);
                self.push_u16(bus, self.pc);
                self.push_u8(
                    bus,
                    (self.p | StatusFlags::BREAK | StatusFlags::UNUSED).bits(),
                );
                self.p.set(StatusFlags::INTERRUPT_DISABLE, true);
                self.pc = bus.read_u16(0xfffe);
                7
            }
            0xea => 2,
            opcode => {
                return Err(NesError::IllegalOpcode {
                    opcode,
                    pc: opcode_pc,
                });
            }
        };

        self.cycles += u64::from(cycles);
        Ok(cycles)
    }

    fn fetch_u8(&mut self, bus: &mut Bus) -> u8 {
        let value = bus.cpu_read(self.pc);
        self.pc = self.pc.wrapping_add(1);
        value
    }

    fn fetch_u16(&mut self, bus: &mut Bus) -> u16 {
        u16::from(self.fetch_u8(bus)) | (u16::from(self.fetch_u8(bus)) << 8)
    }

    fn addr_zero_page(&mut self, bus: &mut Bus) -> u16 {
        u16::from(self.fetch_u8(bus))
    }

    fn addr_zero_page_indexed(&mut self, bus: &mut Bus, index: u8) -> u16 {
        u16::from(self.fetch_u8(bus).wrapping_add(index))
    }

    fn addr_absolute(&mut self, bus: &mut Bus) -> u16 {
        self.fetch_u16(bus)
    }

    fn addr_absolute_indexed(&mut self, bus: &mut Bus, index: u8) -> (u16, bool) {
        let base = self.fetch_u16(bus);
        let addr = base.wrapping_add(u16::from(index));
        (addr, (base & 0xff00) != (addr & 0xff00))
    }

    fn addr_indexed_indirect(&mut self, bus: &mut Bus) -> u16 {
        let ptr = self.fetch_u8(bus).wrapping_add(self.x);
        let lo = bus.cpu_read(u16::from(ptr));
        let hi = bus.cpu_read(u16::from(ptr.wrapping_add(1)));
        u16::from(lo) | (u16::from(hi) << 8)
    }

    fn addr_indirect_indexed(&mut self, bus: &mut Bus) -> (u16, bool) {
        let ptr = self.fetch_u8(bus);
        let lo = bus.cpu_read(u16::from(ptr));
        let hi = bus.cpu_read(u16::from(ptr.wrapping_add(1)));
        let base = u16::from(lo) | (u16::from(hi) << 8);
        let addr = base.wrapping_add(u16::from(self.y));
        (addr, (base & 0xff00) != (addr & 0xff00))
    }

    fn lda(&mut self, value: u8) {
        self.a = value;
        self.update_zero_negative(self.a);
    }

    fn ora(&mut self, value: u8) {
        self.a |= value;
        self.update_zero_negative(self.a);
    }

    fn and(&mut self, value: u8) {
        self.a &= value;
        self.update_zero_negative(self.a);
    }

    fn eor(&mut self, value: u8) {
        self.a ^= value;
        self.update_zero_negative(self.a);
    }

    fn adc(&mut self, value: u8) {
        let carry = u16::from(self.p.contains(StatusFlags::CARRY));
        let sum = u16::from(self.a) + u16::from(value) + carry;
        let result = sum as u8;

        self.p.set(StatusFlags::CARRY, sum > 0xff);
        self.p.set(
            StatusFlags::OVERFLOW,
            (!(self.a ^ value) & (self.a ^ result) & 0x80) != 0,
        );
        self.a = result;
        self.update_zero_negative(self.a);
    }

    fn sbc(&mut self, value: u8) {
        self.adc(value ^ 0xff);
    }

    fn compare(&mut self, register: u8, value: u8) {
        let result = register.wrapping_sub(value);
        self.p.set(StatusFlags::CARRY, register >= value);
        self.update_zero_negative(result);
    }

    fn bit(&mut self, value: u8) {
        self.p.set(StatusFlags::ZERO, self.a & value == 0);
        self.p.set(StatusFlags::NEGATIVE, value & 0x80 != 0);
        self.p.set(StatusFlags::OVERFLOW, value & 0x40 != 0);
    }

    fn inc_memory(&mut self, bus: &mut Bus, addr: u16) {
        let value = bus.cpu_read(addr).wrapping_add(1);
        bus.cpu_write(addr, value);
        self.update_zero_negative(value);
    }

    fn dec_memory(&mut self, bus: &mut Bus, addr: u16) {
        let value = bus.cpu_read(addr).wrapping_sub(1);
        bus.cpu_write(addr, value);
        self.update_zero_negative(value);
    }

    fn asl_value(&mut self, value: u8) -> u8 {
        self.p.set(StatusFlags::CARRY, value & 0x80 != 0);
        let result = value << 1;
        self.update_zero_negative(result);
        result
    }

    fn lsr_value(&mut self, value: u8) -> u8 {
        self.p.set(StatusFlags::CARRY, value & 1 != 0);
        let result = value >> 1;
        self.update_zero_negative(result);
        result
    }

    fn rol_value(&mut self, value: u8) -> u8 {
        let carry_in = u8::from(self.p.contains(StatusFlags::CARRY));
        self.p.set(StatusFlags::CARRY, value & 0x80 != 0);
        let result = (value << 1) | carry_in;
        self.update_zero_negative(result);
        result
    }

    fn ror_value(&mut self, value: u8) -> u8 {
        let carry_in = if self.p.contains(StatusFlags::CARRY) {
            0x80
        } else {
            0
        };
        self.p.set(StatusFlags::CARRY, value & 1 != 0);
        let result = (value >> 1) | carry_in;
        self.update_zero_negative(result);
        result
    }

    fn branch(&mut self, bus: &mut Bus, condition: bool, base_cycles: u8) -> u8 {
        let offset = self.fetch_u8(bus) as i8;
        if !condition {
            return base_cycles;
        }

        let old_pc = self.pc;
        self.pc = self.pc.wrapping_add_signed(i16::from(offset));
        if (old_pc & 0xff00) != (self.pc & 0xff00) {
            base_cycles + 2
        } else {
            base_cycles + 1
        }
    }

    fn push_u8(&mut self, bus: &mut Bus, value: u8) {
        bus.cpu_write(0x0100 | u16::from(self.sp), value);
        self.sp = self.sp.wrapping_sub(1);
    }

    fn push_u16(&mut self, bus: &mut Bus, value: u16) {
        self.push_u8(bus, (value >> 8) as u8);
        self.push_u8(bus, value as u8);
    }

    fn pop_u8(&mut self, bus: &mut Bus) -> u8 {
        self.sp = self.sp.wrapping_add(1);
        bus.cpu_read(0x0100 | u16::from(self.sp))
    }

    fn pop_u16(&mut self, bus: &mut Bus) -> u16 {
        let lo = self.pop_u8(bus);
        let hi = self.pop_u8(bus);
        u16::from(lo) | (u16::from(hi) << 8)
    }

    fn read_u16_indirect_bug(&self, bus: &Bus, ptr: u16) -> u16 {
        let lo = bus.cpu_peek(ptr);
        let hi_addr = (ptr & 0xff00) | (ptr.wrapping_add(1) & 0x00ff);
        let hi = bus.cpu_peek(hi_addr);
        u16::from(lo) | (u16::from(hi) << 8)
    }

    fn update_zero_negative(&mut self, value: u8) {
        self.p.set(StatusFlags::ZERO, value == 0);
        self.p.set(StatusFlags::NEGATIVE, value & 0x80 != 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{InesRom, Mirroring, Nrom};

    fn bus_with_reset_vector(vector: u16) -> Bus {
        let mut prg_rom = vec![0; 16 * 1024];
        prg_rom[0x3ffc] = vector as u8;
        prg_rom[0x3ffd] = (vector >> 8) as u8;

        Bus::new(
            Nrom::new(InesRom {
                prg_rom,
                chr_rom: vec![0; 8 * 1024],
                mapper: 0,
                mirroring: Mirroring::Horizontal,
                has_chr_ram: false,
            })
            .unwrap(),
        )
    }

    fn bus_with_program(program: &[u8]) -> Bus {
        bus_with_program_at(0x8000, program)
    }

    fn bus_with_program_at(vector: u16, program: &[u8]) -> Bus {
        let mut prg_rom = vec![0xea; 16 * 1024];
        let start = (vector - 0x8000) as usize;
        prg_rom[start..start + program.len()].copy_from_slice(program);
        prg_rom[0x3ffc] = vector as u8;
        prg_rom[0x3ffd] = (vector >> 8) as u8;

        Bus::new(
            Nrom::new(InesRom {
                prg_rom,
                chr_rom: vec![0; 8 * 1024],
                mapper: 0,
                mirroring: Mirroring::Horizontal,
                has_chr_ram: false,
            })
            .unwrap(),
        )
    }

    #[test]
    fn reset_loads_vector_and_initial_registers() {
        let bus = bus_with_reset_vector(0x8123);
        let mut cpu = Cpu {
            a: 1,
            x: 2,
            y: 3,
            sp: 0,
            pc: 0,
            p: StatusFlags::CARRY,
            cycles: 99,
        };

        cpu.reset(&bus);

        assert_eq!(cpu.a, 0);
        assert_eq!(cpu.x, 0);
        assert_eq!(cpu.y, 0);
        assert_eq!(cpu.sp, 0xfd);
        assert_eq!(cpu.pc, 0x8123);
        assert_eq!(cpu.cycles, 7);
        assert!(cpu.p.contains(StatusFlags::INTERRUPT_DISABLE));
        assert!(cpu.p.contains(StatusFlags::UNUSED));
    }

    #[test]
    fn executes_small_register_program() {
        let mut bus = bus_with_program(&[
            0xa9, 0x7f, // LDA #$7f
            0xaa, // TAX
            0xe8, // INX
            0xa0, 0x00, // LDY #$00
        ]);
        let mut cpu = Cpu::default();
        cpu.reset(&bus);

        assert_eq!(cpu.step(&mut bus).unwrap(), 2);
        assert_eq!(cpu.a, 0x7f);
        assert!(!cpu.p.contains(StatusFlags::ZERO));
        assert!(!cpu.p.contains(StatusFlags::NEGATIVE));

        cpu.step(&mut bus).unwrap();
        cpu.step(&mut bus).unwrap();
        assert_eq!(cpu.x, 0x80);
        assert!(cpu.p.contains(StatusFlags::NEGATIVE));

        cpu.step(&mut bus).unwrap();
        assert_eq!(cpu.y, 0);
        assert!(cpu.p.contains(StatusFlags::ZERO));
    }

    #[test]
    fn jmp_absolute_sets_program_counter() {
        let mut bus = bus_with_program(&[0x4c, 0x34, 0x82]);
        let mut cpu = Cpu::default();
        cpu.reset(&bus);

        assert_eq!(cpu.step(&mut bus).unwrap(), 3);
        assert_eq!(cpu.pc, 0x8234);
    }

    #[test]
    fn reports_illegal_opcode_with_original_pc() {
        let mut bus = bus_with_program(&[0x02]);
        let mut cpu = Cpu::default();
        cpu.reset(&bus);

        let err = cpu.step(&mut bus).unwrap_err();

        assert_eq!(
            err,
            NesError::IllegalOpcode {
                opcode: 0x02,
                pc: 0x8000
            }
        );
    }

    #[test]
    fn stores_and_loads_zero_page_and_absolute_values() {
        let mut bus = bus_with_program(&[
            0xa9, 0x42, // LDA #$42
            0x85, 0x10, // STA $10
            0xa2, 0x24, // LDX #$24
            0x86, 0x11, // STX $11
            0xa0, 0x66, // LDY #$66
            0x8c, 0x00, 0x03, // STY $0300
            0xa5, 0x10, // LDA $10
            0xae, 0x11, 0x00, // LDX $0011
            0xac, 0x00, 0x03, // LDY $0300
        ]);
        let mut cpu = Cpu::default();
        cpu.reset(&bus);

        for _ in 0..9 {
            cpu.step(&mut bus).unwrap();
        }

        assert_eq!(cpu.a, 0x42);
        assert_eq!(cpu.x, 0x24);
        assert_eq!(cpu.y, 0x66);
        assert_eq!(bus.cpu_peek(0x0010), 0x42);
        assert_eq!(bus.cpu_peek(0x0011), 0x24);
        assert_eq!(bus.cpu_peek(0x0300), 0x66);
    }

    #[test]
    fn stack_push_pull_round_trips_accumulator_and_status() {
        let mut bus = bus_with_program(&[
            0xa9, 0x80, // LDA #$80
            0x48, // PHA
            0xa9, 0x00, // LDA #$00
            0x68, // PLA
            0x08, // PHP
            0x18, // CLC
            0x28, // PLP
        ]);
        let mut cpu = Cpu::default();
        cpu.reset(&bus);

        for _ in 0..7 {
            cpu.step(&mut bus).unwrap();
        }

        assert_eq!(cpu.a, 0x80);
        assert!(cpu.p.contains(StatusFlags::NEGATIVE));
        assert!(!cpu.p.contains(StatusFlags::ZERO));
        assert_eq!(cpu.sp, 0xfd);
    }

    #[test]
    fn branches_forward_backward_and_counts_page_cross_cycle() {
        let mut bus = bus_with_program(&[
            0xa9, 0x01, // LDA #$01 clears Z
            0xd0, 0x02, // BNE +2
            0xa9, 0x00, // skipped
            0xf0, 0x02, // BEQ not taken
            0xa9, 0x03, // LDA #$03
            0xd0, 0xfc, // BNE -4 to $8008
        ]);
        let mut cpu = Cpu::default();
        cpu.reset(&bus);

        cpu.step(&mut bus).unwrap();
        assert_eq!(cpu.step(&mut bus).unwrap(), 3);
        assert_eq!(cpu.pc, 0x8006);
        assert_eq!(cpu.step(&mut bus).unwrap(), 2);
        assert_eq!(cpu.pc, 0x8008);
        cpu.step(&mut bus).unwrap();
        assert_eq!(cpu.a, 0x03);
        assert_eq!(cpu.step(&mut bus).unwrap(), 3);
        assert_eq!(cpu.pc, 0x8008);

        let mut page_bus = bus_with_program_at(0x80fd, &[0xd0, 0x01]);
        let mut cpu = Cpu::default();
        cpu.reset(&page_bus);
        cpu.p.set(StatusFlags::ZERO, false);

        assert_eq!(cpu.step(&mut page_bus).unwrap(), 4);
        assert_eq!(cpu.pc, 0x8100);
    }

    #[test]
    fn arithmetic_logic_and_compare_update_flags() {
        let mut bus = bus_with_program(&[
            0xa9, 0x40, // LDA #$40
            0x69, 0x40, // ADC #$40 -> overflow, negative
            0x29, 0xf0, // AND #$f0
            0x49, 0x10, // EOR #$10
            0x09, 0x01, // ORA #$01
            0xc9, 0x91, // CMP #$91 -> equal
            0xe9, 0x01, // SBC #$01 -> $90 because carry set by CMP
        ]);
        let mut cpu = Cpu::default();
        cpu.reset(&bus);

        cpu.step(&mut bus).unwrap();
        assert_eq!(cpu.step(&mut bus).unwrap(), 2);
        assert_eq!(cpu.a, 0x80);
        assert!(cpu.p.contains(StatusFlags::OVERFLOW));
        assert!(cpu.p.contains(StatusFlags::NEGATIVE));

        for _ in 0..3 {
            cpu.step(&mut bus).unwrap();
        }
        assert_eq!(cpu.a, 0x91);

        cpu.step(&mut bus).unwrap();
        assert!(cpu.p.contains(StatusFlags::ZERO));
        assert!(cpu.p.contains(StatusFlags::CARRY));

        cpu.step(&mut bus).unwrap();
        assert_eq!(cpu.a, 0x90);
        assert!(cpu.p.contains(StatusFlags::NEGATIVE));
    }

    #[test]
    fn indexed_loads_and_stores_wrap_zero_page_and_count_page_cross() {
        let mut bus = bus_with_program(&[
            0xa2, 0x02, // LDX #$02
            0xa9, 0x77, // LDA #$77
            0x95, 0xff, // STA $ff,X -> $01
            0xb5, 0xff, // LDA $ff,X
            0xa0, 0x01, // LDY #$01
            0xb9, 0xff, 0x80, // LDA $80ff,Y page-cross to $8100
        ]);
        let mut cpu = Cpu::default();
        cpu.reset(&bus);

        cpu.step(&mut bus).unwrap();
        cpu.step(&mut bus).unwrap();
        assert_eq!(cpu.step(&mut bus).unwrap(), 4);
        assert_eq!(bus.cpu_peek(0x0001), 0x77);
        cpu.a = 0;
        cpu.step(&mut bus).unwrap();
        assert_eq!(cpu.a, 0x77);
        cpu.step(&mut bus).unwrap();
        assert_eq!(cpu.step(&mut bus).unwrap(), 5);
    }

    #[test]
    fn jsr_rts_and_jmp_indirect_bug_follow_6502_behavior() {
        let mut bus = bus_with_program(&[
            0x20, 0x06, 0x80, // JSR $8006
            0xa9, 0x02, // LDA #$02 after RTS
            0xea, // padding
            0xa9, 0x01, // LDA #$01 subroutine
            0x60, // RTS
        ]);
        let mut cpu = Cpu::default();
        cpu.reset(&bus);

        assert_eq!(cpu.step(&mut bus).unwrap(), 6);
        assert_eq!(cpu.pc, 0x8006);
        cpu.step(&mut bus).unwrap();
        assert_eq!(cpu.a, 1);
        assert_eq!(cpu.step(&mut bus).unwrap(), 6);
        assert_eq!(cpu.pc, 0x8003);
        cpu.step(&mut bus).unwrap();
        assert_eq!(cpu.a, 2);

        let mut bug_bus = bus_with_program(&[0x6c, 0xff, 0x02]);
        bug_bus.cpu_write(0x02ff, 0x34);
        bug_bus.cpu_write(0x0200, 0x12);
        bug_bus.cpu_write(0x0300, 0x99);
        let mut cpu = Cpu::default();
        cpu.reset(&bug_bus);

        cpu.step(&mut bug_bus).unwrap();
        assert_eq!(cpu.pc, 0x1234);
    }

    #[test]
    fn bit_shift_rotate_and_memory_inc_dec_work() {
        let mut bus = bus_with_program(&[
            0xa9, 0x40, // LDA #$40
            0x85, 0x10, // STA $10
            0x24, 0x10, // BIT $10 -> V set, Z clear
            0x0a, // ASL A -> $80
            0x2a, // ROL A -> $00 with carry set
            0x66, 0x10, // ROR $10 with carry in -> $a0
            0xe6, 0x10, // INC $10 -> $a1
            0xc6, 0x10, // DEC $10 -> $a0
            0x46, 0x10, // LSR $10 -> $50
        ]);
        let mut cpu = Cpu::default();
        cpu.reset(&bus);

        cpu.step(&mut bus).unwrap();
        cpu.step(&mut bus).unwrap();
        cpu.step(&mut bus).unwrap();
        assert!(cpu.p.contains(StatusFlags::OVERFLOW));
        assert!(!cpu.p.contains(StatusFlags::ZERO));

        cpu.step(&mut bus).unwrap();
        assert_eq!(cpu.a, 0x80);
        assert!(cpu.p.contains(StatusFlags::NEGATIVE));

        cpu.step(&mut bus).unwrap();
        assert_eq!(cpu.a, 0x00);
        assert!(cpu.p.contains(StatusFlags::CARRY));
        assert!(cpu.p.contains(StatusFlags::ZERO));

        for _ in 0..4 {
            cpu.step(&mut bus).unwrap();
        }
        assert_eq!(bus.cpu_peek(0x0010), 0x50);
        assert!(!cpu.p.contains(StatusFlags::CARRY));
    }

    #[test]
    fn indirect_addressing_modes_cover_common_table_access() {
        let mut bus = bus_with_program(&[
            0xa2, 0x04, // LDX #$04
            0xa0, 0x01, // LDY #$01
            0xa9, 0x5a, // LDA #$5a
            0x81, 0x20, // STA ($20,X) via pointer at $24/$25
            0xa9, 0x00, // LDA #$00
            0xa1, 0x20, // LDA ($20,X)
            0x91, 0x30, // STA ($30),Y via base $02ff + Y = $0300
            0xb1, 0x30, // LDA ($30),Y, page-cross
        ]);
        bus.cpu_write(0x0024, 0x40);
        bus.cpu_write(0x0025, 0x03);
        bus.cpu_write(0x0030, 0xff);
        bus.cpu_write(0x0031, 0x02);
        let mut cpu = Cpu::default();
        cpu.reset(&bus);

        for _ in 0..4 {
            cpu.step(&mut bus).unwrap();
        }
        assert_eq!(bus.cpu_peek(0x0340), 0x5a);

        cpu.step(&mut bus).unwrap();
        cpu.step(&mut bus).unwrap();
        assert_eq!(cpu.a, 0x5a);

        assert_eq!(cpu.step(&mut bus).unwrap(), 6);
        assert_eq!(bus.cpu_peek(0x0300), 0x5a);
        assert_eq!(cpu.step(&mut bus).unwrap(), 6);
        assert_eq!(cpu.a, 0x5a);
    }

    #[test]
    fn brk_pushes_return_state_and_rti_restores_it() {
        let mut prg_rom = vec![0xea; 16 * 1024];
        prg_rom[0x0000] = 0x00;
        prg_rom[0x0100] = 0x40;
        prg_rom[0x3ffc] = 0x00;
        prg_rom[0x3ffd] = 0x80;
        prg_rom[0x3ffe] = 0x00;
        prg_rom[0x3fff] = 0x81;
        let mut bus = Bus::new(
            Nrom::new(InesRom {
                prg_rom,
                chr_rom: vec![0; 8 * 1024],
                mapper: 0,
                mirroring: Mirroring::Horizontal,
                has_chr_ram: false,
            })
            .unwrap(),
        );
        let mut cpu = Cpu::default();
        cpu.reset(&bus);

        assert_eq!(cpu.step(&mut bus).unwrap(), 7);
        assert_eq!(cpu.pc, 0x8100);
        assert!(cpu.p.contains(StatusFlags::INTERRUPT_DISABLE));

        assert_eq!(cpu.step(&mut bus).unwrap(), 6);
        assert_eq!(cpu.pc, 0x8002);
        assert_eq!(cpu.sp, 0xfd);
    }

    #[test]
    fn every_official_opcode_is_implemented() {
        const OFFICIAL_OPCODES: &[u8] = &[
            0x00, 0x01, 0x05, 0x06, 0x08, 0x09, 0x0a, 0x0d, 0x0e, 0x10, 0x11, 0x15, 0x16, 0x18,
            0x19, 0x1d, 0x1e, 0x20, 0x21, 0x24, 0x25, 0x26, 0x28, 0x29, 0x2a, 0x2c, 0x2d, 0x2e,
            0x30, 0x31, 0x35, 0x36, 0x38, 0x39, 0x3d, 0x3e, 0x40, 0x41, 0x45, 0x46, 0x48, 0x49,
            0x4a, 0x4c, 0x4d, 0x4e, 0x50, 0x51, 0x55, 0x56, 0x58, 0x59, 0x5d, 0x5e, 0x60, 0x61,
            0x65, 0x66, 0x68, 0x69, 0x6a, 0x6c, 0x6d, 0x6e, 0x70, 0x71, 0x75, 0x76, 0x78, 0x79,
            0x7d, 0x7e, 0x81, 0x84, 0x85, 0x86, 0x88, 0x8a, 0x8c, 0x8d, 0x8e, 0x90, 0x91, 0x94,
            0x95, 0x96, 0x98, 0x99, 0x9a, 0x9d, 0xa0, 0xa1, 0xa2, 0xa4, 0xa5, 0xa6, 0xa8, 0xa9,
            0xaa, 0xac, 0xad, 0xae, 0xb0, 0xb1, 0xb4, 0xb5, 0xb6, 0xb8, 0xb9, 0xba, 0xbc, 0xbd,
            0xbe, 0xc0, 0xc1, 0xc4, 0xc5, 0xc6, 0xc8, 0xc9, 0xca, 0xcc, 0xcd, 0xce, 0xd0, 0xd1,
            0xd5, 0xd6, 0xd8, 0xd9, 0xdd, 0xde, 0xe0, 0xe1, 0xe4, 0xe5, 0xe6, 0xe8, 0xe9, 0xea,
            0xec, 0xed, 0xee, 0xf0, 0xf1, 0xf5, 0xf6, 0xf8, 0xf9, 0xfd, 0xfe,
        ];

        assert_eq!(OFFICIAL_OPCODES.len(), 151);

        for &opcode in OFFICIAL_OPCODES {
            let mut bus = bus_with_program(&[opcode, 0x00, 0x80]);
            let mut cpu = Cpu::default();
            cpu.reset(&bus);

            if let Err(err) = cpu.step(&mut bus) {
                panic!("official opcode {opcode:#04x} returned {err}");
            }
        }
    }
}
