use std::io;
use std::io::Write;

pub fn term_clear() {
    print!("\x1b[2J");
}

pub fn term_flush() {
    io::stdout().flush().unwrap();
}

/// starting index is 0 not 1
///
/// y = 1 |
/// x = 1H
pub fn term_mv(x: usize, y: usize) {
    let x = x + 1;
    let y = y + 1;
    print!("\x1b[{y};{x}H");
}

pub fn term_mv_home() {
    print!("\x1b[H");
}

pub fn term_alt_in() {
    print!("\x1b[?1049h");
}

pub fn term_alt_out() {
    print!("\x1b[?1049l");
}

pub fn term_curs_hide() {
    print!("\x1b[?25l");
}

pub fn term_curs_show() {
    print!("\x1b[?25h")
}

pub fn term_reset() {
    print!("\x1b[0m");
}