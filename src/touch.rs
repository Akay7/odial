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

/// How the ids of the touchpads in ASUS laptops begin, by maker.
const MAKERS: [&str; 7] = ["ASUE", "ELAN", "ASUP", "ASUF", "ASCE", "ASCF", "ASCP"];
/// ELAN touchscreens, which also register a touchpad.
const TOUCHSCREENS: [&str; 2] = ["ELAN9008", "ELAN9009"];

/// Whether the touchpad with this id can be the one of an ASUS laptop. The id is in capital
/// letters, such as `ASCF1A03`, and more may follow.
pub fn is_from_asus(id: &str) -> bool {
    let is_one_of = |starts: &[&str]| starts.iter().any(|start| id.starts_with(start));
    is_one_of(&MAKERS) && !is_one_of(&TOUCHSCREENS)
}
