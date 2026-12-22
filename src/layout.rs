use std::fmt::Debug;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    x: usize,
    y: usize,
    width: usize,
    height: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Horizontal,
    Vertical,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Constraint {
    Fixed(usize),
    Percentage(usize),
    Fill(usize),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Layout {
    direction: Direction,
    constraints: Vec<Ranges>,
    padding: Padding,
    spacing: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Padding {
    top: usize,
    bottom: usize,
    left: usize,
    right: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ranges {
    constraint: Constraint,
    min: Option<usize>,
    max: Option<usize>,
}

impl Rect {
    pub fn new(x: usize, y: usize, width: usize, height: usize) -> Self {
        Self { x, y, width: width.min(usize::MAX - x), height: height.min(usize::MAX - y) }
    }
    pub fn right(&self) -> usize {
        self.x.saturating_add(self.width)
    }
    pub fn bottom(&self) -> usize {
        self.y.saturating_add(self.height)
    }
    pub fn is_empty(&self) -> bool {
        self.width == 0 || self.height == 0
    }
    pub fn contains(&self, x: usize, y: usize) -> bool {
        x >= self.x && x < self.right() && y >= self.y && y < self.bottom()
    }
    pub fn intersection(&self, other: &Rect) -> Rect {
        let x = self.x.max(other.x);
        let right = self.right().min(other.right());
        let width = right.saturating_sub(x);
        let y = self.y.max(other.y);
        let bottom = self.bottom().min(other.bottom());
        let height = bottom.saturating_sub(y);
        Rect { x, y, width, height }
    }
    pub fn inset(&self, padding: Padding) -> Rect {
        let left = padding.left.min(self.width);
        let top = padding.top.min(self.height);
        let width = self.width
            .saturating_sub(left)
            .saturating_sub(padding.right);
        let height = self.height
            .saturating_sub(top)
            .saturating_sub(padding.bottom);
        Rect::new(
            self.x.saturating_add(left),
            self.y.saturating_add(top),
            width,
            height,
        )
    }
    pub fn axis_len(&self, direction: Direction) -> usize {
        match direction {
            Direction::Horizontal => self.width,
            Direction::Vertical => self.height,
        }
    }
    pub fn axis_start(&self, direction: Direction) -> usize {
        match direction {
            Direction::Horizontal => self.x,
            Direction::Vertical => self.y,

        }
    }
    pub fn axis_end(&self, direction: Direction) -> usize {
        match direction {
            Direction::Horizontal => self.right(),
            Direction::Vertical => self.bottom(),
        }
    }
}

pub fn mtui_layout() -> Layout {
    Layout::new(Direction::Horizontal)
}
impl Layout {
    pub fn new(direction: Direction) -> Self {
        Self { direction, constraints: Vec::new(), padding: Padding::default(), spacing: 0, }
    }
    pub fn direction(mut self, direction: Direction) -> Self {
        self.direction = direction;
        self
    }
    pub fn pane(mut self) -> Self {
        self.constraints.push(Ranges::new(Constraint::Fill(1)));
        self
    }
    pub fn fixed(mut self, size: usize) -> Self {
        if let Some(pane) = self.constraints.last_mut() {
            pane.constraint = Constraint::Fixed(size);
        }
        self
    }
    pub fn percentage(mut self, percentage: usize) -> Self {
        if let Some(pane) = self.constraints.last_mut() {
            pane.constraint = Constraint::Percentage(percentage);
        }
        self
    }
    pub fn fill(mut self, weight: usize) -> Self {
        if let Some(pane) = self.constraints.last_mut() {
            pane.constraint = Constraint::Fill(weight);
        }
        self
    }
    pub fn min(mut self, min: usize) -> Self {
        if let Some(pane) = self.constraints.last_mut() {
            pane.min = Some(min);
        }
        self
    }
    pub fn max(mut self, max: usize) -> Self {
        if let Some(pane) = self.constraints.last_mut() {
            pane.max = Some(max);
        }
        self
    }
    pub fn constraint(mut self, constraint: Constraint) -> Self {
        self.constraints.push(Ranges::new(constraint));
        self
    }
    pub fn range(mut self, ranges: Ranges) -> Self {
        self.constraints.push(ranges);
        self
    }
    pub fn padding(mut self, padding: Padding) -> Self {
        self.padding = padding;
        self
    }
    pub fn spacing(mut self, spacing: usize) -> Self {
        self.spacing = spacing;
        self
    }
    fn percentage_size(total: usize, percentage: usize) -> usize {
        ((total as u128 * percentage.min(100) as u128) / 100) as usize
    }
    fn reserve_space(&self, total: usize) -> usize {
        let mut reserved: usize = 0;
        for i in &self.constraints {
            match i.constraint {
                Constraint::Fixed(size) => {
                    reserved = reserved.saturating_add(i.apply(size));
                },
                Constraint::Percentage(size) => {
                    reserved = reserved.saturating_add(
                        i.apply(Self::percentage_size(total, size)),
                    );
                },
                Constraint::Fill(_) => {},
            }
        }
        reserved
    }
    fn allocate_fill(&self, fill_space: usize) -> Vec<usize> {
        let mut fill_size: Vec<usize> = vec![0; self.constraints.len()];
        let mut active: Vec<usize> = Vec::new();
        let mut remaining = fill_space;
        for (index, range) in self.constraints.iter().enumerate() {
            if let Constraint::Fill(weight) = range.constraint {
                if weight > 0 {
                    let minimum = range.apply(0).min(remaining);
                    fill_size[index] = minimum;
                    remaining -= minimum;
                    if fill_size[index] < range.max.unwrap_or(usize::MAX) {
                        active.push(index);
                    };
                }
            }
        }
        while !active.is_empty() && remaining > 0 {
            let mut total_weight: u128 = 0;

            for &index in &active {
                if let Constraint::Fill(weight) = self.constraints[index].constraint {
                    total_weight += weight as u128;
                }
            }
            let mut combined_weight: u128 = 0;
            let mut fill_alloc: usize = 0;
            let mut distributed: usize = 0;
            let mut next_active: Vec<usize> = Vec::new();
            for &index in &active {
                let range = &self.constraints[index];
                if let Constraint::Fill(weight) = range.constraint {
                    combined_weight += weight as u128;
                    let target = ((remaining as u128 * combined_weight)
                        / total_weight) as usize;
                    let size = target - fill_alloc;
                    fill_alloc = target;
                    let capacity = match range.max {
                        Some(max) => max.saturating_sub(fill_size[index]),
                        None => usize::MAX - fill_size[index],
                    };
                    let allocated = size.min(capacity);
                    fill_size[index] += allocated;
                    distributed += allocated;
                    if fill_size[index] < range.max.unwrap_or(usize::MAX) {
                        next_active.push(index);
                    }
                }
            }
            if distributed == 0 {
                break;
            }
            remaining -= distributed;
            active = next_active;
        }
        fill_size
    }
    fn allocate(&self, total: usize) -> Vec<usize> {
        let mut sizes: Vec<usize> = Vec::new();
        let mut remaining = total;
        let reserved = self.reserve_space(total);
        let fill_space = total.saturating_sub(reserved);
        let fill_sizes = self.allocate_fill(fill_space);
        for (index, range) in self.constraints.iter().enumerate() {
            let requested = match range.constraint {
                Constraint::Fixed(size) => range.apply(size),
                Constraint::Percentage(size) => {
                    range.apply(Self::percentage_size(total, size))
                },
                Constraint::Fill(_) => fill_sizes[index],
            };
            let allocated = requested.min(remaining);
            sizes.push(allocated);
            remaining -= allocated;
        }
        sizes
    }
    fn build_panes(&self, area: Rect, sizes: &[usize]) -> Vec<Rect> {
        let mut panes: Vec<Rect> = Vec::new();
        let mut cursor = area.axis_start(self.direction);
        for &size in sizes {
            let pane = match self.direction {
                Direction::Horizontal => {
                    Rect::new(cursor, area.y, size, area.height)
                },
                Direction::Vertical => {
                    Rect::new(area.x, cursor, area.width, size)
                },
            };
            panes.push(pane);
            cursor = cursor
                .saturating_add(size)
                .saturating_add(self.spacing)
                .min(area.axis_end(self.direction));
        }
        panes
    }
    fn spacing_size(&self) -> usize {
        let gaps = self.constraints.len().saturating_sub(1);
        gaps.saturating_mul(self.spacing)
    }
    pub fn split(&self, area: Rect) -> Vec<Rect> {
        let area = area.inset(self.padding);
        let total = area.axis_len(self.direction);
        let available = total.saturating_sub(self.spacing_size());
        let sizes = self.allocate(available);
        self.build_panes(area, &sizes)
    }
}

impl Ranges {
    pub fn new(constraint: Constraint) -> Self {
        Self { constraint, min: None, max: None, }
    }
    pub fn min(mut self, min: usize) -> Self {
        self.min = Some(min);
        self
    }
    pub fn max(mut self, max: usize) -> Self {
        self.max = Some(max);
        self
    }
    fn apply(&self, mut size:usize) -> usize {
        if let Some(min) = self.min {
            size = size.max(min);
        }
        if let Some(max) = self.max {
            size = size.min(max);
        }
        size
    }
}

impl Padding {
    pub fn new() -> Self { Self::default() }
    pub fn top(mut self, top: usize) -> Self {
        self.top = top;
        self
    }
    pub fn bottom(mut self, bottom: usize) -> Self {
        self.bottom = bottom;
        self
    }
    pub fn left(mut self, left: usize) -> Self {
        self.left = left;
        self
    }
    pub fn right(mut self, right: usize) -> Self {
        self.right = right;
        self
    }
}