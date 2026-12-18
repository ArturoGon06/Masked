use std::ops::BitOr;
use mephi::{KeyEvent, Keys, Modifiers};

pub const NONE: KeyMod = KeyMod(0b000);
pub const SHIFT: KeyMod = KeyMod(0b001);
pub const ALT: KeyMod = KeyMod(0b010);
pub const CTRL: KeyMod = KeyMod(0b100);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyMod(u8);

impl BitOr for KeyMod {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        let bits = self.0 | rhs.0;
        KeyMod(bits)
    }
}

pub(crate) fn mod_convert(modifiers: Modifiers) -> KeyMod {
    let mut mods = NONE;
    if modifiers.ctrl == true {
        mods = mods | CTRL;
    }
    if modifiers.shift == true {
        mods = mods | SHIFT;
    }
    if modifiers.alt == true {
        mods = mods | ALT;
    }
    mods
}

pub(crate) fn key_matches(event: KeyEvent, mods: KeyMod, key: Keys) -> bool {
    let actual_mods = mod_convert(event.modifiers);
    actual_mods == mods && event.key == key
}

