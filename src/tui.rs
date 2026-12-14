use std::io;
use crate::term::{term_alt_in, term_alt_out, term_clear, term_curs_hide, term_curs_show, term_flush, term_mv, term_mv_home};


pub enum Styles {
    Normal,
    BNormal,
    Double,
    Round,
}


/// y(vertical) is rows x(horizontal) is cols
pub fn tui_rec(width: usize, height: usize, symbol: Styles) {
    let style = match symbol {
        Styles::BNormal => { ['━', '┃', '┏', '┓', '┗', '┛',] },
        Styles::Normal => { ['─', '│', '┌', '┐', '└', '┘'] },
        Styles::Double => { ['═', '║', '╔', '╗', '╚', '╝'] },
        Styles::Round => { ['─', '│', '╭', '╮', '╰', '╯'] },
    };
    term_clear();
    term_mv_home();
    for i in 1..width {
        term_mv(i, 1);
        print!("{}", style[0]);
    }
    term_mv_home();
    for j in 1..height {
        term_mv(1, j);
        print!("{}", style[1]);
    }
    term_mv(1, height);
    for k in 1..width {
        term_mv(k, height);
        print!("{}", style[0]);
    }
    term_mv(1, width);
    for l in 1..=height {
        term_mv(width, l);
        print!("{}", style[1]);
    }
    term_mv_home();
    print!("{}", style[2]);
    term_mv(width, 1);
    print!("{}", style[3]);
    term_mv(1, height);
    print!("{}", style[4]);
    term_mv(width, height);
    print!("{}", style[5]);
    term_flush();
}

pub fn tui_init() {
    term_curs_hide();
    term_alt_in();
}

pub fn tui_end() {
    let mut data = String::new();
    io::stdin().read_line(&mut data).unwrap();
    term_curs_show();
    term_alt_out();
}