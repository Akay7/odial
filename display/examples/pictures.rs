//! Draws the dial in the colours of Windows into files, to look at them without a touchpad and
//! without changing the settings of Windows.
//!
//! `cargo run --release -p odial-display --example pictures -- FOLDER`. It also says how long a
//! picture takes.

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::Instant;

use anyhow::Context;
use odial::config::{Size, Style};
use odial::platform::scheme;
use odial::scheme::{Contrast, Rgb, Scheme, Windows};
use odial_display::look::Look;
use odial_display::message::{Slice, View};
use odial_display::picture::Painter;
use resvg::tiny_skia::{Color, Pixmap, PixmapPaint, Transform};

/// What a new Windows has, and a colour that is hard to write on.
const BLUE: Windows = mode([0x4c, 0xc2, 0xff], [0x00, 0x67, 0xc0]);
const YELLOW: Windows = mode([0xff, 0xf9, 0xb0], [0xf0, 0xe0, 0x4a]);

/// As the contrast theme "Night sky" of Windows.
const CONTRAST: Windows = Windows::Contrast(Contrast {
    window: [0x00, 0x00, 0x00],
    window_text: [0xff, 0xff, 0xff],
    button: [0x00, 0x00, 0x00],
    button_text: [0xff, 0xee, 0x32],
    grey_text: [0xa6, 0xa6, 0xa6],
    highlight: [0xd6, 0xb4, 0xfd],
    highlight_text: [0x2b, 0x2b, 0x2b],
});

/// Where each icon is used first, and its name.
const ICONS: [(&str, &str); 25] = [
    ("Scroll", "rotation-allowed-symbolic"),
    ("Volume", "audio-volume-medium-symbolic"),
    ("Brightness", "brightness-high"),
    ("A new group", "view-list-icons"),
    ("Zoom", "zoom-in"),
    ("Undo and redo", "edit-undo"),
    ("Switch tab", "tab-duplicate"),
    ("Brush size", "draw-brush"),
    ("Font size", "format-font-size-more"),
    ("Measures", "go-next"),
    ("Page up and down", "go-next-view-page"),
    ("Pitch", "go-up"),
    ("Keyframes", "keyframe-next"),
    ("Messages", "mail-read"),
    ("Seek", "media-seek-forward"),
    ("Cuts", "media-skip-forward"),
    ("Notes", "music-note-16th"),
    ("Layers", "object-order-raise"),
    ("Player volume", "player-volume"),
    ("Speed", "speedometer"),
    ("Problems", "tools-report-bug"),
    ("Rotate", "transform-rotate"),
    ("Scale", "transform-scale"),
    ("Tracks", "view-media-track"),
    ("Change slide", "view-presentation"),
];

const fn mode(accent_light: Rgb, accent_dark: Rgb) -> Windows {
    Windows::Mode { foreground: [0; 3], accent_light, accent_dark }
}

/// The same accent colour in the dark mode.
fn dark(colours: Windows) -> Scheme {
    Scheme::windows(Some(match colours {
        Windows::Mode { accent_light, accent_dark, .. } => {
            Windows::Mode { foreground: [0xff; 3], accent_light, accent_dark }
        }
        other => other,
    }))
}

fn light(colours: Windows) -> Scheme {
    Scheme::windows(Some(colours))
}

fn part(index: usize) -> Slice {
    let (title, icon) = ICONS[index % ICONS.len()];
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("icons").join(icon);
    Slice {
        title: Some(title.into()),
        icon: file.with_extension("svg").to_str().map(ToOwned::to_owned),
    }
}

/// A menu, a selected part, a value and a pressed centre, all without keys.
fn views() -> [View; 4] {
    let slices = || vec![part(0), part(1), part(2), Slice::default()];
    [
        View::Menu { slices: slices(), selected: None, keys: Vec::new(), key: None },
        View::Menu { slices: slices(), selected: Some(1), keys: Vec::new(), key: None },
        View::Function {
            title: "Volume".into(),
            value: Some("40".into()),
            unit: Some("%".into()),
            key: None,
        },
        View::Pressed { title: Some("Volume".into()) },
    ]
}

/// What the centre says about keys: before something is selected, with a selected function, and
/// while the key is held.
fn views_with_keys() -> [View; 3] {
    let slices = || vec![part(0), part(1), part(2), part(5)];
    let key = || Some("Shift".into());
    let (value, unit) = (Some("42".into()), Some("%".into()));
    [
        menu(slices(), &[("Shift", "Volume"), ("Ctrl", "Undo and redo")]),
        View::Menu { slices: slices(), selected: Some(1), keys: Vec::new(), key: key() },
        View::Function { title: "Volume".into(), value, unit, key: key() },
    ]
}

/// The least and the most that the centre has to hold.
fn views_with_little_room() -> [View; 6] {
    const LONG: &str = "Switch to the tab beside the one that is open";
    let long = Slice { title: Some(LONG.into()), icon: part(6).icon };
    let slices = || vec![part(0), part(1), long.clone(), part(5)];
    let key = || Some("Shift".into());
    [
        menu(slices(), &[("Shift", "Volume")]),
        menu(slices(), &[("Shift", "Volume"), ("Ctrl", "Undo"), ("Alt", "Brightness")]),
        menu(slices(), &[("Shift", "Volume"), ("Ctrl", "Undo and redo"), ("Alt", LONG)]),
        View::Menu { slices: slices(), selected: Some(2), keys: Vec::new(), key: key() },
        View::Function { title: LONG.into(), value: Some("100".into()), unit: None, key: key() },
        View::Function { title: "Scroll".into(), value: None, unit: None, key: key() },
    ]
}

fn menu(slices: Vec<Slice>, keys: &[(&str, &str)]) -> View {
    let keys = keys.iter().map(|(key, title)| ((*key).into(), (*title).into())).collect();
    View::Menu { slices, selected: None, keys, key: None }
}

/// Puts pictures beside each other, over what could be a window.
fn sheet(pictures: &[Pixmap], columns: usize) -> Pixmap {
    let side = pictures.iter().map(Pixmap::width).max().unwrap_or(1);
    let rows = pictures.len().div_ceil(columns) as u32;
    let mut sheet = Pixmap::new(side * columns as u32, side * rows).expect("it is not empty");
    // Neither as light nor as dark as the dial.
    sheet.fill(Color::from_rgba8(0x8a, 0x93, 0xa0, 0xff));
    for (index, picture) in pictures.iter().enumerate() {
        let (x, y) = ((index % columns) as u32 * side, (index / columns) as u32 * side);
        let (paint, same) = (PixmapPaint::default(), Transform::identity());
        sheet.draw_pixmap(x as i32, y as i32, picture.as_ref(), &paint, same, None);
    }
    sheet
}

fn main() -> anyhow::Result<()> {
    let folder = std::env::args_os().nth(1).map(PathBuf::from).context("which folder?")?;
    fs::create_dir_all(&folder)?;
    let painter = Painter::new();
    let paint = |scheme: Scheme, size, scale, views: &[View]| -> Vec<Pixmap> {
        let look = Look::of(Style::DESKTOP, size, || Some(scheme));
        views.iter().map(|view| painter.paint(view, &look, scale)).collect()
    };
    let save = |name: &str, pictures: &[Pixmap], columns| -> anyhow::Result<()> {
        let path = folder.join(name).with_extension("png");
        write_png(&sheet(pictures, columns), fs::File::create(&path)?)?;
        println!("{}", path.display());
        Ok(())
    };
    let own = scheme::chosen().context("this desktop has no colours")?;
    let all = [views().to_vec(), views_with_keys().to_vec()].concat();
    for (name, scheme) in [
        ("dark", dark(BLUE)),
        ("light", light(BLUE)),
        ("dark-yellow", dark(YELLOW)),
        ("light-yellow", light(YELLOW)),
        ("contrast-theme", light(CONTRAST)),
        ("this-computer", own),
    ] {
        for size in Size::ALL {
            for scale in [1.0, 1.5] {
                let name = format!("{name}-{}-{}", size.name(), scale * 100.0);
                save(&name, &paint(scheme, size, scale, &all), 4)?;
            }
        }
    }
    for (name, scheme) in [("icons-dark", dark(BLUE)), ("icons-light", light(BLUE))] {
        // Each is selected once, with the ones that follow beside it.
        let views = (0..ICONS.len()).map(|index| View::Menu {
            slices: (index..index + 5).map(part).collect(),
            selected: Some(0),
            keys: Vec::new(),
            key: None,
        });
        let views: Vec<_> = views.collect();
        save(name, &paint(scheme, Size::Normal, 1.0, &views), 5)?;
    }
    for (name, scheme) in [("lines-dark", dark(BLUE)), ("lines-light", light(BLUE))] {
        // The strength grows from left to right.
        let pictures = [0.06, 0.12, 0.18, 0.25].map(|line| {
            let mut pictures = paint(Scheme { line, ..scheme }, Size::Normal, 1.5, &views()[1..=1]);
            pictures.remove(0)
        });
        save(name, &pictures, 4)?;
    }
    // The styles below each other, each with the normal size and then the compact one.
    for scale in [1.0, 1.5] {
        for (name, views) in [
            ("keys", views_with_keys().to_vec()),
            ("keys-little-room", views_with_little_room().to_vec()),
        ] {
            let mut pictures = Vec::new();
            for style in Style::ALL {
                // One of the two names for the colours of the desktop is light here.
                let scheme = if style == Style::Windows { light(BLUE) } else { dark(BLUE) };
                for size in Size::ALL {
                    let look = Look::of(style, size, || Some(scheme));
                    pictures.extend(views.iter().map(|view| painter.paint(view, &look, scale)));
                }
            }
            save(&format!("{name}-{}", scale * 100.0), &pictures, 6)?;
        }
    }
    let look = Look::of(Style::DESKTOP, Size::Normal, || Some(own));
    for scale in [1.0, 2.0, 2.5] {
        // The usual time of each view. Other programs disturb single pictures.
        let times: Vec<_> = all
            .iter()
            .map(|view| {
                let mut times = [(); 51].map(|()| {
                    let start = Instant::now();
                    painter.paint(view, &look, scale);
                    start.elapsed()
                });
                times.sort();
                format!("{:.1} ms", times[25].as_secs_f64() * 1000.0)
            })
            .collect();
        println!("{} %: {}", scale * 100.0, times.join(", "));
    }
    Ok(())
}

/// Without compression, which would need a library.
fn write_png(picture: &Pixmap, mut file: impl Write) -> io::Result<()> {
    const LARGEST_BLOCK: usize = 0xffff;

    let (width, height) = (picture.width(), picture.height());
    // Eight bits each for red, green, blue and opacity, in the usual order.
    let header = [&width.to_be_bytes()[..], &height.to_be_bytes(), &[8, 6, 0, 0, 0]].concat();
    let mut rows = Vec::new();
    for row in picture.pixels().chunks(width as usize) {
        // As it is, not as the difference to the row above.
        rows.push(0);
        for pixel in row {
            let pixel = pixel.demultiply();
            rows.extend([pixel.red(), pixel.green(), pixel.blue(), pixel.alpha()]);
        }
    }
    let mut data = vec![0x78, 0x01];
    let mut blocks = rows.chunks(LARGEST_BLOCK).peekable();
    while let Some(block) = blocks.next() {
        let length = block.len() as u16;
        data.push(u8::from(blocks.peek().is_none()));
        data.extend([length.to_le_bytes(), (!length).to_le_bytes()].concat());
        data.extend(block);
    }
    let (one, two) = rows.iter().fold((1, 0), |(one, two), byte| {
        let one = (one + u32::from(*byte)) % 65521;
        (one, (two + one) % 65521)
    });
    data.extend((two << 16 | one).to_be_bytes());

    file.write_all(b"\x89PNG\r\n\x1a\n")?;
    for (kind, data) in [(b"IHDR", &header), (b"IDAT", &data), (b"IEND", &Vec::new())] {
        let content = [&kind[..], data].concat();
        file.write_all(&(data.len() as u32).to_be_bytes())?;
        file.write_all(&content)?;
        file.write_all(&checksum(&content).to_be_bytes())?;
    }
    Ok(())
}

/// The CRC-32 that PNG wants.
fn checksum(data: &[u8]) -> u32 {
    !data.iter().fold(!0, |sum, byte| {
        (0..8).fold(sum ^ u32::from(*byte), |sum, _| {
            if sum & 1 == 1 { sum >> 1 ^ 0xedb8_8320 } else { sum >> 1 }
        })
    })
}
