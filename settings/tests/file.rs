use std::fs;
#[cfg(target_os = "linux")]
use std::os::unix::fs::{PermissionsExt, symlink};

use odial_settings::file::{load, save};

#[test]
fn a_missing_file_is_empty_and_made_with_its_folder() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("odial/config.toml");
    assert_eq!(load(&path).unwrap(), "");
    save(&path, "", "new").unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), "new");
    assert_eq!(fs::read_dir(path.parent().unwrap()).unwrap().count(), 1, "nothing left behind");
}

#[test]
fn a_file_changed_by_someone_else_is_not_overwritten() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    fs::write(&path, "theirs").unwrap();
    for original in ["ours", ""] {
        assert!(save(&path, original, "new").unwrap_err().contains("changed"));
    }
    assert_eq!(fs::read_to_string(&path).unwrap(), "theirs");
    save(&path, "theirs", "new").unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), "new");
}

#[cfg(target_os = "linux")]
#[test]
fn links_and_permissions_stay() {
    let dir = tempfile::tempdir().unwrap();
    let (real, link) = (dir.path().join("dotfiles.toml"), dir.path().join("config.toml"));
    fs::write(&real, "old").unwrap();
    fs::set_permissions(&real, fs::Permissions::from_mode(0o600)).unwrap();
    symlink(&real, &link).unwrap();
    save(&link, "old", "new").unwrap();
    assert!(link.is_symlink());
    assert_eq!(fs::read_to_string(&real).unwrap(), "new");
    assert_eq!(fs::metadata(&real).unwrap().permissions().mode() & 0o777, 0o600);
}

#[cfg(target_os = "linux")]
#[test]
fn a_failure_is_told_and_keeps_the_old_file() {
    let dir = tempfile::tempdir().unwrap();
    assert!(load(dir.path()).is_err(), "a folder");
    let path = dir.path().join("config.toml");
    fs::write(&path, "old").unwrap();
    fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o500)).unwrap();
    let result = save(&path, "old", "new");
    fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o700)).unwrap();
    if !nix::unistd::getuid().is_root() {
        assert!(result.is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), "old");
    }
}

#[cfg(target_os = "linux")]
#[test]
fn links_to_files_still_to_come_stay() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    // A link to a file that is still to come.
    symlink(dir.path().join("later.toml"), &path).unwrap();
    save(&path, "", "new").unwrap();
    assert!(path.is_symlink());
    assert_eq!(fs::read_to_string(dir.path().join("later.toml")).unwrap(), "new");

    // A link to a link to a file that is still to come.
    let (first, second) = (dir.path().join("first.toml"), dir.path().join("second.toml"));
    symlink("second.toml", &first).unwrap();
    symlink("third.toml", &second).unwrap();
    save(&first, "", "new").unwrap();
    assert!(first.is_symlink() && second.is_symlink());
    assert_eq!(fs::read_to_string(dir.path().join("third.toml")).unwrap(), "new");
}

#[test]
fn unusual_files_are_not_lost() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("other.toml");
    let neighbour = dir.path().join("other.toml.new");
    fs::write(&neighbour, "mine").unwrap();
    save(&path, "", "new").unwrap();
    assert_eq!(fs::read_to_string(&neighbour).unwrap(), "mine");

    let mut permissions = fs::metadata(&path).unwrap().permissions();
    permissions.set_readonly(true);
    fs::set_permissions(&path, permissions).unwrap();
    assert!(save(&path, "new", "newer").unwrap_err().contains("write-protected"));
    assert_eq!(fs::read_to_string(&path).unwrap(), "new");
}
