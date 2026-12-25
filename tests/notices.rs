//! `packaging/notices.py` collects the licence texts that have to come with the programs.

#![cfg(target_os = "linux")]

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

/// Runs the script for the workspace in `directory`, or returns nothing without Python.
fn notices(directory: &Path) -> Option<Output> {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("packaging/notices.py");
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

#[test]
fn every_library_in_the_programs_is_listed_with_its_texts() {
    let Some(output) = notices(Path::new(env!("CARGO_MANIFEST_DIR"))) else { return };
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let output = String::from_utf8(output.stdout).unwrap();
    for (library, text) in [
        ("evdev", "Permission is hereby granted"),
        ("winit", "Apache License"),
        ("iced", "Iced contributors"),
        // Its only text is for a part of it. Its own is in `iced`.
        ("iced_core", "Iced contributors"),
        ("iced_core", "Apache License"),
        // In the source of the protocols
        ("wayland-client", "Kristian Høgsberg"),
        ("wayland-protocols-wlr", "Drew DeVault"),
        ("wayland-protocols-plasma", "Martin Gräßlin"),
        // At the top of a source file
        ("futures-channel", "Dmitry Vyukov"),
        ("tracing-subscriber", "Rich Felker"),
        // In a file with another name
        ("glam", "DirectXMath"),
        ("Rust standard library", "The Rust Project"),
        ("Rust standard library", "Amanieu d'Antras"),
        ("Rust standard library", "Unicode, Inc"),
    ] {
        assert!(output.lines().any(|line| line.starts_with(&format!("{library} "))), "{library}");
        let found = texts_of(library, &output).iter().any(|found| found.contains(text));
        assert!(found, "{library}: {text}");
    }
    // Only used by the tests
    assert!(!output.lines().any(|line| line.starts_with("iced_test ")));
    // The programs' own licence is in LICENSE.
    assert!(!output.lines().any(|line| line.starts_with("odial")));
}

#[test]
fn a_library_without_a_text_is_an_error() {
    let root = tempfile::tempdir().unwrap();
    let write = |path: &str, text: &str| {
        let path = root.path().join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    };
    write(
        "app/Cargo.toml",
        "[package]\nname = \"app\"\nversion = \"1.0.0\"\n[dependencies]\nbare = { path = \"../bare\" }\n",
    );
    write("app/src/main.rs", "fn main() {}\n");
    write(
        "app/Cargo.lock",
        "version = 4\n[[package]]\nname = \"app\"\nversion = \"1.0.0\"\ndependencies = [\"bare\"]\n\
         [[package]]\nname = \"bare\"\nversion = \"1.2.3\"\n",
    );
    write(
        "bare/Cargo.toml",
        "[package]\nname = \"bare\"\nversion = \"1.2.3\"\nlicense = \"MIT\"\n",
    );
    write("bare/src/lib.rs", "");

    let app = root.path().join("app");
    let fails = || {
        let output = notices(&app)?;
        assert!(!output.status.success());
        let error = String::from_utf8(output.stderr).unwrap();
        assert!(error.contains("bare 1.2.3"), "{error}");
        Some(())
    };
    let Some(()) = fails() else { return };
    write("bare/COPYRIGHT", "Copyright 2020 Somebody");
    fails();
    write("bare/src/parser/LICENSE", "Copyright 2021 A part. Permission is hereby granted");
    fails();

    write("bare/LICENSE", "Copyright 2020 Somebody. Permission is hereby granted");
    write(
        "bare/src/lib.rs",
        "// Copyright 2022 A source file\n//\n// Permission is hereby granted\n\nfn code() {}\n// More\n",
    );
    let output = notices(&app).unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let output = String::from_utf8(output.stdout).unwrap();
    let texts = texts_of("bare", &output);
    assert!(texts.iter().any(|text| text.contains("2020 Somebody. Permission")));
    assert!(texts.iter().any(|text| text.contains("2021 A part")));
    let header = "Copyright 2022 A source file\n\nPermission is hereby granted";
    assert!(texts.iter().any(|text| text.trim() == header), "only the notice, without code");
}
