//! The name of the settings window. Whoever reads it in one place looks for it in another.

use std::fs;
use std::path::Path;

use odial_settings::NAME;

fn read(path: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    fs::read_to_string(root.join(path)).unwrap()
}

#[test]
fn it_tells_whose_settings_these_are() {
    assert_eq!(NAME, "odial settings");
}

#[test]
fn the_program_menu_of_linux_has_the_same_name() {
    let entry = read("dist/odial-settings.desktop");
    let names: Vec<_> = entry.lines().filter(|line| line.starts_with("Name")).collect();
    assert_eq!(names, [format!("Name={NAME}")]);
}

#[test]
fn setup_makes_an_entry_with_the_same_name_and_calls_it_so() {
    let setup = read("packaging/windows/odial.iss");
    let entries: Vec<_> =
        setup.lines().filter(|line| line.starts_with(r#"Name: "{commonprograms}"#)).collect();
    let [entry] = entries[..] else { panic!("{entries:?}") };
    assert!(entry.starts_with(&format!(r#"Name: "{{commonprograms}}\{NAME}";"#)), "{entry}");

    // Each text in Setup that names it, in quotes: the entry, the last page and three messages.
    let quoted: Vec<_> =
        setup.split('"').filter(|text| text.to_lowercase().ends_with("dial settings")).collect();
    assert_eq!(quoted.len(), 5, "{quoted:?}");
    for text in quoted {
        assert!(text == NAME || text.ends_with(&format!(r"\{NAME}")), "{text}");
    }
}
