//! The configuration file on the disk.

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process;

/// A missing file is the same as an empty one.
pub fn load(path: &Path) -> Result<String, String> {
    match fs::read_to_string(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(String::new()),
        text => text.map_err(|error| format!("cannot read {}: {error}", path.display())),
    }
}

/// Replaces `original`, which the changes are based on, by `text`. Either all of it is written
/// or nothing.
pub fn save(path: &Path, original: &str, text: &str) -> Result<(), String> {
    if load(path)? != original {
        return Err(format!(
            "{} was changed by another program in the meantime. Close this window and open it \
             again to see the new content",
            path.display()
        ));
    }
    write(path, text).map_err(|error| format!("cannot write {}: {error}", path.display()))
}

fn write(path: &Path, text: &str) -> io::Result<()> {
    let path = target(path)?;
    let old = fs::metadata(&path).ok().map(|file| file.permissions());
    if old.as_ref().is_some_and(|permissions| permissions.readonly()) {
        return Err(io::Error::new(io::ErrorKind::PermissionDenied, "it is write-protected"));
    }
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let new = path.with_extension(format!("toml.{}.new", process::id()));
    // Never an existing file, which would belong to someone else.
    let mut file = File::create_new(&new)?;
    let written = (|| {
        if let Some(permissions) = old {
            file.set_permissions(permissions)?;
        }
        file.write_all(text.as_bytes())?;
        file.sync_all()?;
        fs::rename(&new, &path)
    })();
    if written.is_err() {
        let _ = fs::remove_file(&new);
    }
    written
}

/// Where links lead, for example into a collection of configuration files, so that they stay
/// links. Also if there is no file yet.
fn target(path: &Path) -> io::Result<PathBuf> {
    /// As many as the kernel follows. More would be a circle.
    const MOST_LINKS: usize = 40;

    let mut path = path.to_owned();
    for _ in 0..MOST_LINKS {
        match fs::read_link(&path) {
            Ok(target) => path = path.parent().unwrap_or(Path::new("")).join(target),
            Err(_) => return Ok(path),
        }
    }
    Err(io::Error::other("its links go in circles"))
}
