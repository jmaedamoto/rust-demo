use core::ops::{BitOr, BitOrAssign};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct StatusFlags(u8);

impl StatusFlags {
    pub const CARRY: Self = Self(0b0000_0001);
    pub const ZERO: Self = Self(0b0000_0010);
    pub const INTERRUPT_DISABLE: Self = Self(0b0000_0100);
    pub const DECIMAL: Self = Self(0b0000_1000);
    pub const BREAK: Self = Self(0b0001_0000);
    pub const UNUSED: Self = Self(0b0010_0000);
    pub const OVERFLOW: Self = Self(0b0100_0000);
    pub const NEGATIVE: Self = Self(0b1000_0000);

    pub const fn bits(self) -> u8 {
        self.0
    }

    pub const fn from_bits(bits: u8) -> Self {
        Self(bits)
    }

    pub const fn contains(self, flag: Self) -> bool {
        self.0 & flag.0 == flag.0
    }

    pub fn set(&mut self, flag: Self, enabled: bool) {
        if enabled {
            self.0 |= flag.0;
        } else {
            self.0 &= !flag.0;
        }
    }
}

impl BitOr for StatusFlags {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self::Output {
        Self(self.0 | rhs.0)
    }
}

impl BitOrAssign for StatusFlags {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
    }
}
