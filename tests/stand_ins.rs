//! While the version for Windows was made, some parts of it did nothing yet. None may be left.

use std::fs;
use std::path::{Path, PathBuf};

const MARK: &str = "STAND-IN";

fn sources(folder: &Path, found: &mut Vec<PathBuf>) {
    let entries =
        fs::read_dir(folder).unwrap_or_else(|error| panic!("{}: {error}", folder.display()));
    for entry in entries {
        let path = entry.unwrap().path();
        if path.is_dir() {
            sources(&path, found);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            found.push(path);
        }
    }
}

#[test]
fn no_part_for_windows_is_a_stand_in() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut left = Vec::new();
    for crate_folder in ["src", "display/src", "settings/src"] {
        let mut files = Vec::new();
        sources(&root.join(crate_folder), &mut files);
        assert!(
            files.iter().any(|file| file.ends_with("windows.rs")),
            "{crate_folder} has no part for Windows"
        );
        for file in files {
            if fs::read_to_string(&file).unwrap().contains(MARK) {
                left.push(file);
            }
        }
    }
    assert!(left.is_empty(), "{MARK} in {left:#?}");
}
