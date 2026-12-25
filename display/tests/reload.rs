use odial::config::{Config, Display, Position, Size, Style};
use odial_display::reload;

#[test]
fn a_mistake_keeps_the_old_settings() {
    let old = Display {
        show: false,
        style: Style::Dusk,
        size: Size::Compact,
        position: Position::Top,
        margin: 5,
    };
    let new = Config::parse("[display]\nposition = \"bottom-right\"").unwrap();
    let expected = Display { position: Position::BottomRight, ..Default::default() };
    assert_eq!(reload::display(old, Ok(new)), expected);
    let mistake = Config::parse("[display]\nposition = \"moon\"").map_err(Into::into);
    assert_eq!(reload::display(old, mistake), old);
}
