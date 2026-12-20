use std::ops::BitOr;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Styles(u8);

impl Styles {
    pub const NONE: Self = Self(0b00000000);
    pub const BOLD: Self = Self(0b00000001);
    pub const DIM: Self = Self(0b00000010);
    pub const ITALIC: Self = Self(0b00000100);
    pub const UNDERLINE: Self = Self(0b00001000);
    pub const REVERSE: Self = Self(0b00010000);
    pub const STRIKETHROUGH: Self = Self(0b00100000);

    pub fn contains(self, other: Self) -> bool {
        (self.0 & other.0) == other.0
    }
}

impl BitOr for Styles {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        let bits = self.0 | rhs.0;
        Styles(bits)
    }
}

pub fn styles(styles: Styles) {
    if styles.contains(Styles::BOLD) {
        print!("\x1b[1m")
    }
    if styles.contains(Styles::DIM) {
        print!("\x1b[2m")
    }
    if styles.contains(Styles::ITALIC) {
        print!("\x1b[3m")
    }
    if styles.contains(Styles::UNDERLINE) {
        print!("\x1b[4m")
    }
    if styles.contains(Styles::REVERSE) {
        print!("\x1b[7m")
    }
    if styles.contains(Styles::STRIKETHROUGH) {
        print!("\x1b[9m")
    }
}

pub fn styles_reset() {
    print!("\x1b[22;23;24;27;29m");
}