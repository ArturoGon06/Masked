use crate::error::Unmask;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Colors {
    pub(crate) r: u8,
    pub(crate) g: u8,
    pub(crate) b: u8,
}

pub const fn rgb(r: u8, g: u8, b: u8) -> Colors {
    Colors { r, g, b }
}

pub fn hex(value: &str) -> Result<Colors, Unmask> {
    if !value.starts_with("#") || value.len() != 7  {
        return Err(Unmask::InvalidHexCode);
    }
    if !value.chars().skip(1).all(|c| c.is_ascii_hexdigit()) {
        return Err(Unmask::InvalidHexCode);
    }
    let r = &value[1..=2];
    let g = &value[3..=4];
    let b = &value[5..=6];
    let r = u8::from_str_radix(r, 16).map_err(|_| Unmask::InvalidHexCode)?;
    let g = u8::from_str_radix(g, 16).map_err(|_| Unmask::InvalidHexCode)?;
    let b = u8::from_str_radix(b, 16).map_err(|_| Unmask::InvalidHexCode)?;
    Ok(rgb(r, g, b))
}

pub fn hsl(h: f64, s: f64, l: f64) -> Result<Colors, Unmask> {
    if !(0.0..=360.0).contains(&h) || !(0.0..=100.0).contains(&s) || !(0.0..=100.0).contains(&l) {
        return Err(Unmask::InvalidHSL);
    }
    let s_f = s / 100.0;
    let l_f = l / 100.0;
    let abs = (2.0 * l_f - 1.0).abs();
    let chroma = (1.0 - abs) * s_f;
    let h_prime = h / 60.0;
    let h_abs = (h_prime % 2.0 - 1.0).abs();
    let x = chroma * (1.0 - h_abs);
    let (r, g, b) = if h_prime < 1.0 {
        (chroma, x, 0.0)
    } else if h_prime < 2.0 {
        (x, chroma, 0.0)
    } else if h_prime < 3.0 {
        (0.0, chroma, x)
    } else if h_prime < 4.0 {
        (0.0, x, chroma)
    } else if h_prime < 5.0 {
        (x, 0.0, chroma)
    } else {
        (chroma, 0.0, x)
    };
let m = l_f - chroma / 2.0;
    let r = ((r + m) * 255.0).round() as u8;
    let g = ((g + m) * 255.0).round() as u8;
    let b = ((b + m) * 255.0).round() as u8;
    Ok(rgb(r, g, b))
}

pub fn fg(fg: Colors) {
    let r = fg.r;
    let g = fg.g;
    let b = fg.b;
    print!("\x1b[38;2;{r};{g};{b}m");
}

pub fn bg(fg: Colors) {
    let r = fg.r;
    let g = fg.g;
    let b = fg.b;
    print!("\x1b[48;2;{r};{g};{b}m");
}

pub fn fg_reset() {
    print!("\x1b[39m");
}

pub fn bg_reset() {
    print!("\x1b[49m");
}   