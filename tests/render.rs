use std::os::raw::c_char;
use masked::render::{Buffer, Cell};
use masked::styles::Styles;

#[test]
fn buffer_init() {
    let buffer = Buffer::new(10, 5).unwrap();
    let cell = buffer.get(0,0).unwrap();
    assert_eq!(*cell, Cell::default())
}

#[test]
fn buffer_set() {
    let mut buffer = Buffer::new(10, 5).unwrap();
    let cell = Cell::new('A', None, None, Styles::NONE);
    buffer.set(3, 2, cell);
    let var = buffer.get(3, 2).unwrap();
    assert_eq!(*var, cell);
}

#[test]
fn buffer_bounds() {
    let mut buffer = Buffer::new(10, 5).unwrap();
    let cell = Cell::new('A', None, None, Styles::NONE);
    let other = buffer.set(10, 5, cell);
    assert_eq!(other, false);
    let var = buffer.get(10, 5);
    assert_eq!(None, var);
}

#[test]
fn buffer_fill() {
    let mut buffer = Buffer::new(10, 5).unwrap();
    let cell = Cell::new('X', None, None, Styles::NONE);
    buffer.fill(cell);
    let var = buffer.get(0, 0).unwrap();
    assert_eq!(*var, cell);
    let other = buffer.get(9, 4).unwrap();
    assert_eq!(*other, cell);
}

#[test]
fn buffer_clear() {
    let mut buffer = Buffer::new(10, 5).unwrap();
    let cell = Cell::new('X', None, None, Styles::NONE);
    buffer.fill(cell);
    buffer.clear();
    let var = buffer.get(0, 0).unwrap();
    assert_eq!(*var, Cell::default());
    let other = buffer.get(9, 4).unwrap();
    assert_eq!(*other, Cell::default());
}

#[test]
fn buffer_text() {
    let mut buffer = Buffer::new(10, 5).unwrap();
    buffer.text(2, 1, "ABC", None, None, Styles::NONE);
    let var = buffer.get(2, 1).unwrap();
    assert_eq!(*var, Cell::new('A', None, None, Styles::NONE));
    let other = buffer.get(3, 1).unwrap();
    assert_eq!(*other, Cell::new('B', None, None, Styles::NONE));
    let last = buffer.get(4, 1).unwrap();
    assert_eq!(*last, Cell::new('C', None, None, Styles::NONE));
    let empty = buffer.get(5, 1).unwrap();
    assert_eq!(*empty, Cell::default());
}

#[test]
fn buffer_text_clip() {
    let mut buffer = Buffer::new(10, 5).unwrap();
    buffer.text(8, 2, "ABCDE", None, None, Styles::NONE);
    let var = buffer.get(8, 2).unwrap();
    assert_eq!(*var, Cell::new('A', None, None, Styles::NONE));
    let other = buffer.get(9, 2).unwrap();
    assert_eq!(*other, Cell::new('B', None, None, Styles::NONE));
    let last = buffer.get(0, 3).unwrap();
    assert_eq!(*last, Cell::default());
}