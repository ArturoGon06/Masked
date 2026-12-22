use masked::layout::{Rect, Direction, Layout, Constraint, Ranges, Padding, mtui_layout};
#[test]
fn rect_boundaries() {
    let rect = Rect::new(3, 2, 10, 5);

    assert_eq!(rect.right(), 13);
    assert_eq!(rect.bottom(), 7);
}

#[test]
fn rect_empty() {
    let rect = Rect::new(0, 0, 0, 5);
    assert!(rect.is_empty());
    let recta = Rect::new(0, 0, 5, 0);
    assert!(recta.is_empty());
    let recta2 = Rect::new(0, 0, 5, 5);
    assert!(!recta2.is_empty());
}

#[test]
fn rect_contains() {
    let rect = Rect::new(2, 3, 5, 4);
    assert!(rect.contains(2, 3));
    assert!(rect.contains(4, 5));
    assert!(rect.contains(6, 6));
    assert!(!rect.contains(7, 5));
    assert!(!rect.contains(4, 7));
    assert!(!rect.contains(1, 3));
}

#[test]
fn rect_intersects() {
    let a = Rect::new(0, 0, 6, 5);
    let b = Rect::new(3, 2, 6, 5);
    let c = Rect::intersection(&a, &b);
    assert_eq!(c, Rect::new(3, 2, 3, 3));
}

#[test]
fn rect_intersection_edges() {
    let a = Rect::new(0, 0, 6, 5);
    assert!(a.intersection(&Rect::new(10, 10, 3, 3)).is_empty());
    assert!(a.intersection(&Rect::new(6, 0, 4, 5)).is_empty());
    let b = Rect::new(1, 1, 2, 2);
    assert_eq!(a.intersection(&b), b);
    assert_eq!(a.intersection(&a), a);
}

#[test]
fn rect_axis() {
    let rect = Rect::new(3, 2, 10, 5);
    assert_eq!(rect.axis_start(Direction::Horizontal), 3);
    assert_eq!(rect.axis_start(Direction::Vertical), 2);
    assert_eq!(rect.axis_len(Direction::Horizontal),  10);
    assert_eq!(rect.axis_len(Direction::Vertical),  5);
    assert_eq!(rect.axis_end(Direction::Horizontal), 13);
    assert_eq!(rect.axis_end(Direction::Vertical), 7);
}

#[test]
fn layout_horizontal() {
    let area = Rect::new(0, 0, 100, 30);
    let layout = Layout::new(Direction::Horizontal)
        .constraint(Constraint::Fixed(20))
        .constraint(Constraint::Fixed(50))
        .constraint(Constraint::Fixed(30));
    let panes = layout.split(area);
    assert_eq!(panes.len(), 3);
    assert_eq!(panes[0], Rect::new(0, 0, 20, 30));
    assert_eq!(panes[1], Rect::new(20, 0, 50, 30));
    assert_eq!(panes[2], Rect::new(70, 0, 30, 30));
}

#[test]
fn layout_vertical() {
    let area = Rect::new(0, 0, 100, 30);
    let layout = Layout::new(Direction::Vertical)
    .constraint(Constraint::Fixed(5))
    .constraint(Constraint::Fixed(15))
    .constraint(Constraint::Fixed(10));
    let panes = layout.split(area);
    assert_eq!(panes.len(), 3);
    assert_eq!(panes[0], Rect::new(0, 0, 100, 5));
    assert_eq!(panes[1], Rect::new(0, 5, 100, 15));
    assert_eq!(panes[2], Rect::new(0, 20, 100, 10));
}

#[test]
fn layout_overflow() {
    let area = Rect::new(0, 0, 100, 30);
    let layout = Layout::new(Direction::Horizontal)
        .constraint(Constraint::Fixed(60))
        .constraint(Constraint::Fixed(70))
        .constraint(Constraint::Fixed(20));
    let panes = layout.split(area);
    assert_eq!(panes.len(), 3);
    assert_eq!(panes[0], Rect::new(0, 0, 60, 30));
    assert_eq!(panes[1], Rect::new(60, 0, 40, 30));
    assert_eq!(panes[2], Rect::new(100, 0, 0, 30));
}

#[test]
fn layout_unused_space() {
    let area = Rect::new(0, 0, 100, 30);
    let layout = Layout::new(Direction::Horizontal)
        .constraint(Constraint::Fixed(20))
        .constraint(Constraint::Fixed(30));
    let panes = layout.split(area);
    assert_eq!(panes.len(), 2);
    assert_eq!(panes[0], Rect::new(0, 0, 20, 30));
    assert_eq!(panes[1], Rect::new(20, 0, 30, 30));
}

#[test]
fn layout_percentage() {
    let area = Rect::new(0, 0, 200, 30);
    let layout = Layout::new(Direction::Horizontal)
        .constraint(Constraint::Percentage(20))
        .constraint(Constraint::Percentage(50))
        .constraint(Constraint::Percentage(30));
    let panes = layout.split(area);
    assert_eq!(panes.len(), 3);
    assert_eq!(panes[0], Rect::new(0, 0, 40, 30));
    assert_eq!(panes[1], Rect::new(40, 0, 100, 30));
    assert_eq!(panes[2], Rect::new(140, 0, 60, 30));
}
#[test]
fn layout_mixed() {
    let area = Rect::new(0, 0, 200, 30);
    let layout = Layout::new(Direction::Horizontal)
        .constraint(Constraint::Fixed(20))
        .constraint(Constraint::Percentage(50))
        .constraint(Constraint::Fixed(80));
    let panes = layout.split(area);
    assert_eq!(panes.len(), 3);
    assert_eq!(panes[0], Rect::new(0, 0, 20, 30));
    assert_eq!(panes[1], Rect::new(20, 0, 100, 30));
    assert_eq!(panes[2], Rect::new(120, 0, 80, 30));
}

#[test]
fn layout_perc_round() {
    let area = Rect::new(0, 0, 15, 10);
    let layout = Layout::new(Direction::Horizontal)
        .constraint(Constraint::Percentage(50))
        .constraint(Constraint::Percentage(50));
    let panes = layout.split(area);
    assert_eq!(panes.len(), 2);
    assert_eq!(panes[0], Rect::new(0, 0, 7, 10));
    assert_eq!(panes[1], Rect::new(7, 0, 7, 10));
}

#[test]
fn layout_resize() {
    let layout = Layout::new(Direction::Horizontal)
        .constraint(Constraint::Percentage(25))
        .constraint(Constraint::Percentage(75));
    let large = layout.split(Rect::new(0, 0, 200, 40));
    let small = layout.split(Rect::new(0, 0, 80, 20));
    assert_eq!(large.len(), 2);
    assert_eq!(large[0], Rect::new(0, 0, 50, 40));
    assert_eq!(large[1], Rect::new(50, 0, 150, 40));
    assert_eq!(small.len(), 2);
    assert_eq!(small[0], Rect::new(0, 0, 20, 20));
    assert_eq!(small[1], Rect::new(20, 0, 60, 20));
}

#[test]
fn layout_perc_bounds() {
    let area = Rect::new(0, 0, 80, 20);
    let layout = Layout::new(Direction::Horizontal)
        .constraint(Constraint::Percentage(0))
        .constraint(Constraint::Percentage(150))
        .constraint(Constraint::Percentage(25));
    let panes = layout.split(area);
    let panes = layout.split(area);
    assert_eq!(panes.len(), 3);
    assert_eq!(panes[0], Rect::new(0, 0, 0, 20));
    assert_eq!(panes[1], Rect::new(0, 0, 80, 20));
    assert_eq!(panes[2], Rect::new(80, 0, 0, 20));
}

#[test]
fn layout_fill() {
    let area = Rect::new(0, 0, 100, 30);
    let layout = Layout::new(Direction::Horizontal)
        .constraint(Constraint::Fixed(20))
        .constraint(Constraint::Fill(1))
        .constraint(Constraint::Fill(3));
    let panes = layout.split(area);
    assert_eq!(panes.len(), 3);
    assert_eq!(panes[0], Rect::new(0, 0, 20, 30));
    assert_eq!(panes[1], Rect::new(20, 0, 20, 30));
    assert_eq!(panes[2], Rect::new(40, 0, 60, 30));
}

#[test]
fn layout_fill_remainder() {
    let area = Rect::new(0, 0, 10, 5);

    let layout = Layout::new(Direction::Horizontal)
        .constraint(Constraint::Fill(1))
        .constraint(Constraint::Fill(1))
        .constraint(Constraint::Fill(1));
    let panes = layout.split(area);
    assert_eq!(panes.len(), 3);
    assert_eq!(panes[0], Rect::new(0, 0, 3, 5));
    assert_eq!(panes[1], Rect::new(3, 0, 3, 5));
    assert_eq!(panes[2], Rect::new(6, 0, 4, 5));
}

#[test]
fn layout_fill_mixed() {
    let area = Rect::new(0, 0, 100, 30);

    let layout = Layout::new(Direction::Horizontal)
        .constraint(Constraint::Fill(1))
        .constraint(Constraint::Fixed(20))
        .constraint(Constraint::Percentage(40))
        .constraint(Constraint::Fill(3));
    let panes = layout.split(area);
    assert_eq!(panes.len(), 4);
    assert_eq!(panes[0], Rect::new(0, 0, 10, 30));
    assert_eq!(panes[1], Rect::new(10, 0, 20, 30));
    assert_eq!(panes[2], Rect::new(30, 0, 40, 30));
    assert_eq!(panes[3], Rect::new(70, 0, 30, 30));
}

#[test]
fn layout_fill_zero() {
    let area = Rect::new(0, 0, 100, 30);

    let layout = Layout::new(Direction::Horizontal)
        .constraint(Constraint::Fill(0))
        .constraint(Constraint::Fill(1))
        .constraint(Constraint::Fill(0));
    let panes = layout.split(area);
    assert_eq!(panes.len(), 3);
    assert_eq!(panes[0], Rect::new(0, 0, 0, 30));
    assert_eq!(panes[1], Rect::new(0, 0, 100, 30));
    assert_eq!(panes[2], Rect::new(100, 0, 0, 30));
}

#[test]
fn layout_fill_all_zero() {
    let area = Rect::new(0, 0, 100, 30);
    let layout = Layout::new(Direction::Horizontal)
        .constraint(Constraint::Fill(0))
        .constraint(Constraint::Fill(0));
    let panes = layout.split(area);
    assert_eq!(panes.len(), 2);
    assert_eq!(panes[0], Rect::new(0, 0, 0, 30));
    assert_eq!(panes[1], Rect::new(0, 0, 0, 30));
}

#[test]
fn layout_fill_vertical() {
    let area = Rect::new(5, 3, 100, 40);
    let layout = Layout::new(Direction::Vertical)
        .constraint(Constraint::Fixed(10))
        .constraint(Constraint::Fill(1))
        .constraint(Constraint::Fill(2));
    let panes = layout.split(area);
    assert_eq!(panes.len(), 3);
    assert_eq!(panes[0], Rect::new(5, 3, 100, 10));
    assert_eq!(panes[1], Rect::new(5, 13, 100, 10));
    assert_eq!(panes[2], Rect::new(5, 23, 100, 20));
}

#[test]
fn layout_fill_exhausted() {
    let area = Rect::new(0, 0, 100, 30);
    let layout = Layout::new(Direction::Horizontal)
        .constraint(Constraint::Fill(1))
        .constraint(Constraint::Fixed(70))
        .constraint(Constraint::Fixed(50))
        .constraint(Constraint::Fill(2));
    let panes = layout.split(area);
    assert_eq!(panes.len(), 4);
    assert_eq!(panes[0], Rect::new(0, 0, 0, 30));
    assert_eq!(panes[1], Rect::new(0, 0, 70, 30));
    assert_eq!(panes[2], Rect::new(70, 0, 30, 30));
    assert_eq!(panes[3], Rect::new(100, 0, 0, 30));
}

#[test]
fn layout_fixed_min() {
    let area = Rect::new(0, 0, 100, 30);
    let panes = Layout::new(Direction::Horizontal)
        .range(Ranges::new(Constraint::Fixed(5)).min(10))
        .constraint(Constraint::Fill(1))
        .split(area);
    assert_eq!(panes.len(), 2);
    assert_eq!(panes[0], Rect::new(0, 0, 10, 30));
    assert_eq!(panes[1], Rect::new(10, 0, 90, 30));
}

#[test]
fn layout_fixed_max() {
    let area = Rect::new(0, 0, 100, 30);
    let panes = Layout::new(Direction::Horizontal)
        .range(Ranges::new(Constraint::Fixed(20)).max(10))
        .constraint(Constraint::Fill(1))
        .split(area);
    assert_eq!(panes.len(), 2);
    assert_eq!(panes[0], Rect::new(0, 0, 10, 30));
    assert_eq!(panes[1], Rect::new(10, 0, 90, 30));
}

#[test]
fn layout_percentage_range() {
    let area = Rect::new(0, 0, 200, 30);
    let panes = Layout::new(Direction::Horizontal)
        .range(
            Ranges::new(Constraint::Percentage(20))
                .min(7)
                .max(10)
        )
        .constraint(Constraint::Fill(1))
        .split(area);
    assert_eq!(panes.len(), 2);
    assert_eq!(panes[0], Rect::new(0, 0, 10, 30));
    assert_eq!(panes[1], Rect::new(10, 0, 190, 30));
}

#[test]
fn layout_fill_max() {
    let area = Rect::new(0, 0, 100, 30);
    let panes = Layout::new(Direction::Horizontal)
        .range(Ranges::new(Constraint::Fill(1)).max(30))
        .constraint(Constraint::Fill(1))
        .split(area);
    assert_eq!(panes.len(), 2);
    assert_eq!(panes[0], Rect::new(0, 0, 30, 30));
    assert_eq!(panes[1], Rect::new(30, 0, 70, 30));
}

#[test]
fn layout_fill_min() {
    let area = Rect::new(0, 0, 100, 30);
    let panes = Layout::new(Direction::Horizontal)
        .range(Ranges::new(Constraint::Fill(1)).min(40))
        .constraint(Constraint::Fill(1))
        .split(area);
    assert_eq!(panes.len(), 2);
    assert_eq!(panes[0], Rect::new(0, 0, 70, 30));
    assert_eq!(panes[1], Rect::new(70, 0, 30, 30));
}

#[test]
fn layout_fill_all_capped() {
    let area = Rect::new(0, 0, 100, 30);
    let panes = Layout::new(Direction::Horizontal)
        .range(Ranges::new(Constraint::Fill(1)).max(20))
        .range(Ranges::new(Constraint::Fill(1)).max(30))
        .split(area);
    assert_eq!(panes.len(), 2);
    assert_eq!(panes[0], Rect::new(0, 0, 20, 30));
    assert_eq!(panes[1], Rect::new(20, 0, 30, 30));
}

#[test]
fn layout_fill_min_overflow() {
    let area = Rect::new(0, 0, 100, 30);
    let panes = Layout::new(Direction::Horizontal)
        .range(Ranges::new(Constraint::Fill(1)).min(70))
        .range(Ranges::new(Constraint::Fill(1)).min(50))
        .split(area);
    assert_eq!(panes.len(), 2);
    assert_eq!(panes[0], Rect::new(0, 0, 70, 30));
    assert_eq!(panes[1], Rect::new(70, 0, 30, 30));
}

#[test]
fn layout_fill_redistribution() {
    let area = Rect::new(0, 0, 100, 30);
    let panes = Layout::new(Direction::Horizontal)
        .range(Ranges::new(Constraint::Fill(1)).max(10))
        .range(Ranges::new(Constraint::Fill(1)).max(40))
        .constraint(Constraint::Fill(1))
        .split(area);
    assert_eq!(panes.len(), 3);
    assert_eq!(panes[0], Rect::new(0, 0, 10, 30));
    assert_eq!(panes[1], Rect::new(10, 0, 40, 30));
    assert_eq!(panes[2], Rect::new(50, 0, 50, 30));
}

#[test]
fn rect_padding() {
    let area = Rect::new(0, 0, 20, 10);

    let padding = Padding::new()
        .top(2)
        .bottom(1)
        .left(3)
        .right(2);

    assert_eq!(
        area.inset(padding),
        Rect::new(3, 2, 15, 7)
    );
}

#[test]
fn rect_padding_default() {
    let area = Rect::new(5, 3, 20, 10);
    assert_eq!(area.inset(Padding::new()), area);
}

#[test]
fn rect_padding_overflow() {
    let area = Rect::new(0, 0, 10, 5);
    let padding = Padding::new()
        .left(20)
        .top(10);
    assert_eq!(
        area.inset(padding),
        Rect::new(10, 5, 0, 0)
    );
}

#[test]
fn layout_padding() {
    let area = Rect::new(0, 0, 100, 30);
    let layout = Layout::new(Direction::Horizontal)
        .padding(
            Padding::new()
                .top(2)
                .bottom(2)
                .left(10)
                .right(10)
        )
        .constraint(Constraint::Fill(1))
        .constraint(Constraint::Fill(1));
    let panes = layout.split(area);
    assert_eq!(panes.len(), 2);
    assert_eq!(panes[0], Rect::new(10, 2, 40, 26));
    assert_eq!(panes[1], Rect::new(50, 2, 40, 26));
}

#[test]
fn layout_spacing_horizontal() {
    let area = Rect::new(0, 0, 100, 30);
    let panes = Layout::new(Direction::Horizontal)
        .spacing(4)
        .constraint(Constraint::Fill(1))
        .constraint(Constraint::Fill(1))
        .split(area);
    assert_eq!(panes.len(), 2);
    assert_eq!(panes[0], Rect::new(0, 0, 48, 30));
    assert_eq!(panes[1], Rect::new(52, 0, 48, 30));
}

#[test]
fn layout_spacing_vertical() {
    let area = Rect::new(0, 0, 100, 30);
    let panes = Layout::new(Direction::Vertical)
        .spacing(2)
        .constraint(Constraint::Fill(1))
        .constraint(Constraint::Fill(1))
        .split(area);
    assert_eq!(panes.len(), 2);
    assert_eq!(panes[0], Rect::new(0, 0, 100, 14));
    assert_eq!(panes[1], Rect::new(0, 16, 100, 14));
}

#[test]
fn layout_spacing_single_pane() {
    let area = Rect::new(0, 0, 100, 30);
    let panes = Layout::new(Direction::Horizontal)
        .spacing(10)
        .constraint(Constraint::Fill(1))
        .split(area);
    assert_eq!(panes.len(), 1);
    assert_eq!(panes[0], area);
}

#[test]
fn layout_spacing_overflow() {
    let area = Rect::new(0, 0, 10, 5);
    let panes = Layout::new(Direction::Horizontal)
        .spacing(20)
        .constraint(Constraint::Fill(1))
        .constraint(Constraint::Fill(1))
        .split(area);
    assert_eq!(panes.len(), 2);
    assert_eq!(panes[0], Rect::new(0, 0, 0, 5));
    assert_eq!(panes[1], Rect::new(10, 0, 0, 5));
}

#[test]
fn layout_padding_and_spacing() {
    let area = Rect::new(0, 0, 100, 30);
    let panes = Layout::new(Direction::Horizontal)
        .padding(
            Padding::new()
                .top(2)
                .bottom(2)
                .left(10)
                .right(10)
        )
        .spacing(4)
        .constraint(Constraint::Percentage(50))
        .constraint(Constraint::Fill(1))
        .split(area);
    assert_eq!(panes.len(), 2);
    assert_eq!(panes[0], Rect::new(10, 2, 38, 26));
    assert_eq!(panes[1], Rect::new(52, 2, 38, 26));
}

#[test]
fn layout_nested() {
    let area = Rect::new(0, 0, 100, 30);
    let parent = Layout::new(Direction::Horizontal)
        .constraint(Constraint::Percentage(35))
        .constraint(Constraint::Fill(1))
        .split(area);
    let child = Layout::new(Direction::Vertical)
        .constraint(Constraint::Fill(1))
        .constraint(Constraint::Fill(1))
        .constraint(Constraint::Fill(1))
        .split(parent[0]);
    assert_eq!(child.len(), 3);
    assert_eq!(child[0], Rect::new(0, 0, 35, 10));
    assert_eq!(child[1], Rect::new(0, 10, 35, 10));
    assert_eq!(child[2], Rect::new(0, 20, 35, 10));
    assert_eq!(parent[1], Rect::new(35, 0, 65, 30));
}

#[test]
fn layout_nested_padding_spacing() {
    let area = Rect::new(0, 0, 100, 30);
    let parent = Layout::new(Direction::Horizontal)
        .constraint(Constraint::Fixed(40))
        .constraint(Constraint::Fill(1))
        .split(area);
    let child = Layout::new(Direction::Vertical)
        .padding(Padding::new().top(2).left(2).right(2))
        .spacing(2)
        .constraint(Constraint::Fill(1))
        .constraint(Constraint::Fill(1))
        .split(parent[1]);
    assert_eq!(child.len(), 2);
    assert_eq!(child[0], Rect::new(42, 2, 56, 13));
    assert_eq!(child[1], Rect::new(42, 17, 56, 13));
}

#[test]
fn layout_empty() {
    let area = Rect::new(0, 0, 100, 30);
    let panes = Layout::new(Direction::Horizontal)
        .spacing(5)
        .split(area);
    assert!(panes.is_empty());
}

#[test]
fn layout_zero_area() {
    let area = Rect::new(0, 0, 0, 0);
    let panes = Layout::new(Direction::Horizontal)
        .constraint(Constraint::Fixed(10))
        .constraint(Constraint::Percentage(50))
        .constraint(Constraint::Fill(1))
        .split(area);
    assert_eq!(panes.len(), 3);
    for pane in panes {
        assert_eq!(pane, area);
    }
}

#[test]
fn layout_fill_capped_rounding() {
    let area = Rect::new(0, 0, 1, 5);
    let panes = Layout::new(Direction::Horizontal)
        .constraint(Constraint::Fill(1))
        .range(Ranges::new(Constraint::Fill(1)).max(0))
        .split(area);
    assert_eq!(panes[0], Rect::new(0, 0, 1, 5));
    assert_eq!(panes[1], Rect::new(1, 0, 0, 5));
}

#[test]
fn layout_resize_with_spacing() {
    let layout = Layout::new(Direction::Horizontal)
        .spacing(2)
        .constraint(Constraint::Fill(1))
        .constraint(Constraint::Fill(1));
    let large = layout.split(Rect::new(0, 0, 100, 30));
    let small = layout.split(Rect::new(0, 0, 20, 10));
    assert_eq!(large[0], Rect::new(0, 0, 49, 30));
    assert_eq!(large[1], Rect::new(51, 0, 49, 30));
    assert_eq!(small[0], Rect::new(0, 0, 9, 10));
    assert_eq!(small[1], Rect::new(11, 0, 9, 10));
}

#[test]
fn layout_nonzero_origin() {
    let area = Rect::new(10, 5, 40, 20);
    let panes = Layout::new(Direction::Horizontal)
        .spacing(2)
        .constraint(Constraint::Fill(1))
        .constraint(Constraint::Fill(1))
        .split(area);
    assert_eq!(panes[0], Rect::new(10, 5, 19, 20));
    assert_eq!(panes[1], Rect::new(31, 5, 19, 20));
}

#[test]
fn rect_coordinate_overflow() {
    let area = Rect::new(
        usize::MAX - 10,
        usize::MAX - 5,
        100,
        100,
    );
    assert_eq!(
        area,
        Rect::new(usize::MAX - 10, usize::MAX - 5, 10, 5)
    );
    assert_eq!(area.right(), usize::MAX);
    assert_eq!(area.bottom(), usize::MAX);
}

#[test]
fn layout_spacing_maximum() {
    let area = Rect::new(0, 0, 100, 30);
    let panes = Layout::new(Direction::Horizontal)
        .spacing(usize::MAX)
        .constraint(Constraint::Fill(1))
        .constraint(Constraint::Fill(1))
        .constraint(Constraint::Fill(1))
        .split(area);
    assert_eq!(panes[0], Rect::new(0, 0, 0, 30));
    assert_eq!(panes[1], Rect::new(100, 0, 0, 30));
    assert_eq!(panes[2], Rect::new(100, 0, 0, 30));
}

#[test]
fn layout_builder() {
    let area = Rect::new(0, 0, 100, 30);
    let panes = mtui_layout()
        .direction(Direction::Horizontal)
        .pane().percentage(20).min(7).max(10)
        .pane().percentage(70)
        .pane().fill(1)
        .split(area);
    assert_eq!(panes.len(), 3);
    assert_eq!(panes[0], Rect::new(0, 0, 10, 30));
    assert_eq!(panes[1], Rect::new(10, 0, 70, 30));
    assert_eq!(panes[2], Rect::new(80, 0, 20, 30));
}

#[test]
fn layout_builder_default() {
    let panes = mtui_layout()
        .pane()
        .pane()
        .split(Rect::new(0, 0, 100, 30));
    assert_eq!(panes.len(), 2);
    assert_eq!(panes[0], Rect::new(0, 0, 50, 30));
    assert_eq!(panes[1], Rect::new(50, 0, 50, 30));
}

#[test]
fn layout_builder_vertical() {
    let panes = mtui_layout()
        .direction(Direction::Vertical)
        .spacing(2)
        .pane().fixed(10)
        .pane().fill(1)
        .split(Rect::new(0, 0, 100, 30));
    assert_eq!(panes.len(), 2);
    assert_eq!(panes[0], Rect::new(0, 0, 100, 10));
    assert_eq!(panes[1], Rect::new(0, 12, 100, 18));
}

#[test]
fn layout_builder_without_pane() {
    let panes = mtui_layout()
        .fixed(10)
        .percentage(50)
        .fill(1)
        .min(5)
        .max(20)
        .split(Rect::new(0, 0, 100, 30));
    assert!(panes.is_empty());
}