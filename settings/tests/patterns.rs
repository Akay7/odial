//! The classes of a program, and what the configuration has of them.

use std::sync::mpsc::channel;
use std::time::{Duration, Instant};

use odial_settings::applications::{Application, in_time, merged, recognise};

fn application(name: &str, classes: &[&str]) -> Application {
    let classes = classes.iter().map(|class| class.to_string()).collect();
    Application { name: name.into(), classes }
}

#[test]
fn patterns_are_recognised_like_odial_does() {
    let programs = [
        application("OSS Code", &["code-oss"]),
        application("Visual Studio Code", &["Code"]),
        application("Kate", &["org.kde.kate"]),
    ];
    let name = |patterns: &[&str]| {
        let patterns: Vec<_> = patterns.iter().map(|text| text.to_string()).collect();
        recognise(&programs, &patterns).map(|program| program.name.clone())
    };
    assert_eq!(name(&["code"]).as_deref(), Some("Visual Studio Code"), "the exact one first");
    assert_eq!(name(&["KATE"]).as_deref(), Some("Kate"), "a part of the class is enough");
    assert_eq!(name(&["krita", "code-oss"]).as_deref(), Some("OSS Code"));
    assert_eq!(name(&["krita"]), None);
    assert_eq!(name(&["=code"]).as_deref(), Some("Visual Studio Code"));
    assert_eq!(name(&["=kate"]), None, "it is only a part");
    assert_eq!(name(&[]), None);
}

/// odial looks for a pattern inside of the class, so "blender" is enough for "blender-5.1".
/// Without the version, the menu also fits the next one.
#[test]
fn only_the_patterns_that_are_needed_are_saved() {
    let patterns = |classes: &[&str]| application("", classes).patterns();
    assert_eq!(patterns(&["Blender", "blender-5.1", "blender-5.2"]), ["Blender"]);
    assert_eq!(patterns(&["org.mozilla.firefox", "firefox"]), ["firefox"]);
    assert_eq!(patterns(&["MuseScore4", "mscore"]), ["MuseScore4", "mscore"]);
    assert_eq!(patterns(&["kate", "Kate"]), ["kate"]);
    // One that says the whole name replaces no other.
    assert_eq!(patterns(&["=Code", "=Some.Code", "=code"]), ["=Code", "=Some.Code"]);
    assert_eq!(patterns(&["=gimp", "gimp", "=Some.Gimp"]), ["gimp"]);
}

#[test]
fn whole_names_are_recognised_too() {
    let programs = [application("Chat", &["=Teams"]), application("Games", &["=steam", "=Id"])];
    let name = |pattern: &str| {
        recognise(&programs, &[pattern.into()]).map(|program| program.name.as_str())
    };
    assert_eq!(name("=Steam"), Some("Games"));
    assert_eq!(name("=id"), Some("Games"));
    assert_eq!(name("team"), Some("Chat"), "of an earlier file");
    assert_eq!(name("="), None);
}

#[test]
fn versions_and_packages_of_a_program_are_one() {
    let found = merged(vec![
        application("Notes", &["electron"]),
        application("Blender 5.2", &["blender-5.2", "Blender"]),
        application("Firefox", &["firefox"]),
        application("Chat", &["electron"]),
        application("Blender 5.1", &["blender-5.1", "blender"]),
        application("Firefox", &["org.mozilla.firefox"]),
    ]);
    let expected = [
        application("Blender", &["blender-5.1", "blender", "blender-5.2"]),
        application("Chat", &["electron"]),
        application("Firefox", &["firefox", "org.mozilla.firefox"]),
        application("Notes", &["electron"]),
    ];
    assert_eq!(found, expected);
}

#[test]
fn the_window_only_waits_for_the_programs_until_its_deadline() {
    let programs = || vec![application("Kate", &["kate"])];
    let (found, receiver) = channel();
    found.send(programs()).unwrap();
    // Also if the deadline is over, because they are there.
    assert_eq!(in_time(receiver, Instant::now()).ok(), Some(programs()));

    let (found, receiver) = channel();
    let start = Instant::now();
    let later = in_time(receiver, start + Duration::from_millis(50)).expect_err("nothing is there");
    assert!(start.elapsed() >= Duration::from_millis(50));
    found.send(programs()).unwrap();
    assert_eq!(later.recv(), Ok(programs()), "they can still come");

    let (found, receiver) = channel();
    drop(found);
    let start = Instant::now();
    assert_eq!(in_time(receiver, start + Duration::from_secs(60)).ok(), Some(Vec::new()));
    assert!(start.elapsed() < Duration::from_secs(30), "nobody looks for them");
}
