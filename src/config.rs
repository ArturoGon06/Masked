use crate::error::Unmask;
use crate::tui::{Terminal, tui_run};

pub struct TuiConfig {
    pub(crate) tick_rate: u32,
    pub(crate) mouse: bool,
    pub(crate) alt_screen: bool,
    pub(crate) cursor: bool,
}

impl Default for TuiConfig {
    fn default() -> Self {
        Self {tick_rate: 10, mouse: false, alt_screen: true, cursor: false}
    }
}

    impl TuiConfig {
        pub fn tick_rate(mut self, rate: u32) -> Self {
            self.tick_rate = rate;
            self
        }
        pub fn mouse(mut self, cond: bool) -> Self {
            self.mouse = cond;
            self
        }
        pub fn alt_screen(mut self, cond: bool) -> Self {
            self.alt_screen = cond;
            self
        }
        pub fn cursor(mut self, cond: bool) -> Self {
            self.cursor = cond;
            self
        }
        pub fn run<F>(self, app: F) -> Result<(), Unmask> where F: FnMut(&mut Terminal), {
            tui_run(self, app)
        }
    }

pub fn tui_config() -> TuiConfig {
    TuiConfig::default()
}