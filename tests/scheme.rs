#![cfg(target_os = "linux")]

use std::fs;
use std::path::PathBuf;
use std::slice::from_ref;

use odial::linux::scheme::kde;

/// The scheme of openSUSE, shortened, with other groups around it.
const OPENSUSE: &str = "\
[$Version]
update_info=x

[Colors:Button]
BackgroundNormal=239,240,241
ForegroundNormal=35,38,40

[Colors:Selection]
BackgroundNormal=61,174,233
ForegroundNormal=252,252,252

[Colors:View]
BackgroundNormal=252,252,252
ForegroundNormal=1,2,3

[Colors:Window]
BackgroundNormal=239,240,241
DecorationFocus=61,174,233
ForegroundInactive=127,140,141
ForegroundNegative=218,68,83
ForegroundNormal=35,38,39

[Other]
BackgroundNormal=0,0,0
";

#[test]
fn the_colours_of_the_chosen_scheme_are_used() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("kdeglobals");
    fs::write(&file, OPENSUSE).unwrap();
    let colours = kde(&[file], &[]).unwrap();
    assert_eq!(colours.window, [239, 240, 241]);
    assert_eq!(colours.view, [252, 252, 252]);
    assert_eq!(colours.button, [239, 240, 241]);
    assert_eq!(colours.text, [35, 38, 39]);
    assert_eq!(colours.button_text, [35, 38, 40]);
    assert_eq!(colours.quiet_text, [127, 140, 141]);
    assert_eq!(colours.selection, [61, 174, 233]);
    assert_eq!(colours.selected_text, [252, 252, 252]);
    assert_eq!(colours.focus, [61, 174, 233]);
    assert_eq!(colours.negative, [218, 68, 83]);
}

#[test]
fn a_scheme_can_be_given_by_name() {
    let dir = tempfile::tempdir().unwrap();
    let (own, system) = (dir.path().join("own"), dir.path().join("system"));
    let schemes = dir.path().join("color-schemes");
    fs::create_dir(&schemes).unwrap();
    let purple = OPENSUSE.replace("61,174,233", "128,0,128");
    fs::write(schemes.join("Purple.colors"), purple).unwrap();
    fs::write(&system, "[General]\nColorScheme=Purple\n").unwrap();
    let files = [own.clone(), system];
    assert_eq!(kde(&files, from_ref(&schemes)).unwrap().selection, [128, 0, 128]);

    // What the user has set counts more than the system.
    fs::write(&own, OPENSUSE).unwrap();
    assert_eq!(kde(&files, from_ref(&schemes)).unwrap().selection, [61, 174, 233]);
    fs::write(&own, "[General]\nColorScheme=../../etc/passwd\n").unwrap();
    assert_eq!(kde(&files, &[schemes]), None, "only names, not paths");
}

#[test]
fn incomplete_or_broken_schemes_are_not_used_halfway() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("kdeglobals");
    assert_eq!(kde(&[file.clone(), PathBuf::from("/nonexistent")], &[]), None);
    for text in [
        "",
        "[Colors:Window]\nBackgroundNormal=1,2,3\n",
        &OPENSUSE.replace("35,38,39", "35,38"),
        &OPENSUSE.replace("35,38,39", "35,38,390"),
        &OPENSUSE.replace("35,38,39", "dark"),
    ] {
        fs::write(&file, text).unwrap();
        assert_eq!(kde(from_ref(&file), &[]), None, "{text}");
    }
    fs::write(&file, OPENSUSE.replace("35,38,39", "35, 38, 39, 255")).unwrap();
    assert!(kde(&[file], &[]).is_some(), "with spaces and opacity");
}
