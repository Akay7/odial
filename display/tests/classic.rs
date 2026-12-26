//! The style `classic` is the picture that odial had before there were styles. The files in
//! `classic/` are what version 0.3.0 made of these views, only that a value is in the middle now.

use std::fs;
use std::path::Path;

use odial::config::{Size, Style};
use odial_display::fonts;
use odial_display::look::Look;
use odial_display::message::{Slice, View};
use odial_display::picture::Painter;
use resvg::tiny_skia::{Pixmap, Transform};
use resvg::usvg::{ImageHrefResolver, Options, Resolvers, Tree};

fn before(name: &str) -> Pixmap {
    let file = Path::new("tests/classic").join(name).with_extension("svg");
    let fonts = fonts::system();
    let resolvers = Resolvers { font: &*fonts, image_href: ImageHrefResolver::default() };
    let tree = Tree::from_data(&fs::read(file).unwrap(), &Options::default(), &resolvers).unwrap();
    let mut picture = Pixmap::new(472, 472).unwrap();
    resvg::render(&tree, Transform::from_scale(2.0, 2.0), &mut picture.as_mut());
    picture
}

#[test]
fn classic_is_exactly_the_picture_of_before() {
    let dir = tempfile::tempdir().unwrap();
    let square = dir.path().join("square.svg");
    let text = r#"<svg xmlns="http://www.w3.org/2000/svg" width="8" height="8"><rect width="8" height="8"/></svg>"#;
    fs::write(&square, text).unwrap();
    let slices = |icons: [bool; 4]| {
        let titles = [Some("Scroll"), Some("Volume"), Some("Zoom"), None];
        let slices = titles.into_iter().zip(icons).map(|(title, has_icon)| Slice {
            title: title.map(Into::into),
            icon: has_icon.then(|| square.to_str().unwrap().into()),
        });
        slices.collect()
    };
    let function = |value: Option<&str>| View::Function {
        title: "Volume".into(),
        value: value.map(Into::into),
        unit: Some("%".into()),
        key: None,
    };
    let painter = Painter::new();
    let look = Look::of(Style::Classic, Size::Normal, || None);
    for (name, view) in [
        (
            "menu",
            View::Menu { slices: slices([false; 4]), selected: None, keys: Vec::new(), key: None },
        ),
        (
            "selected",
            View::Menu {
                slices: slices([false; 4]),
                selected: Some(1),
                keys: Vec::new(),
                key: None,
            },
        ),
        (
            "icons",
            View::Menu {
                slices: slices([true, false, true, false]),
                selected: Some(2),
                keys: Vec::new(),
                key: None,
            },
        ),
        ("pressed", View::Pressed { title: Some("Volume".into()) }),
        ("function", function(None)),
        ("value", function(Some("40"))),
        ("full", function(Some("100"))),
    ] {
        let same = painter.paint(&view, &look, 2.0).data() == before(name).data();
        assert!(same, "{name}");
    }
}
