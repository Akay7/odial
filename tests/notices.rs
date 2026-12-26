//! `packaging/notices.py` collects the licence texts that have to come with the programs.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use tempfile::TempDir;

fn script() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("packaging/notices.py")
}

/// Runs the script for the workspace in `directory`, or returns nothing without Python.
fn notices(script: &Path, directory: &Path) -> Option<Output> {
    if !Command::new("python3").arg("--version").output().is_ok_and(|out| out.status.success()) {
        eprintln!("skipped: no Python");
        return None;
    }
    let output = Command::new("python3").arg(script).current_dir(directory).output();
    Some(output.unwrap())
}

/// The texts in the output that the given library has to come with.
fn texts_of<'a>(library: &str, output: &'a str) -> Vec<&'a str> {
    let line = format!("\n{}\n", "=".repeat(80));
    let sections = output.split(line.as_str()).skip(1);
    sections
        .filter_map(|section| section.split_once(&format!("\n{}\n", "-".repeat(80))))
        .filter(|(names, _)| {
            names.split(", ").any(|name| name.split(' ').next() == Some(library) || name == library)
        })
        .map(|(_, text)| text)
        .collect()
}

/// On both systems
const LIBRARIES: [(&str, &str); 11] = [
    ("winit", "Apache License"),
    ("iced", "Iced contributors"),
    // Its only text is for a part of it. Its own is in `iced`.
    ("iced_core", "Iced contributors"),
    ("iced_core", "Apache License"),
    // At the top of a source file
    ("futures-channel", "Dmitry Vyukov"),
    ("tracing-subscriber", "Rich Felker"),
    // In a file with another name
    ("glam", "DirectXMath"),
    ("Rust standard library", "The Rust Project"),
    ("Rust standard library", "Amanieu d'Antras"),
    ("Rust standard library", "Unicode, Inc"),
    ("Rust standard library", "Microsoft Corporation"),
];

#[cfg(target_os = "linux")]
const OWN_LIBRARIES: [(&str, &str); 5] = [
    ("evdev", "Permission is hereby granted"),
    // In the source of the protocols
    ("wayland-client", "Kristian Høgsberg"),
    ("wayland-protocols-wlr", "Drew DeVault"),
    ("wayland-protocols-plasma", "Martin Gräßlin"),
    // The font in it has a file in LICENSES.
    ("sctk-adwaita", "Permission is hereby granted"),
];

#[cfg(target_os = "windows")]
const OWN_LIBRARIES: [(&str, &str); 2] = [
    ("windows", "Microsoft Corporation"),
    // From `missing-licences`
    ("clipboard-win", "Boost Software License"),
];

fn succeeds(output: Output) -> String {
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn every_library_in_the_programs_is_listed_with_its_texts() {
    let Some(output) = notices(&script(), Path::new(env!("CARGO_MANIFEST_DIR"))) else { return };
    let output = succeeds(output);
    let is_listed =
        |library: &str| output.lines().any(|line| line.starts_with(&format!("{library} ")));
    for (library, text) in LIBRARIES.into_iter().chain(OWN_LIBRARIES) {
        assert!(is_listed(library), "{library}");
        let found = texts_of(library, &output).iter().any(|found| found.contains(text));
        assert!(found, "{library}: {text}");
    }
    // Only used by the tests
    assert!(!is_listed("iced_test"));
    // It has the font Cantarell, whose licence the installer for Windows does not bring.
    assert_eq!(is_listed("sctk-adwaita"), cfg!(target_os = "linux"));
    // Only used to build on Windows
    assert!(!is_listed("winresource"));
    // The programs' own licence is in LICENSE.
    assert!(!output.lines().any(|line| line.starts_with("odial")));
}

/// A program with one library, `bare`.
struct Workspace(TempDir);

impl Workspace {
    fn new() -> Self {
        // The name shows whether the script reads what cargo says as UTF-8.
        let workspace = Self(tempfile::Builder::new().prefix("bücher").tempdir().unwrap());
        workspace.write(
            "app/Cargo.toml",
            "[package]\nname = \"app\"\nversion = \"1.0.0\"\n[dependencies]\nbare = { path = \"../bare\" }\n",
        );
        workspace.write("app/src/main.rs", "fn main() {}\n");
        workspace.write(
            "app/Cargo.lock",
            "version = 4\n[[package]]\nname = \"app\"\nversion = \"1.0.0\"\ndependencies = [\"bare\"]\n\
             [[package]]\nname = \"bare\"\nversion = \"1.2.3\"\n",
        );
        workspace.write(
            "bare/Cargo.toml",
            "[package]\nname = \"bare\"\nversion = \"1.2.3\"\nlicense = \"MIT\"\n",
        );
        workspace.write("bare/src/lib.rs", "");
        workspace
    }

    fn write(&self, path: &str, text: &str) {
        let path = self.0.path().join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn notices(&self, script: &Path) -> Option<Output> {
        notices(script, &self.0.path().join("app"))
    }

    /// The script has to stop with this. Returns nothing without Python.
    fn fails(&self, script: &Path, message: &str) -> Option<()> {
        let output = self.notices(script)?;
        assert!(!output.status.success());
        // On Windows not always UTF-8
        let error = String::from_utf8_lossy(&output.stderr);
        assert!(error.contains(message), "{error}");
        Some(())
    }
}

#[test]
fn a_library_without_a_text_is_an_error() {
    let workspace = Workspace::new();
    let fails = || workspace.fails(&script(), "no licence text found for: bare 1.2.3");
    let Some(()) = fails() else { return };
    workspace.write("bare/COPYRIGHT", "Copyright 2020 Somebody");
    fails();
    workspace
        .write("bare/src/parser/LICENSE", "Copyright 2021 A part. Permission is hereby granted");
    fails();

    workspace.write("bare/LICENSE", "Copyright 2020 Somebody. Permission is hereby granted");
    workspace.write(
        "bare/src/lib.rs",
        "// Copyright 2022 A source file\n//\n// Permission is hereby granted\n\nfn code() {}\n// More\n",
    );
    let output = succeeds(workspace.notices(&script()).unwrap());
    let texts = texts_of("bare", &output);
    assert!(texts.iter().any(|text| text.contains("2020 Somebody. Permission")));
    assert!(texts.iter().any(|text| text.contains("2021 A part")));
    let header = "Copyright 2022 A source file\n\nPermission is hereby granted";
    assert!(texts.iter().any(|text| text.trim() == header), "only the notice, without code");
}

#[test]
fn a_missing_text_can_be_added_until_the_library_has_one() {
    let workspace = Workspace::new();
    // A copy, because the script looks for the texts beside itself.
    let script = workspace.0.path().join("packaging/notices.py");
    let read = |file: &str| fs::read_to_string(self::script().with_file_name(file)).unwrap();
    for file in ["notices.py", "rust-standard-library.txt"] {
        workspace.write(&format!("packaging/{file}"), &read(file));
    }
    let added = "From https://example.org/bare\n\nCopyright Somebody. Permission is hereby granted";
    workspace.write("packaging/missing-licences/other.txt", added);
    let missing = "no licence text found for: bare 1.2.3";
    let Some(()) = workspace.fails(&script, missing) else { return };

    workspace.write("packaging/missing-licences/bare.txt", "Somewhere there is a text");
    workspace.fails(&script, missing);
    workspace.write("packaging/missing-licences/bare.txt", added);
    workspace.write("bare/COPYRIGHT", "Copyright 2020 Somebody");
    let output = succeeds(workspace.notices(&script).unwrap());
    let texts: Vec<_> = texts_of("bare", &output).into_iter().map(str::trim).collect();
    assert_eq!(texts, ["Copyright 2020 Somebody", added]);

    workspace.write("bare/LICENSE", "Copyright 2020 Somebody. Permission is hereby granted");
    workspace.fails(&script, "not needed any more in missing-licences: bare 1.2.3");
}
