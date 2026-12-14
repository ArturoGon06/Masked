use masked::tui::{tui_end, tui_init, tui_rec};
use masked::tui::Styles::{BNormal, Double, Normal, Round};

fn main() {
    tui_init();
    tui_rec(21, 15, Normal);
    tui_end()
}