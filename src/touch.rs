//! Single-finger touches, as every platform reports them.

/// A position in touchpad units.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Touch {
    Down(Point),
    Move(Point),
    /// The finger lifted.
    Up,
    /// This was not a dial touch after all, or it can no longer be followed.
    Cancel,
}
