use mephi::get_winsize;
use crate::colors::{Colors};
use crate::error::Unmask;
use crate::styles::{Styles};
use crate::term::{term_clear, term_flush};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cell {
    symbol: char,
    fg: Option<Colors>,
    bg: Option<Colors>,
    style: Styles,
}

#[derive(Clone)]
pub struct Buffer {
    cells: Vec<Cell>,
    width: usize,
    height: usize,
}

impl Cell {
    pub fn new(symbol: char, fg: Option<Colors>, bg: Option<Colors>, style: Styles) -> Self {
        Self { symbol, fg, bg, style }
    }
}

impl Default for Cell {
    fn default() -> Self {
        Self::new(' ', None, None, Styles::NONE)
    }
}

impl Buffer {
    pub fn new(width: usize, height: usize) -> Result<Self, Unmask> {
        let count  = width.checked_mul(height).ok_or(Unmask::Overflow)?;
        let cells = vec![Cell::default(); count];
        Ok(Self { cells, width, height })
    }
    fn index(&self, x: usize, y: usize) -> Option<usize> {
        if x >= self.width || y >= self.height {
            return None;
        }
        Some(x + y * self.width)
    }
    pub fn get(&self, x: usize, y: usize) -> Option<&Cell> {
        let ix = self.index(x, y)?;
        Some(&self.cells[ix])
    }
    pub fn get_mut(&mut self, x: usize, y: usize) -> Option<&mut Cell> {
        let ix = self.index(x, y)?;
        Some(&mut self.cells[ix])
    }
    pub fn set(&mut self, x: usize, y: usize, cell: Cell) -> bool {
        if let Some(ix) = self.index(x, y) {
            self.cells[ix] = cell;
            return true
        }
        false
    }
    pub fn clear(&mut self) {
        self.fill(Cell::default());
    }
    pub fn fill(&mut self, cell: Cell) {
        self.cells.fill(cell);
    }
    pub fn text(&mut self, x: usize, y: usize, text: &str, fg: Option<Colors>, bg: Option<Colors>, style: Styles) {
        if x >= self.width || y >= self.height {
            return
        };
        text.chars()
            .take(self.width - x)
            .enumerate()
            .for_each(|(i, c)| {
                self.set(x + i, y, Cell::new(c, fg, bg, style));
            });
    }
    pub fn full_render(&self) -> Result<(), Unmask> {
        let size = get_winsize()?;
        let term_width = size.ws_col as usize;
        let term_height = size.ws_row as usize;
        let mut output = String::new();
        for (i, cell) in self.cells.iter().enumerate() {
            let new_row = i % self.width == 0;
            let x = i % self.width;
            let y = i / self.width;
            if x >= term_width || y >= term_height {
                continue;
            }
            if new_row {
                let y = i / self.width;
                let pos = format!("\x1b[{};{}H", y + 1, 1);
                output.push_str(&pos);
            }
            append_cell(&mut output, cell);
        }
        output.push_str("\x1b[0m");
        print!("{}", output);
        term_flush();
        Ok(())
    }

    pub fn dif_render(&self, previous: &Buffer) -> Result<(), Unmask> {
        if self.width != previous.width || self.height != previous.height {
            term_clear();
            return self.full_render();
        }
        let size = get_winsize()?;
        let term_width = size.ws_col as usize;
        let term_height = size.ws_row as usize;
        let mut output = String::new();
        for (i, (current, old)) in self.cells.iter().zip(previous.cells.iter()).enumerate() {
            if current != old {
                let y = i / self.width;
                let x = i % self.width;
                if x >= term_width || y >= term_height {
                    continue;
                }
                let pos = format!("\x1b[{};{}H", y + 1, x + 1);
                output.push_str(&pos);
                append_cell(&mut output, current);
            }
        }
        if !output.is_empty() {
            output.push_str("\x1b[0m");
            print!("{}", output);
            term_flush();
        }
        Ok(())
    }
}

fn append_cell(output: &mut String, cell: &Cell) {
    match cell.fg {
        Some(colors) => {
            let fore = format!("\x1b[38;2;{};{};{}m", colors.r, colors.g, colors.b);
            output.push_str(&fore);
        }
        None => output.push_str("\x1b[39m"),
    }
    match cell.bg {
        Some(colors) => {
            let seq = format!("\x1b[48;2;{};{};{}m", colors.r, colors.g, colors.b);
            output.push_str(&seq);
        },
        None => output.push_str("\x1b[49m"),
    }
    output.push_str("\x1b[22;23;24;27;29m");
    if cell.style.contains(Styles::BOLD) {
        output.push_str("\x1b[1m");
    }
    if cell.style.contains(Styles::DIM) {
        output.push_str("\x1b[2m");
    }
    if cell.style.contains(Styles::ITALIC) {
        output.push_str("\x1b[3m");
    }
    if cell.style.contains(Styles::UNDERLINE) {
        output.push_str("\x1b[4m");
    }
    if cell.style.contains(Styles::REVERSE) {
        output.push_str("\x1b[7m");
    }
    if cell.style.contains(Styles::STRIKETHROUGH) {
        output.push_str("\x1b[9m");
    }
    output.push(cell.symbol);
}