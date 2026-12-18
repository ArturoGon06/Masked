use mephi::Event;
use masked::input::CTRL;
use mephi::Keys::Char;
use mephi::MouseAct::Press;
use mephi::MouseBtn::{Left, Right};
use masked::config::tui_config;
use masked::term::{term_clear, term_flush, term_mv_home};
use masked::tui::Styles::Round;
use masked::tui::tui_rec;
use std::time::{Instant, Duration};

fn main() {
    tui_config()
        .alt_screen(true)
        .cursor(false)
        .mouse(true)
        .tick_rate(60)
        .run(|tui| {
            tui_rec(30, 15, Round, 0, 0);
            term_flush();

            if tui.key(CTRL, Char('q')) {
                panic!("Masked panic recovery test");
            }
        })
        .unwrap();
}