use std::fmt;
use mephi::MError;
#[derive(Debug, PartialEq)]
pub enum Unmask {
    InvalidTickRate,
    Mephi(MError),
    InvalidHexCode,
    InvalidHSL,
    Overflow,
    Zero,
}

impl fmt::Display for Unmask {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Unmask::InvalidTickRate => write!(f, "Invalid tick rate"),
            Unmask::Mephi(mephi_err) => write!(f, "{}", mephi_err),
            Unmask::InvalidHexCode => write!(f, "Invalid hex code"),
            Unmask::InvalidHSL => write!(f, "Invalid HSL range"),
            Unmask::Overflow => write!(f, "Overflow"),
            Unmask::Zero => write!(f, "Zero"),
        }
    }
}

impl From<MError> for Unmask {
    fn from(err: MError) -> Self {
        Self::Mephi(err)
    }
}
impl std::error::Error for Unmask {}