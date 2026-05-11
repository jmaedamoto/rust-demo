use crate::{NesError, NesResult};

const INES_HEADER_LEN: usize = 16;
const PRG_BANK_SIZE: usize = 16 * 1024;
const CHR_BANK_SIZE: usize = 8 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mirroring {
    Horizontal,
    Vertical,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InesRom {
    pub prg_rom: Vec<u8>,
    pub chr_rom: Vec<u8>,
    pub mapper: u8,
    pub mirroring: Mirroring,
    pub has_chr_ram: bool,
}

impl InesRom {
    pub fn parse(bytes: &[u8]) -> NesResult<Self> {
        let header = bytes
            .get(..INES_HEADER_LEN)
            .ok_or(NesError::InvalidInesHeader)?;

        if &header[0..4] != b"NES\x1a" {
            return Err(NesError::InvalidInesHeader);
        }

        let flags6 = header[6];
        let flags7 = header[7];

        if flags6 & 0b0000_0100 != 0 {
            return Err(NesError::UnsupportedTrainer);
        }

        if flags7 & 0b0000_1100 == 0b0000_1000 {
            return Err(NesError::UnsupportedNes2);
        }

        let mapper = (flags6 >> 4) | (flags7 & 0b1111_0000);
        if mapper != 0 {
            return Err(NesError::UnsupportedMapper(mapper));
        }

        let prg_banks = header[4] as usize;
        let chr_banks = header[5] as usize;

        if prg_banks == 0 {
            return Err(NesError::InvalidPrgSize);
        }

        let prg_len = prg_banks
            .checked_mul(PRG_BANK_SIZE)
            .ok_or(NesError::InvalidPrgSize)?;
        let chr_len = chr_banks
            .checked_mul(CHR_BANK_SIZE)
            .ok_or(NesError::InvalidChrSize)?;
        let payload_len = prg_len.checked_add(chr_len).ok_or(NesError::RomTooSmall)?;
        let payload_end = INES_HEADER_LEN
            .checked_add(payload_len)
            .ok_or(NesError::RomTooSmall)?;

        if bytes.len() < payload_end {
            return Err(NesError::RomTooSmall);
        }

        let prg_start = INES_HEADER_LEN;
        let chr_start = prg_start + prg_len;
        let has_chr_ram = chr_banks == 0;
        let chr_rom = if has_chr_ram {
            vec![0; CHR_BANK_SIZE]
        } else {
            bytes[chr_start..chr_start + chr_len].to_vec()
        };

        Ok(Self {
            prg_rom: bytes[prg_start..chr_start].to_vec(),
            chr_rom,
            mapper,
            mirroring: if flags6 & 0b0000_0001 == 0 {
                Mirroring::Horizontal
            } else {
                Mirroring::Vertical
            },
            has_chr_ram,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rom(prg_banks: u8, chr_banks: u8, flags6: u8, flags7: u8) -> Vec<u8> {
        let mut bytes = vec![0; INES_HEADER_LEN];
        bytes[0..4].copy_from_slice(b"NES\x1a");
        bytes[4] = prg_banks;
        bytes[5] = chr_banks;
        bytes[6] = flags6;
        bytes[7] = flags7;
        bytes.extend(vec![0xaa; prg_banks as usize * PRG_BANK_SIZE]);
        bytes.extend(vec![0xbb; chr_banks as usize * CHR_BANK_SIZE]);
        bytes
    }

    #[test]
    fn parses_mapper0_rom() {
        let parsed = InesRom::parse(&rom(1, 1, 0, 0)).unwrap();

        assert_eq!(parsed.mapper, 0);
        assert_eq!(parsed.mirroring, Mirroring::Horizontal);
        assert_eq!(parsed.prg_rom.len(), PRG_BANK_SIZE);
        assert_eq!(parsed.chr_rom.len(), CHR_BANK_SIZE);
        assert!(!parsed.has_chr_ram);
    }

    #[test]
    fn allocates_chr_ram_when_chr_rom_is_absent() {
        let parsed = InesRom::parse(&rom(1, 0, 1, 0)).unwrap();

        assert_eq!(parsed.mirroring, Mirroring::Vertical);
        assert_eq!(parsed.chr_rom.len(), CHR_BANK_SIZE);
        assert!(parsed.has_chr_ram);
    }

    #[test]
    fn rejects_unsupported_mapper() {
        let err = InesRom::parse(&rom(1, 1, 0b0001_0000, 0)).unwrap_err();

        assert_eq!(err, NesError::UnsupportedMapper(1));
    }
}
