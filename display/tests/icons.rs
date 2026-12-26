//! The icons in `display/icons`, which odial brings for Windows, and where the display looks for
//! others there.

use std::fs;
use std::path::{Path, PathBuf};

use odial::config::{Size, Style};
use odial_display::look::Look;
use odial_display::message::{Slice, View};
use odial_display::picture::Painter;

/// Paints a ring with this title and icon beside empty parts.
fn paint(title: Option<&str>, icon: Option<&str>) -> Vec<u8> {
    let first = Slice { title: title.map(Into::into), icon: icon.map(Into::into) };
    let slices = [vec![first], vec![Slice::default(); 3]].concat();
    let look = Look::of(Style::Classic, Size::Normal, || None);
    Painter::new()
        .paint(&View::Menu { slices, selected: None, keys: Vec::new(), key: None }, &look, 1.0)
        .take()
}

fn folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("icons")
}

/// The names of the files, such as `zoom-in.svg`.
fn icons() -> Vec<String> {
    let files = fs::read_dir(folder()).unwrap();
    let names = files.map(|file| file.unwrap().file_name().into_string().unwrap());
    let names: Vec<_> = names.filter(|name| name.ends_with(".svg")).collect();
    assert!(names.len() >= 25, "{names:?}");
    names
}

#[test]
fn every_icon_can_be_seen() {
    let nothing = paint(None, None);
    for name in icons() {
        assert!(paint(None, folder().join(&name).to_str()) != nothing, "{name}");
    }
}

/// They end up in the program without anyone looking at them again.
#[test]
fn every_icon_is_only_a_shape_and_names_its_source() {
    let sources = fs::read_to_string(folder().join("SOURCES.md")).unwrap();
    for name in icons() {
        let text = fs::read_to_string(folder().join(&name)).unwrap();
        let elements = text.split('<').skip(1).map(|element| {
            element.split(|end: char| end.is_whitespace() || end == '>').next().unwrap()
        });
        for element in elements {
            assert!(["svg", "path", "/svg"].contains(&element), "{element} in {name}");
        }
        assert!(!text.contains("href") && !text.contains("url("), "{name}");
        assert!(sources.contains(&format!("| `{name}` | `")), "{name} has no source");
    }
    let licence = fs::read_to_string(folder().join("LICENSE")).unwrap();
    assert!(licence.contains("MIT License") && licence.contains("Microsoft"));
}

#[cfg(target_os = "windows")]
mod on_windows {
    use std::sync::mpsc;
    use std::time::Duration;
    use std::{env, thread};

    use tokio::net::windows::named_pipe::ServerOptions;

    use super::*;

    const LIMIT: Duration = Duration::from_secs(10);

    #[test]
    fn a_name_is_only_looked_up_among_the_own_icons() {
        let nothing = paint(None, None);
        for name in icons() {
            let file = paint(None, folder().join(&name).to_str());
            assert!(paint(None, Some(&name)) == file, "{name} is not in the program");
        }
        // The only test that depends on the current folder.
        let dir = tempfile::tempdir().unwrap();
        fs::copy(folder().join("zoom-in.svg"), dir.path().join("mine.svg")).unwrap();
        let before = env::current_dir().unwrap();
        env::set_current_dir(dir.path()).unwrap();
        let found = paint(None, Some("mine.svg"));
        // It can still be used, as a path.
        let path = paint(None, Some(r".\mine.svg"));
        env::set_current_dir(before).unwrap();
        assert!(found == nothing, "a file in the current folder");
        assert!(path != nothing);
        let title = paint(Some("Title"), None);
        for unknown in ["mine.svg", "zoom-in", "zoom-in.svg/", r"..\icons", "SOURCES.md", "NUL"] {
            assert!(paint(Some("Title"), Some(unknown)) == title, "{unknown}");
        }
    }

    #[test]
    fn a_path_can_be_anywhere_and_may_be_missing() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("own icon.svg");
        fs::copy(folder().join("tools-report-bug.svg"), &path).unwrap();
        assert!(paint(None, path.to_str()) == paint(None, Some("tools-report-bug.svg")));
        let title = paint(Some("Title"), None);
        for unusable in [
            "/usr/share/icons/breeze/actions/22/zoom-in.svg",
            dir.path().to_str().unwrap(),
            r"\\.\NUL",
            r"C:\nonexistent.svg",
        ] {
            assert!(paint(Some("Title"), Some(unusable)) == title, "{unusable}");
        }
    }

    /// Reading from one could wait for ever.
    #[tokio::test]
    async fn a_pipe_is_not_read() {
        let name = format!(r"\\.\pipe\odial-test-icon-{}", std::process::id());
        // Several, because only looking at the file takes one, too.
        let _servers: Vec<_> =
            (0..4).map(|_| ServerOptions::new().create(&name).unwrap()).collect();
        assert!(paint_in_time(&name) == paint(Some("Title"), None));
    }

    /// Windows tries for 21 seconds to reach a computer that does not answer, and the dial would
    /// stay on the screen meanwhile. These addresses are reserved for examples.
    #[test]
    fn an_icon_on_another_computer_is_not_looked_for() {
        // Windows remembers for a while that nobody has answered.
        let host = |first: u32| format!("192.0.2.{}", (std::process::id() / 4 + first) % 254 + 1);
        let title = paint(Some("Title"), None);
        for path in [
            format!(r"\\{}\share\icon.svg", host(0)),
            format!("//{}/share/icon.svg", host(1)),
            format!(r"\\?\UNC\{}\share\icon.svg", host(2)),
            format!(r"\\.\UNC\{}\share\icon.svg", host(3)),
            format!(r"\\?\GLOBALROOT\??\UNC\{}\share\icon.svg", host(4)),
        ] {
            assert!(paint_in_time(&path) == title, "{path}");
        }
    }

    fn paint_in_time(icon: &str) -> Vec<u8> {
        let (sender, result) = mpsc::channel();
        let name = icon.to_owned();
        thread::spawn(move || sender.send(paint(Some("Title"), Some(&name))));
        result.recv_timeout(LIMIT).unwrap_or_else(|_| panic!("it waits for {icon}"))
    }
}
