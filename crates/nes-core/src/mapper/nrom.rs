use crate::{InesRom, Mapper, Mirroring, NesError, NesResult};

const PRG_BANK_SIZE: usize = 16 * 1024;
const CHR_SIZE: usize = 8 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Nrom {
    prg_rom: Vec<u8>,
    chr: Vec<u8>,
    chr_is_ram: bool,
    mirroring: Mirroring,
}

impl Nrom {
    pub fn new(rom: InesRom) -> NesResult<Self> {
        if rom.mapper != 0 {
            return Err(NesError::UnsupportedMapper(rom.mapper));
        }

        if rom.prg_rom.len() != PRG_BANK_SIZE && rom.prg_rom.len() != PRG_BANK_SIZE * 2 {
            return Err(NesError::InvalidPrgSize);
        }

        if rom.chr_rom.len() != CHR_SIZE {
            return Err(NesError::InvalidChrSize);
        }

        Ok(Self {
            prg_rom: rom.prg_rom,
            chr: rom.chr_rom,
            chr_is_ram: rom.has_chr_ram,
            mirroring: rom.mirroring,
        })
    }

    fn prg_index(&self, addr: u16) -> Option<usize> {
        if addr < 0x8000 {
            return None;
        }

        let mut index = (addr - 0x8000) as usize;
        if self.prg_rom.len() == PRG_BANK_SIZE {
            index %= PRG_BANK_SIZE;
        }
        Some(index)
    }
}

impl Mapper for Nrom {
    fn cpu_read(&self, addr: u16) -> u8 {
        self.prg_index(addr)
            .map(|index| self.prg_rom[index])
            .unwrap_or(0)
    }

    fn cpu_write(&mut self, _addr: u16, _value: u8) {}

    fn ppu_read(&self, addr: u16) -> u8 {
        self.chr[(addr as usize) % CHR_SIZE]
    }

    fn ppu_write(&mut self, addr: u16, value: u8) {
        if self.chr_is_ram {
            self.chr[(addr as usize) % CHR_SIZE] = value;
        }
    }

    fn mirroring(&self) -> Mirroring {
        self.mirroring
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn nrom(prg_banks: usize, has_chr_ram: bool) -> Nrom {
        let prg_rom = (0..prg_banks * PRG_BANK_SIZE)
            .map(|value| value as u8)
            .collect();
        Nrom::new(InesRom {
            prg_rom,
            chr_rom: vec![0; CHR_SIZE],
            mapper: 0,
            mirroring: Mirroring::Horizontal,
            has_chr_ram,
        })
        .unwrap()
    }

    #[test]
    fn mirrors_16kb_prg_rom() {
        let mapper = nrom(1, false);

        assert_eq!(mapper.cpu_read(0x8000), 0);
        assert_eq!(mapper.cpu_read(0xc000), 0);
        assert_eq!(mapper.cpu_read(0xbfff), 0xff);
        assert_eq!(mapper.cpu_read(0xffff), 0xff);
    }

    #[test]
    fn maps_32kb_prg_rom_directly() {
        let mapper = nrom(2, false);

        assert_eq!(mapper.cpu_read(0x8000), 0);
        assert_eq!(mapper.cpu_read(0xc000), 0);
        assert_eq!(mapper.cpu_read(0xffff), 0xff);
    }

    #[test]
    fn writes_only_to_chr_ram() {
        let mut chr_rom = nrom(1, false);
        chr_rom.ppu_write(0, 0x42);
        assert_eq!(chr_rom.ppu_read(0), 0);

        let mut chr_ram = nrom(1, true);
        chr_ram.ppu_write(0, 0x42);
        assert_eq!(chr_ram.ppu_read(0), 0x42);
    }
}
