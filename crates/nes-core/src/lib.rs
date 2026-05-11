pub mod bus;
pub mod cartridge;
pub mod controller;
pub mod cpu;
pub mod error;
pub mod mapper;
pub mod ppu;

pub use bus::Bus;
pub use cartridge::ines::{InesRom, Mirroring};
pub use controller::{Controller, ControllerState};
pub use cpu::{Cpu, StatusFlags};
pub use error::NesError;
pub use mapper::{Mapper, nrom::Nrom};
pub use ppu::Ppu;

pub type NesResult<T> = Result<T, NesError>;

pub const FRAME_WIDTH: usize = 256;
pub const FRAME_HEIGHT: usize = 240;

const CPU_CYCLES_PER_FRAME: u32 = 29_781;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameInfo {
    pub frame_number: u64,
    pub cpu_cycles: u32,
    pub frame_ready: bool,
}

pub trait VideoSink {
    fn begin_frame(&mut self);
    fn push_scanline(&mut self, y: u16, pixels: &[u16; FRAME_WIDTH]);
    fn end_frame(&mut self);
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Nes {
    pub cpu: Cpu,
    pub bus: Bus,
    frame_number: u64,
}

impl Nes {
    pub fn from_ines(rom: &[u8]) -> NesResult<Self> {
        let rom = InesRom::parse(rom)?;
        let mapper = Nrom::new(rom)?;
        let bus = Bus::new(mapper);
        let mut nes = Self {
            cpu: Cpu::default(),
            bus,
            frame_number: 0,
        };
        nes.reset();
        Ok(nes)
    }

    pub fn reset(&mut self) {
        self.cpu.reset(&self.bus);
    }

    pub fn set_controller1(&mut self, state: ControllerState) {
        self.bus.set_controller1(state);
    }

    pub fn step_cpu(&mut self) -> NesResult<u8> {
        self.cpu.step(&mut self.bus)
    }

    pub fn run_frame<V: VideoSink>(&mut self, video: &mut V) -> NesResult<FrameInfo> {
        self.bus.set_vblank(false);
        let start_cycles = self.cpu.cycles;
        while self.cpu.cycles - start_cycles < u64::from(CPU_CYCLES_PER_FRAME) {
            self.step_cpu()?;
        }

        self.bus.render_frame(video);
        self.bus.set_vblank(true);
        self.frame_number += 1;

        Ok(FrameInfo {
            frame_number: self.frame_number,
            cpu_cycles: (self.cpu.cycles - start_cycles) as u32,
            frame_ready: true,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct CountingSink {
        begun: bool,
        ended: bool,
        scanlines: usize,
    }

    impl VideoSink for CountingSink {
        fn begin_frame(&mut self) {
            self.begun = true;
        }

        fn push_scanline(&mut self, y: u16, pixels: &[u16; FRAME_WIDTH]) {
            assert_eq!(usize::from(y), self.scanlines);
            assert_eq!(pixels.len(), FRAME_WIDTH);
            self.scanlines += 1;
        }

        fn end_frame(&mut self) {
            self.ended = true;
        }
    }

    fn nrom_with_nops() -> Vec<u8> {
        let mut bytes = vec![0; 16];
        bytes[0..4].copy_from_slice(b"NES\x1a");
        bytes[4] = 1;
        bytes[5] = 1;

        let mut prg = vec![0xea; 16 * 1024];
        prg[0x3ffc] = 0x00;
        prg[0x3ffd] = 0x80;
        bytes.extend(prg);
        bytes.extend(vec![0; 8 * 1024]);
        bytes
    }

    #[test]
    fn run_frame_steps_cpu_and_emits_scanlines() {
        let mut nes = Nes::from_ines(&nrom_with_nops()).unwrap();
        let mut sink = CountingSink::default();

        let info = nes.run_frame(&mut sink).unwrap();

        assert_eq!(info.frame_number, 1);
        assert!(info.frame_ready);
        assert!(info.cpu_cycles >= 29_781);
        assert!(sink.begun);
        assert_eq!(sink.scanlines, FRAME_HEIGHT);
        assert!(sink.ended);
    }
}
