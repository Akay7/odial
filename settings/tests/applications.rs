use std::fs;
use std::path::{Path, PathBuf};

use odial_settings::applications::{Application, find, recognise};

fn write(folder: &Path, name: &str, lines: &str) {
    let path = folder.join(name);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, format!("[Desktop Entry]\nType=Application\n{lines}\n")).unwrap();
}

fn application(name: &str, class: &str) -> Application {
    Application { name: name.into(), classes: vec![class.into()] }
}

fn found(folders: &[&Path], language: &str) -> Vec<Application> {
    find(&folders.iter().map(PathBuf::from).collect::<Vec<_>>(), language)
}

#[test]
fn programs_are_found_with_their_window_class() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "org.kde.kate.desktop", "Name=Kate\nName[ru]=Кейт\nExec=kate");
    write(dir.path(), "code.desktop", "Name = Visual Studio Code\nStartupWMClass=Code\nExec=x");
    write(dir.path(), "vendor/tool.desktop", "Name=a tool\nExec=x");
    let expected = [
        application("a tool", "vendor-tool"),
        application("Kate", "org.kde.kate"),
        application("Visual Studio Code", "Code"),
    ];
    assert_eq!(found(&[dir.path()], "en_US.UTF-8"), expected);
    assert_eq!(found(&[dir.path()], "ru_RU.UTF-8")[2], application("Кейт", "org.kde.kate"));
    assert_eq!(found(&[dir.path(), Path::new("/nonexistent")], "").len(), 3);
}

#[test]
fn only_programs_with_a_window_entry_count() {
    let dir = tempfile::tempdir().unwrap();
    write(dir.path(), "hidden.desktop", "Name=Hidden\nNoDisplay=true");
    write(dir.path(), "deleted.desktop", "Name=Deleted\nHidden=true");
    write(dir.path(), "nameless.desktop", "Exec=x");
    fs::write(dir.path().join("link.desktop"), "[Desktop Entry]\nType=Link\nName=Link").unwrap();
    fs::write(dir.path().join("broken.desktop"), [0xff, 0xfe, 0x00]).unwrap();
    fs::write(dir.path().join("readme.txt"), "[Desktop Entry]\nType=Application\nName=x").unwrap();
    // Only the first section describes the program.
    write(dir.path(), "good.desktop", "Name=Good\n[Desktop Action new]\nName=New window");
    assert_eq!(found(&[dir.path()], ""), [application("Good", "good")]);
}

#[test]
fn the_users_own_entry_replaces_the_one_of_the_system() {
    let (own, system) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    write(own.path(), "a.desktop", "Name=Mine");
    write(own.path(), "b.desktop", "Name=B\nNoDisplay=true");
    write(system.path(), "a.desktop", "Name=Theirs");
    write(system.path(), "b.desktop", "Name=B");
    assert_eq!(found(&[own.path(), system.path()], ""), [application("Mine", "a")]);
}

#[test]
fn patterns_are_recognised_like_odial_does() {
    let programs = [
        application("OSS Code", "code-oss"),
        application("Visual Studio Code", "Code"),
        application("Kate", "org.kde.kate"),
    ];
    let name = |patterns: &[&str]| {
        let patterns: Vec<_> = patterns.iter().map(|text| text.to_string()).collect();
        recognise(&programs, &patterns).map(|program| program.name.clone())
    };
    assert_eq!(name(&["code"]).as_deref(), Some("Visual Studio Code"), "the exact one first");
    assert_eq!(name(&["KATE"]).as_deref(), Some("Kate"), "a part of the class is enough");
    assert_eq!(name(&["krita", "code-oss"]).as_deref(), Some("OSS Code"));
    assert_eq!(name(&["krita"]), None);
    assert_eq!(name(&[]), None);
}

/// Some programs report the one and some the other, depending on how they were built.
#[test]
fn a_class_that_differs_from_the_file_name_gives_both() {
    let dir = tempfile::tempdir().unwrap();
    write(
        dir.path(),
        "org.telegram.desktop.desktop",
        "Name=Telegram\\sApp\nStartupWMClass=Telegram",
    );
    let found = found(&[dir.path()], "");
    assert_eq!(found[0].name, "Telegram App");
    assert_eq!(found[0].classes, ["Telegram", "org.telegram.desktop"]);
}
