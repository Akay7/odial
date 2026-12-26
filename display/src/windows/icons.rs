//! Windows has no icons for all programs, so odial brings its own. `display/icons/SOURCES.md` says
//! where they are from.

use std::fs::{File, OpenOptions};
use std::io::Read;
use std::os::windows::fs::OpenOptionsExt;
use std::os::windows::io::AsRawHandle;
use std::path::{Component, Path};

use windows::Win32::Foundation::HANDLE;
use windows::Win32::Storage::FileSystem::{FILE_TYPE_DISK, GetFileType, SECURITY_IDENTIFICATION};

/// The names of files in `display/icons`, with what is in them.
macro_rules! icons {
    ($($name:literal)*) => {
        [$((concat!($name, ".svg"), include_str!(concat!("../../icons/", $name, ".svg")))),*]
    };
}

static OWN: [(&str, &str); 25] = icons! {
    "audio-volume-medium-symbolic"
    "brightness-high"
    "draw-brush"
    "edit-undo"
    "format-font-size-more"
    "go-next"
    "go-next-view-page"
    "go-up"
    "keyframe-next"
    "mail-read"
    "media-seek-forward"
    "media-skip-forward"
    "music-note-16th"
    "object-order-raise"
    "player-volume"
    "rotation-allowed-symbolic"
    "speedometer"
    "tab-duplicate"
    "tools-report-bug"
    "transform-rotate"
    "transform-scale"
    "view-list-icons"
    "view-media-track"
    "view-presentation"
    "zoom-in"
};

/// What the configuration calls an icon is the name of an own one, or a path.
pub(crate) fn open(icon: &str) -> Option<Box<dyn Read>> {
    let mut parts = Path::new(icon).components();
    if let (Some(Component::Normal(_)), None) = (parts.next(), parts.next()) {
        // Never a file in the current folder, which can be any.
        let (_, text) = OWN.iter().find(|(name, _)| *name == icon)?;
        return Some(Box::new(text.as_bytes()));
    }
    Some(Box::new(open_file(Path::new(icon))?))
}

fn open_file(path: &Path) -> Option<File> {
    let mut options = OpenOptions::new();
    // If it is a pipe, whoever has made it may see who we are, but not act for us.
    let options = options.read(true).security_qos_flags(SECURITY_IDENTIFICATION.0);
    let file = options.open(path).ok()?;
    // Reading a device or a pipe could block or never end. `is_file` is no help: it is also true
    // for a pipe.
    // SAFETY: the handle is open as long as `file`.
    let kind = unsafe { GetFileType(HANDLE(file.as_raw_handle())) };
    (kind == FILE_TYPE_DISK).then_some(file)
}
