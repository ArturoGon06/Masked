use mephi::{Event, EventReader, MError, TerminalGuard, Keys, get_winsize, mouse_enable, MouseAct};
use crate::input::{key_matches, KeyMod, mod_convert};
use crate::term::{term_alt_in, term_clear, term_curs_hide, term_flush, term_mv, term_mv_home};
use crate::config::{TuiConfig};
use std::time::{Duration, Instant};
use std::io::{self, Write};
use crate::error::Unmask;
use crate::render::Buffer;

pub struct Terminal {
    _guard: TerminalGuard,
    reader: EventReader,
    event: Option<Event>,
    running: bool,
    config: TuiConfig,
    previous: Option<Buffer>,
    last_size: Option<(usize, usize)>,
}
pub enum BorderStyles {
    Normal,
    BNormal,
    Double,
    Round,
}

impl Terminal {
    pub fn poll(&mut self, timeout: i32) -> Result<Option<Event>, MError> {
        self.reader.poll(timeout)
    }
    pub fn key(&self, key_mod: KeyMod, key: Keys) -> bool {
        match self.event {
            Some(Event::Key(pressed)) => key_matches(pressed, key_mod, key),
            _ => false,
        }
    }
    pub fn end(&mut self) {
        self.running = false;
    }
    pub fn size(&self) -> Result<(usize, usize), MError> {
        let size = get_winsize()?;
        let width = size.ws_col as usize;
        let height = size.ws_row as usize;
        let dims = (width, height);
        Ok(dims)
    }
    pub fn mouse(&self, action: MouseAct) -> bool {
        match self.event {
            Some(Event::Mouse(mv)) => mv.action == action,
            _ => false
        }
    }
    pub fn mouse_pos(&self) -> Option<(usize, usize)> {
        match self.event {
            Some(Event::Mouse(mv)) => Some((mv.col as usize, mv.row as usize)),
            _ => None
        }
    }
    pub fn mouse_mod(&self, key_mod: KeyMod, action: MouseAct) -> bool {
        match self.event {
            Some(Event::Mouse(mv)) => {
                mod_convert(mv.modifiers) == key_mod && mv.action == action
            }
            _ => false
        }
    }
    pub fn resized(&self) -> bool {
        match self.event {
            Some(Event::Resize(_)) => true,
            _ => false
        }
    }
    pub fn event(&self) -> Option<Event> {
        self.event
    }
    pub fn render(&mut self, current: &Buffer) -> Result<(), Unmask> {
        let size = self.size()?;
        let size_change = self.last_size != Some(size);
        if self.previous.is_none() || size_change {
            term_clear();
            current.full_render()?;
        } else if let Some(previous) = self.previous.as_ref() {
            current.dif_render(previous)?;
        }
        self.previous = Some(current.clone());
        self.last_size = Some(size);
        Ok(())
    }
}

impl Drop for Terminal {
    fn drop(&mut self) {
        let mut stdout = io::stdout().lock();
        if self.config.cursor == false {
            let _ = stdout.write_all(b"\x1b[?25h");
        }
        if self.config.alt_screen == true {
            let _ = stdout.write_all(b"\x1b[?1049l");
        }
        let _ = stdout.flush();
    }
}


/// y(vertical) is rows x(horizontal) is cols
pub fn tui_rec(width: usize, height: usize, symbol: BorderStyles, x: usize, y: usize) {
    let right = x + width - 1;
    let bottom = y + height - 1;
    let style = match symbol {
        BorderStyles::BNormal => { ['━', '┃', '┏', '┓', '┗', '┛',] },
        BorderStyles::Normal => { ['─', '│', '┌', '┐', '└', '┘'] },
        BorderStyles::Double => { ['═', '║', '╔', '╗', '╚', '╝'] },
        BorderStyles::Round => { ['─', '│', '╭', '╮', '╰', '╯'] },
    };
    term_mv_home();
    for i in (x + 1)..right {
        term_mv(i, y); // top border
        print!("{}",  style[0]);
        term_mv(i, bottom); // bottom border
        print!("{}",  style[0]);
    }
    for i in (y + 1)..bottom {
        term_mv(x, i);
        print!("{}", style[1]);
        term_mv(right, i);
        print!("{}", style[1]);
    }
    term_mv(x, y);
    print!("{}", style[2]);
    term_mv(right, y);
    print!("{}", style[3]);
    term_mv(x, bottom);
    print!("{}", style[4]);
    term_mv(right, bottom);
    print!("{}", style[5]);
    term_flush();
}

pub fn tui_run<F>(config: TuiConfig, mut app: F) -> Result<(), Unmask> where F: FnMut(&mut Terminal) {
    if config.tick_rate == 0 || config.tick_rate > 1000 {
        return Err(Unmask::InvalidTickRate)
    }
    let _guard = TerminalGuard::new()?;
    let reader = EventReader::new()?;
    let tick_interval = 1.0 / config.tick_rate as f64;
    if config.alt_screen == true {
        term_alt_in();
    }
    term_clear();
    term_mv_home();
    if config.cursor == false {
        term_curs_hide();
    }
    if config.mouse == true {
        mouse_enable();
    }
    term_flush();
    let mut terminal = Terminal { _guard, reader, event: None, running: true, config, previous: None, last_size: None };
    let duration = Duration::from_secs_f64(tick_interval);
    let mut last_tick = Instant::now();
    app(&mut terminal);
    while terminal.running == true {
        let elapsed = last_tick.elapsed();
        let remaining = duration.saturating_sub(elapsed);
        let timeout = (remaining.as_secs_f64() * 1000.0).ceil() as i32;
        terminal.event = match terminal.poll(timeout) {
            Ok(event) => event,
            Err(MError::UnknownSeq) => None,
            Err(MError::IncompleteSeq) => None,
            Err(err) => return Err(err.into()),
        };
        let tick_due = last_tick.elapsed() >= duration;
        if tick_due {
            last_tick += duration;
        }
        if tick_due || terminal.event.is_some() {
            app(&mut terminal);
        }
    }
    Ok(())
}

pub fn tui_init<F>(app: F) -> Result<(), Unmask> where F: FnMut(&mut Terminal) {
    TuiConfig::default().run(app)
}

pub fn tui_end(terminal: Terminal) {
    drop(terminal);
}
