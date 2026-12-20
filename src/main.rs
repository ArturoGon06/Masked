#![allow(unused_imports)]
#![allow(dead_code)]
#![allow(unused_variables)]
use mephi::Event;
use masked::input::{KeyMod, CTRL};
use mephi::Keys::Char;
use mephi::MouseAct::Press;
use mephi::MouseBtn::{Left, Right};
use masked::config::tui_config;
use masked::term::{term_alt_in, term_alt_out, term_clear, term_flush, term_mv_home, term_reset};
use masked::tui::BorderStyles::Round;
use masked::tui::{tui_end, tui_init, tui_rec};
use std::time::{Instant, Duration};
use masked::colors::{bg, bg_reset, fg, fg_reset, hex, hsl, rgb};
use masked::render::{Buffer, Cell};
use masked::styles::{styles, Styles, styles_reset};

fn main() {
    let mut buffer = Buffer::new(300, 100).unwrap();
    buffer.fill(Cell::new('A', None, None, Styles::NONE));
    tui_init(|tui| {
        if tui.key(CTRL, Char('q')) {
            tui.end();
            return;
        }
        if tui.key(CTRL, Char('r')) {
            buffer.fill(Cell::new('B', None, None, Styles::NONE));
        }
        tui.render(&buffer).unwrap();
    }).unwrap();
}