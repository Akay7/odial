//! What the dial offers at first in common programs.
//!
//! Every shortcut is a default of the program, taken from its own files or source, for Linux and
//! for Windows. Only what redoes can be another one there. Letters and digits are only used with
//! Ctrl, so that they do not end up in a text. For plus and minus, the number pad is preferred
//! where the program accepts it: it is the same on every keyboard.

use odial::config::{Aim, fits};

use crate::applications::bare;
use crate::document::{Function, Wheel};
use crate::presets::{self, UNDO, shortcuts};

/// Empty if the program is not known. The classes are those that its windows may have.
pub fn for_program(classes: &[String]) -> Vec<Function> {
    let classes: Vec<_> = classes.iter().map(|class| bare(class).to_lowercase()).collect();
    let is_meant =
        |names: &[&str]| names.iter().any(|name| classes.iter().any(|class| fits(name, class, "")));
    let known = all().into_iter().find(|(names, _)| is_meant(names));
    known.map(|(_, functions)| functions).unwrap_or_default()
}

/// Patterns for the window classes, as in the configuration but in lower case, and the functions.
fn all() -> Vec<(&'static [&'static str], Vec<Function>)> {
    let ready_made = presets::all();
    let common = |title: &str| {
        let function = ready_made.iter().find(|function| function.title == title);
        function.expect("it is in the list").clone()
    };
    let scroll = || common("Scroll");
    let volume = || common("Volume");
    let tabs = || common("Switch tab");
    // As usual on the system. On Windows, Shotcut (`mainwindow.cpp`) and Audacity 3
    // (`EditMenus.cpp`) know no other one, and FreeCAD takes the first one that Qt has for it.
    // LibreOffice, Inkscape and MuseScore know both.
    let undo = || common("Undo and redo");
    let turn = shortcuts;
    // The same on every system.
    let own_undo = |redo: &[&str]| turn("Undo and redo", "edit-undo", redo, UNDO);
    let shift_undo = || own_undo(&["LEFTCTRL", "LEFTSHIFT", "Z"]);
    let slowly = |function| Function { threshold: Some(90.0), ..function };
    let frames = || turn("Frame by frame", "media-seek-forward", &["RIGHT"], &["LEFT"]);
    let zoom = |right: &[&str], left: &[&str]| turn("Zoom", "zoom-in", right, left);
    let pad_zoom = || zoom(&["KPPLUS"], &["KPMINUS"]);
    let ctrl_pad_zoom = || zoom(&["LEFTCTRL", "KPPLUS"], &["LEFTCTRL", "KPMINUS"]);
    let office_zoom =
        || zoom(&["LEFTCTRL", "LEFTSHIFT", "PAGEUP"], &["LEFTCTRL", "LEFTSHIFT", "PAGEDOWN"]);
    let brush = || turn("Brush size", "draw-brush", &["RIGHTBRACE"], &["LEFTBRACE"]);
    let speed = |right: &str, left: &str| turn("Speed", "speedometer", &[right], &[left]);
    let audacity = |undo| {
        vec![
            turn("Move cursor", "media-seek-forward", &["RIGHT"], &["LEFT"]),
            // The only keys that both 3.x and 4.x have, apart from 4.0.1, which ignores them.
            zoom(&["LEFTCTRL", "1"], &["LEFTCTRL", "3"]),
            turn("Tracks", "view-media-track", &["DOWN"], &["UP"]),
            undo,
        ]
    };
    // Not the one of the desktop, which "Volume" changes.
    let player_volume =
        |right: &[&str], left: &[&str]| turn("Player volume", "player-volume", right, left);

    vec![
        (
            // Whole names where others begin like that: a game, and websites as programs.
            &[
                "firefox",
                "google-chrome",
                "=chrome",
                "=com.google.chrome",
                "=chromium",
                "chromium-browser",
                "=chromium_chromium",
                "=org.chromium.chromium",
                "microsoft-edge",
                "=com.microsoft.edge",
                "=msedge",
            ],
            vec![scroll(), tabs(), ctrl_pad_zoom(), volume()],
        ),
        (
            &["thunderbird"],
            vec![
                scroll(),
                // F and B do it too, but would end up in a mail that is being written. Every
                // message that is shown becomes a read one, so this takes a larger turn.
                slowly(turn("Messages", "mail-read", &["DOWN"], &["UP"])),
                tabs(),
                ctrl_pad_zoom(),
            ],
        ),
        (
            &["libreoffice-writer", "libreoffice.writer"],
            vec![
                scroll(),
                office_zoom(),
                undo(),
                turn(
                    "Font size",
                    "format-font-size-more",
                    &["LEFTCTRL", "RIGHTBRACE"],
                    &["LEFTCTRL", "LEFTBRACE"],
                ),
            ],
        ),
        (
            &["libreoffice-calc", "libreoffice.calc"],
            vec![
                scroll(),
                Function { title: "Switch sheet".into(), ..tabs() },
                office_zoom(),
                undo(),
            ],
        ),
        (
            &["libreoffice-impress", "libreoffice.impress"],
            vec![
                turn("Change slide", "view-presentation", &["PAGEDOWN"], &["PAGEUP"]),
                office_zoom(),
                undo(),
            ],
        ),
        (&["shotcut"], vec![frames(), pad_zoom(), undo(), volume()]),
        (
            &["blender"],
            vec![
                frames(),
                turn("Keyframes", "keyframe-next", &["DOWN"], &["UP"]),
                pad_zoom(),
                // `blender_default.py`
                shift_undo(),
                brush(),
                // `ACCENT_GRAVE` opens it at the cursor. Blender shows what is chosen, and the
                // dial would cover it.
                Function {
                    title: "View".into(),
                    icon: presets::action_icon("view-visible"),
                    wheel: Some(Wheel {
                        hold: "KEY_GRAVE".into(),
                        aim: Some(Aim::Mouse),
                        reach: None,
                        back: Some(true),
                    }),
                    show: Some(false),
                    ..Default::default()
                },
            ],
        ),
        (
            &["kdenlive"],
            vec![
                frames(),
                turn("Cuts", "media-skip-forward", &["LEFTALT", "RIGHT"], &["LEFTALT", "LEFT"]),
                // Without Ctrl, plus and minus select clips.
                ctrl_pad_zoom(),
                // `kstandardshortcut.cpp` in KConfig
                shift_undo(),
            ],
        ),
        (
            &["gimp"],
            vec![
                brush(),
                pad_zoom(),
                // `edit-actions.c`
                own_undo(&["LEFTCTRL", "Y"]),
                turn("Layers", "object-order-raise", &["PAGEUP"], &["PAGEDOWN"]),
            ],
        ),
        (
            &["krita"],
            vec![
                brush(),
                ctrl_pad_zoom(),
                turn(
                    "Rotate canvas",
                    "transform-rotate",
                    &["LEFTCTRL", "RIGHTBRACE"],
                    &["LEFTCTRL", "LEFTBRACE"],
                ),
                // `kritamenu.action`
                shift_undo(),
            ],
        ),
        (
            &["inkscape"],
            vec![
                pad_zoom(),
                turn("Rotate", "transform-rotate", &["RIGHTBRACE"], &["LEFTBRACE"]),
                turn("Scale", "transform-scale", &["DOT"], &["COMMA"]),
                turn("Stacking order", "object-order-raise", &["PAGEUP"], &["PAGEDOWN"]),
                undo(),
            ],
        ),
        (
            &["freecad"],
            vec![
                ctrl_pad_zoom(),
                // A step is a quarter of a turn there.
                slowly(turn(
                    "Rotate view",
                    "transform-rotate",
                    &["LEFTSHIFT", "RIGHT"],
                    &["LEFTSHIFT", "LEFT"],
                )),
                undo(),
            ],
        ),
        // Version 4 on Windows (`shortcuts.json`). The others are called "Audacity".
        (&["audacity4"], audacity(shift_undo())),
        (&["audacity"], audacity(undo())),
        (
            &["musescore", "mscore"],
            vec![
                turn("Notes", "music-note-16th", &["RIGHT"], &["LEFT"]),
                turn("Measures", "go-next", &["LEFTCTRL", "RIGHT"], &["LEFTCTRL", "LEFT"]),
                turn("Pitch", "go-up", &["UP"], &["DOWN"]),
                ctrl_pad_zoom(),
                undo(),
            ],
        ),
        (
            &["vlc"],
            vec![
                turn("Seek", "media-seek-forward", &["LEFTALT", "RIGHT"], &["LEFTALT", "LEFT"]),
                player_volume(&["LEFTCTRL", "UP"], &["LEFTCTRL", "DOWN"]),
                speed("KPPLUS", "KPMINUS"),
            ],
        ),
        (
            &["mpv"],
            vec![
                turn("Seek", "media-seek-forward", &["RIGHT"], &["LEFT"]),
                turn("Frame by frame", "media-skip-forward", &["DOT"], &["COMMA"]),
                player_volume(&["KPASTERISK"], &["KPSLASH"]),
                speed("RIGHTBRACE", "LEFTBRACE"),
            ],
        ),
        (
            &["okular"],
            vec![
                scroll(),
                turn("Page up and down", "go-next-view-page", &["PAGEDOWN"], &["PAGEUP"]),
                ctrl_pad_zoom(),
                tabs(),
            ],
        ),
        (
            &["vscode", "visualstudio.code", "codium", "code-oss", "=code", "=code_code"],
            vec![
                scroll(),
                tabs(),
                ctrl_pad_zoom(),
                // No undo: in the terminal there, Ctrl + Z stops the running program.
                turn("Problems", "tools-report-bug", &["F8"], &["LEFTSHIFT", "F8"]),
            ],
        ),
    ]
}
