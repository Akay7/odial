//! Windows has no icons for all programs, so odial brings its own. `display/icons/SOURCES.md` says
//! where they are from.

use std::fs::{File, OpenOptions};
use std::io::Read;
use std::os::windows::fs::OpenOptionsExt;
use std::os::windows::io::AsRawHandle;
use std::path::{self, Component, Path, Prefix};

use windows::Win32::Foundation::HANDLE;
use windows::Win32::Storage::FileSystem::{
    FILE_TYPE_DISK, GetDriveTypeW, GetFileType, SECURITY_IDENTIFICATION,
};
use windows::Win32::System::WindowsProgramming::DRIVE_REMOTE;
use windows::core::HSTRING;

/// The names of files in `display/icons`, with what is in them.
macro_rules! icons {
    ($($name:literal)*) => {
        [$((concat!($name, ".svg"), include_str!(concat!("../../icons/", $name, ".svg")))),*]
    };
}

static OWN: [(&str, &str); 26] = icons! {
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
    "view-visible"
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
    let path = path::absolute(icon).ok()?;
    if !is_here(&path, kind_of) {
        return None;
    }
    Some(Box::new(open_file(&path)?))
}

/// Whether the path, which is a whole one, leads to a drive of this computer. Another computer may
/// not answer for a long time, and the dial would not even leave the screen meanwhile.
fn is_here(path: &Path, kind_of: impl Fn(u8) -> u32) -> bool {
    let Some(Component::Prefix(prefix)) = path.components().next() else { return false };
    match prefix.kind() {
        Prefix::Disk(drive) | Prefix::VerbatimDisk(drive) => kind_of(drive) != DRIVE_REMOTE,
        _ => false,
    }
}

/// Of the drive with this letter.
fn kind_of(drive: u8) -> u32 {
    let root = HSTRING::from(format!(r"{}:\", char::from(drive)));
    // SAFETY: the text lives longer than the call.
    unsafe { GetDriveTypeW(&root) }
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

#[cfg(test)]
mod tests {
    use windows::Win32::System::WindowsProgramming::DRIVE_FIXED;

    use super::*;

    #[test]
    fn only_drives_of_this_computer_are_used() {
        let kind_of = |drive| if drive == b'Z' { DRIVE_REMOTE } else { DRIVE_FIXED };
        for (path, expected) in [
            (r"C:\icons\a.svg", true),
            (r"\\?\C:\icons\a.svg", true),
            (r"Z:\icons\a.svg", false),
            (r"\\?\Z:\icons\a.svg", false),
            (r"\\server\share\a.svg", false),
            (r"\\?\UNC\server\share\a.svg", false),
            (r"\\.\pipe\a", false),
            (r"\\?\GLOBALROOT\Device\Mup\server\share\a.svg", false),
        ] {
            assert_eq!(is_here(Path::new(path), kind_of), expected, "{path}");
        }
        assert_ne!(super::kind_of(b'C'), DRIVE_REMOTE);
    }
}
