//! Draws the pages of the settings window into files, to look at them and to compare them before
//! and after a change. It opens no window.
//!
//! `cargo run -p odial-settings --example pages -- FOLDER [PART]` draws all of them, or those with
//! this part in their names. The ones for Windows need its fonts.

use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::{env, fs};

use anyhow::Context;
use iced::keyboard::key::{Code, Physical};
use iced::mouse::Cursor;
use iced::{Event, Font, Size, window};
use iced_test::core::clipboard;
use iced_test::core::renderer::{Headless, Style};
use iced_test::core::theme::Base;
use iced_test::futures::futures::executor::block_on;
use iced_test::runtime::UserInterface;
use iced_test::runtime::user_interface::Cache;
use odial::config::{self, Aim, Modifier};
use odial::preview::Current;
use odial::scheme::{Contrast, Scheme, Windows};
use odial_settings::applications::Application;
use odial_settings::colours::{Colours, Sizes};
use odial_settings::document::{Menu, Use};
use odial_settings::window::{ActionKind, Message, Recorded, Slot, Start, Window};

/// As the window opens.
const SIZE: Size = Size::new(860.0, 620.0);

const FILE: &str = r#"
[[app]]
match = ["firefox"]
[[app.function]]
title = "Scroll"
clockwise = { scroll = -1 }
counterclockwise = { scroll = 1 }
[[app.function]]
title = "Switch tab"
clockwise = { keys = ["KEY_LEFTCTRL", "KEY_PAGEDOWN"] }
counterclockwise = { keys = ["KEY_LEFTCTRL", "KEY_PAGEUP"] }
modifier = "shift"
[[app.function]]
title = "Programs"
[[app.function.function]]
title = "All windows"
press = { keys = ["KEY_LEFTMETA", "KEY_TAB"] }
[[app.function.function]]
title = "Editor"
press = { command = "editor" }
[[app]]
match = ["krita"]
[[app.function]]
title = "Zoom"
clockwise = { keys = ["KEY_LEFTCTRL", "KEY_KPPLUS"] }
counterclockwise = { keys = ["KEY_LEFTCTRL", "KEY_KPMINUS"] }
"#;

/// Too long for one line in the list.
const LONG: &str =
    "Switch to the tab beside the one that is open, or to the first one after the last";

/// Like the one that `windows::asus` has.
const IN_THE_WAY: &str = "odial does not react, because the dial of ASUS is on. To use odial, open \
                          Services in Windows as administrator, stop \"ASUS Dial Service\", and set \
                          it to Disabled.";

fn main() -> anyhow::Result<()> {
    let folder = PathBuf::from(env::args().nth(1).context("which folder?")?);
    let part = env::args().nth(2).unwrap_or_default();
    fs::create_dir_all(&folder)?;
    let configuration = tempfile::tempdir()?;
    let file = configuration.path().join("config.toml");
    fs::write(&file, FILE)?;
    for (look, colours, scales) in looks() {
        for (page, messages) in pages() {
            for scale in scales {
                let name = format!("{look}-{page}-{}.png", 100.0 * scale);
                if !name.contains(&part) {
                    continue;
                }
                let mut window = Window::new(file.clone(), programs()).with_colours(colours);
                for message in messages.clone() {
                    window.update(message);
                }
                draw(&window, *scale, &folder.join(name))?;
            }
        }
    }
    Ok(())
}

/// With the scales of the screen that matter there.
fn looks() -> Vec<(&'static str, Colours, &'static [f32])> {
    // The standard blue, and a very light yellow.
    let blue = Windows::Mode {
        foreground: [0; 3],
        accent_light: [0x60, 0xcd, 0xff],
        accent_dark: [0x00, 0x5f, 0xb8],
    };
    let yellow = Windows::Mode {
        foreground: [0; 3],
        accent_light: [0xff, 0xf1, 0x9d],
        accent_dark: [0xff, 0xf1, 0x9d],
    };
    let dark = Windows::Mode {
        foreground: [0xff; 3],
        accent_light: [0x60, 0xcd, 0xff],
        accent_dark: [0x00, 0x5f, 0xb8],
    };
    // As the one that is called "Aquatic".
    let contrast = Windows::Contrast(Contrast {
        window: [0x20; 3],
        window_text: [0xff; 3],
        button: [0x20; 3],
        button_text: [0xff; 3],
        grey_text: [0xa6; 3],
        highlight: [0x8e, 0xe3, 0xf0],
        highlight_text: [0x26, 0x3b, 0x50],
    });
    let windows = |colours| Colours::windows(Scheme::windows(Some(colours)));
    vec![
        ("breeze-light", Colours::BREEZE_LIGHT, &[1.0]),
        ("breeze-dark", Colours::BREEZE_DARK, &[1.0]),
        ("windows-light", windows(blue), &[1.0, 1.5]),
        ("windows-dark", windows(dark), &[1.0, 1.5]),
        ("windows-bright", windows(yellow), &[1.5]),
        ("windows-contrast", windows(contrast), &[1.5]),
    ]
}

fn programs() -> Vec<Application> {
    let names = ["Blender", "Calculator", "Firefox", "Inkscape", "Krita", "Notes", "Terminal"];
    let program = |name: &str| Application { name: name.into(), classes: vec![name.into()] };
    names.map(program).into()
}

/// A program that is not installed, with more than its name in its title.
fn unknown() -> Current {
    let window = config::Window {
        class: "sketch".into(),
        executable: "sketch.exe".into(),
        title: "(Unsaved) — Sketch 2.1".into(),
    };
    Current { menu: config::Menu::default(), window }
}

/// How to get to each page.
fn pages() -> Vec<(&'static str, Vec<Message>)> {
    let app = || Message::Choose(Menu::App(0));
    let key = |code| Physical::Code(code);
    vec![
        ("menu", vec![app()]),
        ("menu-changed", vec![app(), Message::Move(0, 1), Message::PickPreset(3)]),
        ("windows-dial", vec![app(), Message::WindowsDial(0, true)]),
        ("rename-app", vec![app(), Message::Rename]),
        ("new-app", vec![Message::Recalled(unknown())]),
        ("group", vec![app(), Message::Choose(Menu::App(0).group(2))]),
        ("functions", vec![app(), Message::AddFunction]),
        (
            "shortcut",
            vec![app(), Message::Change(1), Message::Record(Recorded::Shortcut(Slot::Left))],
        ),
        (
            "shortcut-keys",
            vec![
                app(),
                Message::Change(1),
                Message::Record(Recorded::Shortcut(Slot::Left)),
                Message::KeyPressed(key(Code::ControlLeft)),
                Message::KeyPressed(key(Code::KeyZ)),
            ],
        ),
        (
            "command",
            vec![
                app(),
                Message::AddFunction,
                Message::OwnFunction,
                Message::Use(Use::Pressing),
                Message::ActionKind(Slot::Press, ActionKind::Command),
            ],
        ),
        ("wheel", wheel(vec![])),
        ("wheel-keys", wheel(vec![Message::Record(Recorded::Wheel)])),
        ("wheel-missing", wheel(vec![Message::Done])),
        ("wheel-mouse", wheel(vec![Message::Hold("BTN_MIDDLE".into()), Message::Aim(Aim::Mouse)])),
        ("wheel-gamepad", wheel(vec![Message::Hold("BTN_THUMBR".into())])),
        ("wheel-menu", wheel(vec![Message::Hold("BTN_TL".into()), Message::Done])),
        // Krita has no key yet.
        ("menu-tip", vec![Message::Choose(Menu::App(1))]),
        ("key-none", vec![app(), Message::Change(0)]),
        ("key-chosen", vec![app(), Message::Change(0), Message::Modifier(Some(Modifier::Ctrl))]),
        (
            "key-chosen-long",
            vec![
                app(),
                Message::Change(1),
                Message::Title(LONG.into()),
                Message::Modifier(Some(Modifier::Alt)),
            ],
        ),
        ("key-in-use", vec![app(), Message::Change(0), Message::Modifier(Some(Modifier::Shift))]),
        ("key-title", vec![app(), Message::Change(1), Message::Title(LONG.into()), Message::Done]),
        ("menu-reset", vec![Message::PickPreset(3)]),
        ("function-reset", vec![Message::Change(1), Message::Modifier(Some(Modifier::Ctrl))]),
        ("name", vec![app(), Message::AddGroup]),
        ("dial", vec![Message::OpenScreen]),
        ("dial-off", vec![Message::OpenScreen, Message::ShowDial(false)]),
        ("start-off-menu", vec![Message::StartsAtSignIn(Some(Start::Off))]),
        ("start-on", vec![Message::OpenScreen, Message::StartsAtSignIn(Some(Start::On))]),
        ("start-off", vec![Message::OpenScreen, Message::StartsAtSignIn(Some(Start::Off))]),
        (
            "start-off-for-all",
            vec![Message::OpenScreen, Message::StartsAtSignIn(Some(Start::OffForAll))],
        ),
        ("dial-wrong-time", vec![Message::OpenScreen, Message::Seconds("soon".into())]),
        ("search", vec![Message::AddApp]),
        ("search-added", vec![Message::AddApp, Message::PickApp(0), Message::Search("e".into())]),
        ("question", vec![app(), Message::Move(0, 1), Message::CloseRequested]),
        ("warning", vec![app(), Message::InTheWay(Some(IN_THE_WAY.into()))]),
        ("warning-dial", vec![Message::InTheWay(Some(IN_THE_WAY.into())), Message::OpenScreen]),
    ]
}

/// The page for a new function that is a radial menu, and what happens on it.
fn wheel(then: Vec<Message>) -> Vec<Message> {
    let start = [Message::Choose(Menu::App(0)), Message::AddFunction, Message::OwnWheel];
    start.into_iter().chain(then).collect()
}

/// Without a mouse and without the focus.
fn draw(window: &Window, scale: f32, path: &Path) -> anyhow::Result<()> {
    let size = window.colours().sizes().text;
    // As `platform::window::settings` has it.
    let font = if size == Sizes::WINDOWS.text {
        Font::with_name("Segoe UI Variable")
    } else {
        Font::DEFAULT
    };
    let renderer = <iced::Renderer as Headless>::new(font, size.into(), Some("tiny-skia"));
    let mut renderer = block_on(renderer).context("no renderer")?;
    let mut ui = UserInterface::build(window.view(), SIZE, Cache::default(), &mut renderer);
    let now = Event::Window(window::Event::RedrawRequested(std::time::Instant::now()));
    let cursor = Cursor::Unavailable;
    let _ = ui.update(&[now], cursor, &mut renderer, &mut clipboard::Null, &mut Vec::new());
    let theme = window.theme();
    let base = theme.base();
    ui.draw(&mut renderer, &theme, &Style { text_color: base.text_color }, cursor);
    let size = Size::new((SIZE.width * scale) as u32, (SIZE.height * scale) as u32);
    let pixels = renderer.screenshot(size, scale, base.background_color);
    fs::write(path, png(size, &pixels)?).with_context(|| path.display().to_string())
}

/// A PNG file without compression, which needs no library.
fn png(size: Size<u32>, pixels: &[u8]) -> io::Result<Vec<u8>> {
    let mut file = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut part = |name: &[u8; 4], content: &[u8]| {
        let start = file.len() + 4;
        file.write_all(&(content.len() as u32).to_be_bytes())?;
        file.write_all(name)?;
        file.write_all(content)?;
        let sum = file[start..].iter().fold(u32::MAX, |sum, byte| {
            (0..8).fold(sum ^ u32::from(*byte), |sum, _| {
                if sum & 1 == 1 { (sum >> 1) ^ 0xedb8_8320 } else { sum >> 1 }
            })
        });
        file.write_all(&(!sum).to_be_bytes())
    };
    let header = [&size.width.to_be_bytes()[..], &size.height.to_be_bytes(), &[8, 6, 0, 0, 0]];
    part(b"IHDR", &header.concat())?;
    // Every line starts with a 0: its pixels are as they are.
    let lines = pixels.chunks(size.width as usize * 4).flat_map(|line| [&[0], line].concat());
    let lines: Vec<u8> = lines.collect();
    let mut stream = vec![0x78, 0x01];
    let blocks = lines.chunks(usize::from(u16::MAX));
    let last = blocks.len() - 1;
    for (index, block) in blocks.enumerate() {
        let length = block.len() as u16;
        stream.push(u8::from(index == last));
        stream.extend(length.to_le_bytes());
        stream.extend((!length).to_le_bytes());
        stream.extend(block);
    }
    let (one, two) = lines.iter().fold((1_u32, 0_u32), |(one, two), byte| {
        let one = (one + u32::from(*byte)) % 65_521;
        (one, (two + one) % 65_521)
    });
    stream.extend((two << 16 | one).to_be_bytes());
    part(b"IDAT", &stream)?;
    part(b"IEND", &[])?;
    Ok(file)
}
