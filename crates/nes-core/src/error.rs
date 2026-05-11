use core::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NesError {
    InvalidInesHeader,
    UnsupportedNes2,
    UnsupportedTrainer,
    UnsupportedMapper(u8),
    InvalidPrgSize,
    InvalidChrSize,
    IllegalOpcode { opcode: u8, pc: u16 },
    RomTooSmall,
}

impl fmt::Display for NesError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInesHeader => write!(f, "invalid iNES header"),
            Self::UnsupportedNes2 => write!(f, "NES 2.0 ROMs are not supported yet"),
            Self::UnsupportedTrainer => write!(f, "trainer ROMs are not supported yet"),
            Self::UnsupportedMapper(mapper) => write!(f, "mapper {mapper} is not supported yet"),
            Self::InvalidPrgSize => write!(f, "invalid PRG ROM size"),
            Self::InvalidChrSize => write!(f, "invalid CHR ROM size"),
            Self::IllegalOpcode { opcode, pc } => {
                write!(f, "illegal opcode {opcode:#04x} at {pc:#06x}")
            }
            Self::RomTooSmall => write!(f, "ROM data is smaller than the iNES header declares"),
        }
    }
}

impl std::error::Error for NesError {}
