use crate::{FRAME_HEIGHT, FRAME_WIDTH, Mapper, Mirroring, Nrom, VideoSink};

const NAMETABLE_RAM_SIZE: usize = 2 * 1024;
const PALETTE_RAM_SIZE: usize = 32;

const SYSTEM_PALETTE_RGB565: [u16; 64] = [
    0x6b4d, 0x0015, 0x2017, 0x4013, 0x680e, 0x8006, 0x8000, 0x7960, 0x49e0, 0x0320, 0x0380, 0x0346,
    0x02d2, 0x0000, 0x0000, 0x0000, 0xbdf7, 0x039f, 0x319f, 0x801f, 0xb817, 0xc00f, 0xc800, 0xbac0,
    0x7bc0, 0x0520, 0x05e0, 0x05ee, 0x04ff, 0x0000, 0x0000, 0x0000, 0xffff, 0x5dff, 0x7dff, 0xb5ff,
    0xf57f, 0xfd58, 0xfdc8, 0xff08, 0xdfe0, 0x8700, 0x67e8, 0x5ff7, 0x5dff, 0x738e, 0x0000, 0x0000,
    0xffff, 0xbebf, 0xcebf, 0xdebf, 0xfebf, 0xfe9b, 0xfe57, 0xff56, 0xf7f3, 0xdff5, 0xcff9, 0xc7ff,
    0xc6bf, 0xce59, 0x0000, 0x0000,
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ppu {
    ctrl: u8,
    mask: u8,
    status: u8,
    oam_addr: u8,
    oam: [u8; 256],
    v: u16,
    t: u16,
    fine_x: u8,
    write_toggle: bool,
    read_buffer: u8,
    nametable_ram: [u8; NAMETABLE_RAM_SIZE],
    palette_ram: [u8; PALETTE_RAM_SIZE],
}

impl Default for Ppu {
    fn default() -> Self {
        Self {
            ctrl: 0,
            mask: 0,
            status: 0,
            oam_addr: 0,
            oam: [0; 256],
            v: 0,
            t: 0,
            fine_x: 0,
            write_toggle: false,
            read_buffer: 0,
            nametable_ram: [0; NAMETABLE_RAM_SIZE],
            palette_ram: [0; PALETTE_RAM_SIZE],
        }
    }
}

impl Ppu {
    pub fn cpu_read(&mut self, register: u16, mapper: &mut Nrom) -> u8 {
        match register & 7 {
            2 => {
                let value = self.status;
                self.status &= !0x80;
                self.write_toggle = false;
                value
            }
            4 => self.oam[self.oam_addr as usize],
            7 => self.read_data(mapper),
            _ => 0,
        }
    }

    pub fn cpu_peek(&self, register: u16) -> u8 {
        match register & 7 {
            2 => self.status,
            4 => self.oam[self.oam_addr as usize],
            _ => 0,
        }
    }

    pub fn cpu_write(&mut self, register: u16, value: u8, mapper: &mut Nrom) {
        match register & 7 {
            0 => {
                self.ctrl = value;
                self.t = (self.t & 0xf3ff) | ((u16::from(value) & 0x03) << 10);
            }
            1 => self.mask = value,
            3 => self.oam_addr = value,
            4 => {
                self.oam[self.oam_addr as usize] = value;
                self.oam_addr = self.oam_addr.wrapping_add(1);
            }
            5 => self.write_scroll(value),
            6 => self.write_addr(value),
            7 => self.write_data(value, mapper),
            _ => {}
        }
    }

    pub fn set_vblank(&mut self, enabled: bool) {
        if enabled {
            self.status |= 0x80;
        } else {
            self.status &= !0x80;
        }
    }

    pub fn vram_addr(&self) -> u16 {
        self.v
    }

    pub fn write_oam_dma(&mut self, bytes: &[u8; 256]) {
        let start = self.oam_addr as usize;
        let first_len = 256 - start;
        self.oam[start..].copy_from_slice(&bytes[..first_len]);
        self.oam[..start].copy_from_slice(&bytes[first_len..]);
    }

    pub fn render_frame<V: VideoSink>(&self, mapper: &Nrom, video: &mut V) {
        let mut scanline = [0; FRAME_WIDTH];
        video.begin_frame();

        for y in 0..FRAME_HEIGHT {
            for (x, pixel) in scanline.iter_mut().enumerate() {
                *pixel = self.background_pixel(mapper, x, y);
            }
            self.render_sprites_for_scanline(mapper, y, &mut scanline);
            video.push_scanline(y as u16, &scanline);
        }

        video.end_frame();
    }

    fn write_scroll(&mut self, value: u8) {
        if !self.write_toggle {
            self.fine_x = value & 0x07;
            self.t = (self.t & 0xffe0) | (u16::from(value) >> 3);
        } else {
            self.t = (self.t & 0x8fff) | ((u16::from(value) & 0x07) << 12);
            self.t = (self.t & 0xfc1f) | ((u16::from(value) & 0xf8) << 2);
        }
        self.write_toggle = !self.write_toggle;
    }

    fn write_addr(&mut self, value: u8) {
        if !self.write_toggle {
            self.t = (self.t & 0x00ff) | ((u16::from(value) & 0x3f) << 8);
        } else {
            self.t = (self.t & 0xff00) | u16::from(value);
            self.v = self.t;
        }
        self.write_toggle = !self.write_toggle;
    }

    fn read_data(&mut self, mapper: &mut Nrom) -> u8 {
        let addr = self.v & 0x3fff;
        let value = self.ppu_read(addr, mapper);
        self.increment_vram_addr();

        if addr >= 0x3f00 {
            self.read_buffer = self.ppu_read(addr - 0x1000, mapper);
            value
        } else {
            let buffered = self.read_buffer;
            self.read_buffer = value;
            buffered
        }
    }

    fn write_data(&mut self, value: u8, mapper: &mut Nrom) {
        self.ppu_write(self.v & 0x3fff, value, mapper);
        self.increment_vram_addr();
    }

    fn increment_vram_addr(&mut self) {
        let increment = if self.ctrl & 0x04 == 0 { 1 } else { 32 };
        self.v = self.v.wrapping_add(increment) & 0x7fff;
    }

    fn ppu_read(&self, addr: u16, mapper: &Nrom) -> u8 {
        match addr & 0x3fff {
            0x0000..=0x1fff => mapper.ppu_read(addr),
            0x2000..=0x3eff => self.nametable_ram[self.nametable_index(addr, mapper.mirroring())],
            0x3f00..=0x3fff => self.palette_ram[palette_index(addr)],
            _ => unreachable!(),
        }
    }

    fn ppu_write(&mut self, addr: u16, value: u8, mapper: &mut Nrom) {
        match addr & 0x3fff {
            0x0000..=0x1fff => mapper.ppu_write(addr, value),
            0x2000..=0x3eff => {
                let index = self.nametable_index(addr, mapper.mirroring());
                self.nametable_ram[index] = value;
            }
            0x3f00..=0x3fff => self.palette_ram[palette_index(addr)] = value,
            _ => unreachable!(),
        }
    }

    fn nametable_index(&self, addr: u16, mirroring: Mirroring) -> usize {
        let index = (addr - 0x2000) as usize % 0x1000;
        let table = index / 0x400;
        let offset = index % 0x400;
        match mirroring {
            Mirroring::Vertical => (table % 2) * 0x400 + offset,
            Mirroring::Horizontal => (table / 2) * 0x400 + offset,
        }
    }

    fn background_pixel(&self, mapper: &Nrom, x: usize, y: usize) -> u16 {
        if self.mask & 0x08 == 0 {
            return self.palette_color(0);
        }

        let nametable_base = 0x2000 | ((u16::from(self.ctrl) & 0x03) << 10);
        let tile_x = x / 8;
        let tile_y = y / 8;
        let fine_y = y % 8;
        let fine_x = x % 8;

        let nametable_addr = nametable_base + (tile_y * 32 + tile_x) as u16;
        let tile = self.ppu_read(nametable_addr, mapper);
        let pattern_base = if self.ctrl & 0x10 == 0 {
            0x0000
        } else {
            0x1000
        };
        let pattern_addr = pattern_base + u16::from(tile) * 16 + fine_y as u16;
        let plane0 = mapper.ppu_read(pattern_addr);
        let plane1 = mapper.ppu_read(pattern_addr + 8);
        let bit = 7 - fine_x;
        let color = ((plane0 >> bit) & 1) | (((plane1 >> bit) & 1) << 1);

        let palette = if color == 0 {
            0
        } else {
            let attribute_addr = nametable_base + 0x03c0 + ((tile_y / 4) * 8 + (tile_x / 4)) as u16;
            let attribute = self.ppu_read(attribute_addr, mapper);
            let shift = ((tile_y % 4) / 2) * 4 + ((tile_x % 4) / 2) * 2;
            ((attribute >> shift) & 0x03) * 4 + color
        };

        self.palette_color(palette)
    }

    fn render_sprites_for_scanline(
        &self,
        mapper: &Nrom,
        y: usize,
        scanline: &mut [u16; FRAME_WIDTH],
    ) {
        if self.mask & 0x10 == 0 {
            return;
        }

        for sprite in self.oam.chunks_exact(4).rev() {
            let sprite_y = usize::from(sprite[0]) + 1;
            if y < sprite_y || y >= sprite_y + 8 {
                continue;
            }

            let tile = sprite[1];
            let attributes = sprite[2];
            let sprite_x = usize::from(sprite[3]);
            let flip_horizontal = attributes & 0x40 != 0;
            let flip_vertical = attributes & 0x80 != 0;
            let behind_background = attributes & 0x20 != 0;
            let palette_base = 0x10 + (attributes & 0x03) * 4;
            let row = if flip_vertical {
                7 - (y - sprite_y)
            } else {
                y - sprite_y
            };
            let pattern_base = if self.ctrl & 0x08 == 0 {
                0x0000
            } else {
                0x1000
            };
            let pattern_addr = pattern_base + u16::from(tile) * 16 + row as u16;
            let plane0 = mapper.ppu_read(pattern_addr);
            let plane1 = mapper.ppu_read(pattern_addr + 8);

            for column in 0..8 {
                let x = sprite_x + column;
                if x >= FRAME_WIDTH {
                    break;
                }

                let bit = if flip_horizontal { column } else { 7 - column };
                let color = ((plane0 >> bit) & 1) | (((plane1 >> bit) & 1) << 1);
                if color == 0 {
                    continue;
                }

                if behind_background && scanline[x] != self.palette_color(0) {
                    continue;
                }

                scanline[x] = self.palette_color(palette_base + color);
            }
        }
    }

    fn palette_color(&self, palette_index_value: u8) -> u16 {
        let nes_color =
            self.palette_ram[palette_index(0x3f00 + u16::from(palette_index_value))] & 0x3f;
        SYSTEM_PALETTE_RGB565[nes_color as usize]
    }
}

fn palette_index(addr: u16) -> usize {
    let mut index = (addr as usize - 0x3f00) % PALETTE_RAM_SIZE;
    if matches!(index, 0x10 | 0x14 | 0x18 | 0x1c) {
        index -= 0x10;
    }
    index
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::InesRom;

    #[derive(Default)]
    struct FrameSink {
        pixels: Vec<u16>,
    }

    impl VideoSink for FrameSink {
        fn begin_frame(&mut self) {
            self.pixels = vec![0; FRAME_WIDTH * FRAME_HEIGHT];
        }

        fn push_scanline(&mut self, y: u16, pixels: &[u16; FRAME_WIDTH]) {
            let start = usize::from(y) * FRAME_WIDTH;
            self.pixels[start..start + FRAME_WIDTH].copy_from_slice(pixels);
        }

        fn end_frame(&mut self) {}
    }

    fn mapper(mirroring: Mirroring) -> Nrom {
        Nrom::new(InesRom {
            prg_rom: vec![0; 16 * 1024],
            chr_rom: vec![0; 8 * 1024],
            mapper: 0,
            mirroring,
            has_chr_ram: true,
        })
        .unwrap()
    }

    #[test]
    fn status_read_clears_vblank_and_addr_latch() {
        let mut ppu = Ppu::default();
        let mut mapper = mapper(Mirroring::Horizontal);

        ppu.set_vblank(true);
        ppu.cpu_write(6, 0x21, &mut mapper);
        assert_eq!(ppu.cpu_read(2, &mut mapper) & 0x80, 0x80);
        assert_eq!(ppu.cpu_read(2, &mut mapper) & 0x80, 0);

        ppu.cpu_write(6, 0x22, &mut mapper);
        ppu.cpu_write(6, 0x00, &mut mapper);
        assert_eq!(ppu.vram_addr(), 0x2200);
    }

    #[test]
    fn ppudata_writes_increment_vram_addr() {
        let mut ppu = Ppu::default();
        let mut mapper = mapper(Mirroring::Horizontal);

        ppu.cpu_write(0, 0x04, &mut mapper);
        ppu.cpu_write(6, 0x20, &mut mapper);
        ppu.cpu_write(6, 0x00, &mut mapper);
        ppu.cpu_write(7, 0x42, &mut mapper);

        assert_eq!(ppu.vram_addr(), 0x2020);
        ppu.cpu_write(6, 0x20, &mut mapper);
        ppu.cpu_write(6, 0x00, &mut mapper);
        ppu.cpu_read(7, &mut mapper);
        assert_eq!(ppu.cpu_read(7, &mut mapper), 0x42);
    }

    #[test]
    fn palette_mirrors_universal_background_entries() {
        let mut ppu = Ppu::default();
        let mut mapper = mapper(Mirroring::Horizontal);

        ppu.cpu_write(6, 0x3f, &mut mapper);
        ppu.cpu_write(6, 0x10, &mut mapper);
        ppu.cpu_write(7, 0x2a, &mut mapper);
        ppu.cpu_write(6, 0x3f, &mut mapper);
        ppu.cpu_write(6, 0x00, &mut mapper);

        assert_eq!(ppu.cpu_read(7, &mut mapper), 0x2a);
    }

    #[test]
    fn render_frame_draws_enabled_8x8_sprites() {
        let mut ppu = Ppu::default();
        let mut mapper = mapper(Mirroring::Horizontal);

        ppu.cpu_write(6, 0x00, &mut mapper);
        ppu.cpu_write(6, 0x10, &mut mapper);
        for _ in 0..8 {
            ppu.cpu_write(7, 0xff, &mut mapper);
        }
        for _ in 0..8 {
            ppu.cpu_write(7, 0x00, &mut mapper);
        }

        ppu.cpu_write(6, 0x3f, &mut mapper);
        ppu.cpu_write(6, 0x11, &mut mapper);
        ppu.cpu_write(7, 0x30, &mut mapper);

        ppu.cpu_write(1, 0x10, &mut mapper);
        let mut oam = [0xff; 256];
        oam[0..4].copy_from_slice(&[9, 1, 0, 20]);
        ppu.write_oam_dma(&oam);

        let mut frame = FrameSink::default();
        ppu.render_frame(&mapper, &mut frame);

        assert_eq!(
            frame.pixels[10 * FRAME_WIDTH + 20],
            SYSTEM_PALETTE_RGB565[0x30]
        );
        assert_eq!(
            frame.pixels[10 * FRAME_WIDTH + 27],
            SYSTEM_PALETTE_RGB565[0x30]
        );
        assert_eq!(
            frame.pixels[10 * FRAME_WIDTH + 28],
            SYSTEM_PALETTE_RGB565[0]
        );
    }
}
