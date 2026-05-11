use crate::{Controller, ControllerState, Mapper, Nrom, Ppu, VideoSink};

const CPU_RAM_SIZE: usize = 2 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bus {
    ram: [u8; CPU_RAM_SIZE],
    ppu: Ppu,
    mapper: Nrom,
    controller1: Controller,
    controller2: Controller,
}

impl Bus {
    pub fn new(mapper: Nrom) -> Self {
        Self {
            ram: [0; CPU_RAM_SIZE],
            ppu: Ppu::default(),
            mapper,
            controller1: Controller::default(),
            controller2: Controller::default(),
        }
    }

    pub fn cpu_read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x1fff => self.ram[(addr as usize) & 0x07ff],
            0x2000..=0x3fff => self.ppu.cpu_read(addr, &mut self.mapper),
            0x4016 => self.controller1.read(),
            0x4017 => self.controller2.read(),
            0x4000..=0x4015 | 0x4018..=0x401f => 0,
            0x4020..=0xffff => self.mapper.cpu_read(addr),
        }
    }

    pub fn cpu_peek(&self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x1fff => self.ram[(addr as usize) & 0x07ff],
            0x2000..=0x3fff => self.ppu.cpu_peek(addr),
            0x4000..=0x401f => 0,
            0x4020..=0xffff => self.mapper.cpu_read(addr),
        }
    }

    pub fn cpu_write(&mut self, addr: u16, value: u8) {
        match addr {
            0x0000..=0x1fff => self.ram[(addr as usize) & 0x07ff] = value,
            0x2000..=0x3fff => self.ppu.cpu_write(addr, value, &mut self.mapper),
            0x4014 => self.write_oam_dma(value),
            0x4016 => {
                self.controller1.write_strobe(value);
                self.controller2.write_strobe(value);
            }
            0x4000..=0x4015 | 0x4017..=0x401f => {}
            0x4020..=0xffff => self.mapper.cpu_write(addr, value),
        }
    }

    pub fn read_u16(&self, addr: u16) -> u16 {
        u16::from(self.cpu_peek(addr)) | (u16::from(self.cpu_peek(addr.wrapping_add(1))) << 8)
    }

    pub fn set_controller1(&mut self, state: ControllerState) {
        self.controller1.set_state(state);
    }

    pub fn mapper(&self) -> &Nrom {
        &self.mapper
    }

    pub fn ppu(&self) -> &Ppu {
        &self.ppu
    }

    pub fn set_vblank(&mut self, enabled: bool) {
        self.ppu.set_vblank(enabled);
    }

    pub fn render_frame<V: VideoSink>(&self, video: &mut V) {
        self.ppu.render_frame(&self.mapper, video);
    }

    fn write_oam_dma(&mut self, page: u8) {
        let base = u16::from(page) << 8;
        let mut bytes = [0; 256];
        for (offset, byte) in bytes.iter_mut().enumerate() {
            *byte = self.cpu_read(base | offset as u16);
        }
        self.ppu.write_oam_dma(&bytes);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{InesRom, Mirroring};

    fn bus() -> Bus {
        Bus::new(
            Nrom::new(InesRom {
                prg_rom: vec![0; 16 * 1024],
                chr_rom: vec![0; 8 * 1024],
                mapper: 0,
                mirroring: Mirroring::Horizontal,
                has_chr_ram: false,
            })
            .unwrap(),
        )
    }

    #[test]
    fn mirrors_internal_ram() {
        let mut bus = bus();

        bus.cpu_write(0x0002, 0x42);

        assert_eq!(bus.cpu_read(0x0002), 0x42);
        assert_eq!(bus.cpu_read(0x0802), 0x42);
        assert_eq!(bus.cpu_read(0x1002), 0x42);
        assert_eq!(bus.cpu_read(0x1802), 0x42);
    }

    #[test]
    fn mirrors_ppu_registers() {
        let mut bus = bus();

        bus.cpu_write(0x2003, 0x02);
        bus.cpu_write(0x2004, 0x80);
        bus.cpu_write(0x2003, 0x02);

        assert_eq!(bus.cpu_read(0x2004), 0x80);
        assert_eq!(bus.cpu_read(0x200c), 0x80);
        assert_eq!(bus.cpu_read(0x3ffc), 0x80);
    }

    #[test]
    fn reads_controller1_through_cpu_map() {
        let mut bus = bus();
        bus.set_controller1(ControllerState {
            a: true,
            start: true,
            right: true,
            ..ControllerState::default()
        });

        bus.cpu_write(0x4016, 1);
        bus.cpu_write(0x4016, 0);

        let reads = (0..8).map(|_| bus.cpu_read(0x4016)).collect::<Vec<_>>();
        assert_eq!(reads, vec![1, 0, 0, 1, 0, 0, 0, 1]);
    }

    #[test]
    fn oam_dma_copies_cpu_page_to_ppu_oam() {
        let mut bus = bus();
        for value in 0_u8..=255 {
            bus.cpu_write(0x0200 + u16::from(value), value);
        }

        bus.cpu_write(0x2003, 0);
        bus.cpu_write(0x4014, 0x02);

        for expected in 0_u8..=255 {
            assert_eq!(bus.cpu_read(0x2004), expected);
            bus.cpu_write(0x2003, expected.wrapping_add(1));
        }
    }
}
