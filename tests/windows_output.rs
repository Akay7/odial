//! Keys, mouse buttons and scrolling on Windows. No test sends any: what would be sent goes to
//! the test instead.

#![cfg(target_os = "windows")]

#[path = "shared/listener.rs"]
mod listener;

use std::cell::RefCell;
use std::collections::HashMap;
use std::io::{self, Write};
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use odial::config::{Action, Config, Key, Modifier};
use odial::dial::Grip;
use odial::windows::gamepad::Controls;
use odial::windows::keys::{self, code, from_code, shortcut};
use odial::windows::output::{MARK, Output};
use odial::windows::wheel::{Area, Desk, Grips, View};
use windows::Win32::System::LibraryLoader::{
    GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyboardLayoutList, HKL, INPUT, INPUT_KEYBOARD, INPUT_MOUSE, KEYEVENTF_EXTENDEDKEY,
    KEYEVENTF_KEYUP, KEYEVENTF_SCANCODE, MAPVK_VSC_TO_VK_EX, MOUSEEVENTF_LEFTDOWN,
    MOUSEEVENTF_LEFTUP, MOUSEEVENTF_MIDDLEDOWN, MOUSEEVENTF_MIDDLEUP, MOUSEEVENTF_MOVE,
    MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP, MOUSEEVENTF_WHEEL, MOUSEEVENTF_XDOWN,
    MOUSEEVENTF_XUP, MapVirtualKeyExW, VIRTUAL_KEY, VK_DECIMAL, VK_DELETE, VK_LBUTTON, VK_LMENU,
    VK_MBUTTON, VK_NUMPAD6, VK_RBUTTON, VK_RCONTROL, VK_RIGHT, VK_TAB, VK_VOLUME_UP, VK_XBUTTON1,
    VK_XBUTTON2,
};
use windows::core::{PCWSTR, s, w};

/// An event for Windows, in a form that can be compared.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Event {
    /// By its scan code
    Place { code: u16, is_extended: bool, is_down: bool },
    /// By its virtual key, with its scan code
    Function { key: u16, code: u16, is_extended: bool, is_down: bool },
    /// Flags and data
    Mouse(u32, i32),
}

/// Also checks that it has the mark.
fn event(input: &INPUT) -> Event {
    if input.r#type == INPUT_KEYBOARD {
        // SAFETY: the type says that it is this one.
        let key = unsafe { input.Anonymous.ki };
        assert_eq!((key.dwExtraInfo, key.time), (MARK, 0));
        let is_extended = key.dwFlags.contains(KEYEVENTF_EXTENDEDKEY);
        let is_down = !key.dwFlags.contains(KEYEVENTF_KEYUP);
        if key.dwFlags.contains(KEYEVENTF_SCANCODE) {
            assert_eq!(key.wVk.0, 0);
            Event::Place { code: key.wScan, is_extended, is_down }
        } else {
            Event::Function { key: key.wVk.0, code: key.wScan, is_extended, is_down }
        }
    } else {
        assert_eq!(input.r#type, INPUT_MOUSE);
        // SAFETY: the type says that it is this one.
        let mouse = unsafe { input.Anonymous.mi };
        assert_eq!((mouse.dwExtraInfo, mouse.time, mouse.dx, mouse.dy), (MARK, 0, 0, 0));
        Event::Mouse(mouse.dwFlags.0, mouse.mouseData as i32)
    }
}

fn events(inputs: &[INPUT]) -> Vec<Event> {
    inputs.iter().map(event).collect()
}

/// What pressing and releasing the keys sends.
fn sent(keys: &[Key]) -> Vec<Event> {
    let shortcut = shortcut(keys).expect("a key without a match");
    events(&[shortcut.presses, shortcut.releases].concat())
}

fn place(code: u16, is_extended: bool, is_down: bool) -> Event {
    Event::Place { code, is_extended, is_down }
}

/// All keys and buttons that a configuration can name.
fn all_keys() -> impl Iterator<Item = Key> {
    let is_allowed =
        |key: &Key| key.name().starts_with("KEY_") || (0x110..=0x117).contains(&key.code());
    (1..=0x2ff).filter_map(Key::from_code).filter(is_allowed)
}

// The events of a shortcut

#[test]
fn combinations_are_released_in_reverse() {
    let (ctrl, z) = (0x1d, 0x2c);
    let expected = [
        place(ctrl, false, true),
        place(z, false, true),
        place(z, false, false),
        place(ctrl, false, false),
    ];
    assert_eq!(sent(&[Key::KEY_LEFTCTRL, Key::KEY_Z]), expected);
}

/// Otherwise they are digits while Num Lock is on, and Shift is lost.
#[test]
fn arrows_and_others_are_told_from_the_number_pad() {
    let expected = [
        place(0x2a, false, true),
        place(0x4d, true, true),
        place(0x4d, true, false),
        place(0x2a, false, false),
    ];
    assert_eq!(sent(&[Key::KEY_LEFTSHIFT, Key::KEY_RIGHT]), expected);
    assert_eq!(sent(&[Key::KEY_KP6])[0], place(0x4d, false, true));
    for (key, code) in
        [(Key::KEY_RIGHTALT, 0x38), (Key::KEY_KPENTER, 0x1c), (Key::KEY_LEFTMETA, 0x5b)]
    {
        assert_eq!(sent(&[key]), [place(code, true, true), place(code, true, false)], "{key:?}");
    }
}

#[test]
fn media_keys_are_sent_by_their_function() {
    let function =
        |key, code, is_extended, is_down| Event::Function { key, code, is_extended, is_down };
    let up = [function(0xaf, 0x30, true, true), function(0xaf, 0x30, true, false)];
    assert_eq!(sent(&[Key::KEY_VOLUMEUP]), up);
    assert_eq!(sent(&[Key::KEY_PLAYPAUSE])[0], function(0xb3, 0x22, true, true));
    assert_eq!(sent(&[Key::KEY_PAUSE])[0], function(0x13, 0x45, false, true));
}

#[test]
fn mouse_buttons_are_clicked() {
    let click = |down: u32, up: u32, data| [Event::Mouse(down, data), Event::Mouse(up, data)];
    let (left_down, left_up) = (MOUSEEVENTF_LEFTDOWN.0, MOUSEEVENTF_LEFTUP.0);
    let (right_down, right_up) = (MOUSEEVENTF_RIGHTDOWN.0, MOUSEEVENTF_RIGHTUP.0);
    let (x_down, x_up) = (MOUSEEVENTF_XDOWN.0, MOUSEEVENTF_XUP.0);
    for (key, expected) in [
        (Key::BTN_LEFT, click(left_down, left_up, 0)),
        (Key::BTN_RIGHT, click(right_down, right_up, 0)),
        (Key::BTN_SIDE, click(x_down, x_up, 1)),
        (Key::BTN_BACK, click(x_down, x_up, 1)),
        (Key::BTN_EXTRA, click(x_down, x_up, 2)),
        (Key::BTN_FORWARD, click(x_down, x_up, 2)),
    ] {
        assert_eq!(sent(&[key]), expected, "{key:?}");
    }
    let expected = [
        place(0x1d, false, true),
        Event::Mouse(MOUSEEVENTF_MIDDLEDOWN.0, 0),
        Event::Mouse(MOUSEEVENTF_MIDDLEUP.0, 0),
        place(0x1d, false, false),
    ];
    assert_eq!(sent(&[Key::KEY_LEFTCTRL, Key::BTN_MIDDLE]), expected);
}

#[test]
fn brightness_keys_are_steps_and_no_keys() {
    let shortcut = |keys: &[Key]| {
        let shortcut = shortcut(keys).unwrap();
        (shortcut.presses.len(), shortcut.releases.len(), shortcut.brightness)
    };
    assert_eq!(shortcut(&[Key::KEY_BRIGHTNESSUP]), (0, 0, 1));
    assert_eq!(shortcut(&[Key::KEY_BRIGHTNESSDOWN]), (0, 0, -1));
    // Win or Alt alone would open a menu.
    for other in [Key::KEY_LEFTMETA, Key::KEY_LEFTALT, Key::KEY_LEFTSHIFT] {
        assert_eq!(shortcut(&[other, Key::KEY_BRIGHTNESSUP]), (0, 0, 1), "{other:?}");
    }
    let both = [Key::KEY_LEFTMETA, Key::KEY_BRIGHTNESSUP, Key::KEY_BRIGHTNESSDOWN];
    assert_eq!(shortcut(&both), (0, 0, 0));
}

#[test]
fn a_key_without_a_match_keeps_the_others_from_being_sent() {
    for key in [Key::KEY_FN, Key::KEY_MICMUTE, Key::BTN_TASK] {
        assert!(!keys::has_match(key), "{key:?}");
        assert!(shortcut(&[Key::KEY_LEFTCTRL, key]).is_none());
        assert!(shortcut(&[key, Key::KEY_BRIGHTNESSUP]).is_none());
    }
    assert!(keys::has_match(Key::KEY_BRIGHTNESSUP) && keys::has_match(Key::BTN_BACK));
}

// The table

#[test]
fn a_scan_code_leads_back_to_its_key() {
    let mut keys = HashMap::new();
    for key in all_keys() {
        if let Some(code) = code(key) {
            keys.entry(code).or_insert_with(Vec::new).push(key);
        }
    }
    assert!(keys.len() > 120, "{}", keys.len());
    for (code, keys) in &keys {
        assert!(keys.contains(&from_code(*code).unwrap()), "{code:#x}: {keys:?}");
    }
    // All others are the only one with their code.
    let mut shared: Vec<_> = keys.into_iter().filter(|(_, keys)| keys.len() > 1).collect();
    shared.sort_by_key(|(code, _)| *code);
    let expected = [
        (0x45, vec![Key::KEY_NUMLOCK, Key::KEY_PAUSE]),
        (0xe032, vec![Key::KEY_WWW, Key::KEY_HOMEPAGE]),
        (0xe06b, vec![Key::KEY_FILE, Key::KEY_COMPUTER]),
    ];
    assert_eq!(shared, expected);
}

#[test]
fn a_scan_code_has_the_form_of_the_settings_window() {
    for (code, key) in [
        (0x01, Key::KEY_ESC),
        (0x45, Key::KEY_NUMLOCK),
        (0x4d, Key::KEY_KP6),
        (0xe04d, Key::KEY_RIGHT),
        (0xe05f, Key::KEY_SLEEP),
        (0xe030, Key::KEY_VOLUMEUP),
        (0xe032, Key::KEY_HOMEPAGE),
        (0xe06b, Key::KEY_COMPUTER),
    ] {
        assert_eq!(from_code(code), Some(key), "{code:#x}");
    }
    for code in [0, 0x54, 0x80, 0x14d, 0xe000, 0xe001, 0xffff] {
        assert_eq!(from_code(code), None, "{code:#x}");
    }
}

/// A keyboard layout of Windows, read from its file. `LoadKeyboardLayoutW` would do it too, but
/// adds the layout to those that the user can choose from.
struct Layout(*const Tables);

/// `KBDTABLES` from kbd.h, as far as it is needed.
#[repr(C)]
struct Tables {
    modifiers: *const (),
    characters: *const Characters,
    unused: [*const (); 4],
    keys: *const u16,
    count: u8,
    extended: *const Extended,
}

/// `VK_TO_WCHAR_TABLE`: keys with the same number of characters. The last one is empty.
#[repr(C)]
struct Characters {
    first: *const u8,
    count: u8,
    size: u8,
}

/// `VSC_VK`. The last one has the code 0.
#[repr(C)]
struct Extended {
    code: u8,
    key: u16,
}

impl Layout {
    fn load(file: PCWSTR) -> Self {
        // SAFETY: a layout has this function, which only returns a table that never changes. It
        // stays loaded until the test ends.
        unsafe {
            let library = LoadLibraryExW(file, None, LOAD_LIBRARY_SEARCH_SYSTEM32).unwrap();
            let function = GetProcAddress(library, s!("KbdLayerDescriptor")).unwrap();
            let function: unsafe extern "system" fn() -> *const Tables =
                std::mem::transmute(function);
            Self(function())
        }
    }

    /// The virtual key for a scan code.
    fn key(&self, code: u16) -> Option<u8> {
        // SAFETY: the tables are as kbd.h describes them.
        unsafe {
            let tables = &*self.0;
            let key = if code >> 8 == 0xe0 {
                let mut entry = tables.extended;
                while (*entry).code != 0 && u16::from((*entry).code) != code & 0xff {
                    entry = entry.add(1);
                }
                (*entry).key
            } else if code < tables.count.into() {
                *tables.keys.add(code.into())
            } else {
                0
            };
            // The upper byte has flags.
            Some(key as u8).filter(|key| ![0, 0xff].contains(key))
        }
    }

    /// What the key writes without modifiers.
    fn character(&self, key: u8) -> Option<char> {
        // SAFETY: as above.
        unsafe {
            let mut table = (*self.0).characters;
            while !(*table).first.is_null() {
                let mut entry = (*table).first;
                while *entry != 0 {
                    if *entry == key {
                        let character = entry.add(2).cast::<u16>().read_unaligned();
                        return char::from_u32(character.into());
                    }
                    entry = entry.add((*table).size.into());
                }
                table = table.add(1);
            }
        }
        None
    }
}

#[test]
fn the_us_layout_means_the_same_by_the_scan_codes() {
    let layout = Layout::load(w!("kbdus.dll"));
    let mut checked = 0;
    for key in all_keys() {
        let Some(code) = code(key) else { continue };
        let name = key.name().strip_prefix("KEY_").unwrap();
        let expected = match name {
            "ESC" => 0x1b,
            "MINUS" => 0xbd,
            "EQUAL" => 0xbb,
            "BACKSPACE" => 0x08,
            "TAB" => 0x09,
            "LEFTBRACE" => 0xdb,
            "RIGHTBRACE" => 0xdd,
            "ENTER" | "KPENTER" => 0x0d,
            "LEFTCTRL" => 0xa2,
            "RIGHTCTRL" => 0xa3,
            "SEMICOLON" => 0xba,
            "APOSTROPHE" => 0xde,
            "GRAVE" => 0xc0,
            "LEFTSHIFT" => 0xa0,
            "RIGHTSHIFT" => 0xa1,
            "BACKSLASH" => 0xdc,
            "COMMA" => 0xbc,
            "DOT" => 0xbe,
            "SLASH" => 0xbf,
            "102ND" => 0xe2,
            "LEFTALT" => 0xa4,
            "RIGHTALT" => 0xa5,
            "SPACE" => 0x20,
            "CAPSLOCK" => 0x14,
            // Pause has the same code, but only after another one.
            "NUMLOCK" | "PAUSE" => 0x90,
            "SCROLLLOCK" => 0x91,
            "SYSRQ" => 0x2c,
            "LEFTMETA" => 0x5b,
            "RIGHTMETA" => 0x5c,
            "COMPOSE" => 0x5d,
            // Num Lock turns them into digits.
            "HOME" | "KP7" => 0x24,
            "UP" | "KP8" => 0x26,
            "PAGEUP" | "KP9" => 0x21,
            "LEFT" | "KP4" => 0x25,
            "KP5" => 0x0c,
            "RIGHT" | "KP6" => 0x27,
            "END" | "KP1" => 0x23,
            "DOWN" | "KP2" => 0x28,
            "PAGEDOWN" | "KP3" => 0x22,
            "INSERT" | "KP0" => 0x2d,
            "DELETE" | "KPDOT" => 0x2e,
            "KPASTERISK" => 0x6a,
            "KPMINUS" => 0x6d,
            "KPPLUS" => 0x6b,
            "KPSLASH" => 0x6f,
            "MUTE" => 0xad,
            "VOLUMEDOWN" => 0xae,
            "VOLUMEUP" => 0xaf,
            "NEXTSONG" => 0xb0,
            "PREVIOUSSONG" => 0xb1,
            "STOPCD" => 0xb2,
            "PLAYPAUSE" => 0xb3,
            "MAIL" => 0xb4,
            "MEDIA" => 0xb5,
            "COMPUTER" | "FILE" => 0xb6,
            "CALC" => 0xb7,
            "BACK" => 0xa6,
            "FORWARD" => 0xa7,
            "REFRESH" => 0xa8,
            "STOP" => 0xa9,
            "SEARCH" => 0xaa,
            "BOOKMARKS" => 0xab,
            "HOMEPAGE" | "WWW" => 0xac,
            "SLEEP" => 0x5f,
            "HELP" => 0x2f,
            // Keyboards of other countries, see below.
            "RO" | "HENKAN" | "KATAKANAHIRAGANA" | "MUHENKAN" | "KPCOMMA" | "HANGEUL" | "HANJA"
            | "YEN" => continue,
            _ => match name.strip_prefix('F').and_then(|number| number.parse::<u8>().ok()) {
                Some(number) => 0x6f + number,
                // A letter or a digit
                None if name.len() == 1 => name.as_bytes()[0],
                None => panic!("{name} is not expected"),
            },
        };
        assert_eq!(layout.key(code), Some(expected), "{name}, {code:#x}");
        // What is sent as a function is the same one.
        if let Event::Function { key, .. } = sent(&[key])[0]
            && name != "PAUSE"
        {
            assert_eq!(key, u16::from(expected), "{name}");
        }
        checked += 1;
    }
    assert!(checked > 120, "{checked}");
}

#[test]
fn keys_of_other_countries_mean_something_there() {
    for (file, keys) in [
        (
            w!("kbd106.dll"),
            &[
                (Key::KEY_RO, 0xe2),
                (Key::KEY_YEN, 0xdc),
                (Key::KEY_HENKAN, 0x1c),
                (Key::KEY_MUHENKAN, 0x1d),
                (Key::KEY_KATAKANAHIRAGANA, 0xf2),
            ][..],
        ),
        (w!("kbdbr.dll"), &[(Key::KEY_RO, 0xc1), (Key::KEY_KPCOMMA, 0xc2)]),
    ] {
        let layout = Layout::load(file);
        for (key, expected) in keys {
            assert_eq!(layout.key(code(*key).unwrap()), Some(*expected), "{key:?}");
        }
    }
    // No layout has anything for these.
    for key in [Key::KEY_KATAKANA, Key::KEY_HIRAGANA, Key::KEY_KPEQUAL, Key::KEY_ZENKAKUHANKAKU] {
        assert!(!keys::has_match(key), "{key:?}");
    }
}

#[test]
fn a_german_keyboard_writes_its_own_letters() {
    let (german, us) = (Layout::load(w!("kbdgr.dll")), Layout::load(w!("kbdus.dll")));
    let written = |layout: &Layout, key| layout.character(layout.key(code(key)?)?);
    assert_eq!(written(&us, Key::KEY_LEFTBRACE), Some('['));
    assert_eq!(written(&german, Key::KEY_LEFTBRACE), Some('ü'));
    assert_eq!(written(&german, Key::KEY_Y), Some('z'));
}

// What `Output` does with it

type Seen = Rc<RefCell<Vec<Vec<Event>>>>;

/// Collects what would be sent, and the steps of the brightness. The first `failures` calls fail.
/// The user holds no key.
fn output(failures: usize) -> (Output, Seen, Rc<RefCell<Vec<i32>>>) {
    output_while(failures, None)
}

fn output_while(failures: usize, held: Option<Modifier>) -> (Output, Seen, Rc<RefCell<Vec<i32>>>) {
    let (seen, steps) = (Seen::default(), Rc::<RefCell<Vec<i32>>>::default());
    let (all, all_steps) = (seen.clone(), steps.clone());
    let send = move |inputs: &[INPUT]| {
        all.borrow_mut().push(events(inputs));
        if all.borrow().len() <= failures {
            Err(io::ErrorKind::PermissionDenied.into())
        } else {
            Ok(())
        }
    };
    let change_brightness = move |steps| all_steps.borrow_mut().push(steps);
    let is_held = move |modifier| held == Some(modifier);
    let grips = Grips::new(TestDesk::default());
    (Output::with(send, change_brightness, is_held, grips), seen, steps)
}

/// Releasing Ctrl for the shortcut would also end the Ctrl that the user holds.
#[test]
fn a_shortcut_leaves_a_held_key_as_it_is() {
    use Key as K;
    let (ctrl, shift, z) = (0x1d, 0x2a, 0x2c);
    let tap = |code| vec![place(code, false, true), place(code, false, false)];
    let around = |code, inner: Vec<Event>| {
        [vec![place(code, false, true)], inner, vec![place(code, false, false)]].concat()
    };
    for (keys, held, expected) in [
        (vec![K::KEY_LEFTCTRL, K::KEY_Z], None, around(ctrl, tap(z))),
        (vec![K::KEY_LEFTCTRL, K::KEY_Z], Some(Modifier::Ctrl), tap(z)),
        // It may be held on the other side.
        (vec![K::KEY_RIGHTCTRL, K::KEY_Z], Some(Modifier::Ctrl), tap(z)),
        (vec![K::KEY_LEFTCTRL, K::KEY_Z], Some(Modifier::Shift), around(ctrl, tap(z))),
        (
            vec![K::KEY_LEFTCTRL, K::KEY_LEFTSHIFT, K::KEY_Z],
            Some(Modifier::Ctrl),
            around(shift, tap(z)),
        ),
        (vec![K::KEY_LEFTALT, K::KEY_Z], Some(Modifier::Alt), tap(z)),
    ] {
        let (mut output, seen, _) = output_while(0, held);
        for _ in 0..3 {
            output.perform(&Action::Keys(keys.clone())).unwrap();
        }
        assert_eq!(*seen.borrow(), [&expected[..]; 3], "{keys:?} with {held:?}");
    }
}

#[test]
fn a_shortcut_that_is_held_already_sends_nothing() {
    let (mut output, seen, steps) = output_while(0, Some(Modifier::Shift));
    output.perform(&Action::Keys(vec![Key::KEY_LEFTSHIFT])).unwrap();
    assert!(seen.borrow().is_empty());
    // Everything else stays as it is.
    output.perform(&Action::Keys(vec![Key::KEY_LEFTSHIFT, Key::KEY_BRIGHTNESSUP])).unwrap();
    output.perform(&Action::Keys(vec![Key::KEY_LEFTSHIFT, Key::KEY_FN])).unwrap();
    assert_eq!((seen.borrow().len(), &steps.borrow()[..]), (0, &[1][..]));
    output.perform(&Action::Scroll(1)).unwrap();
    assert_eq!(*seen.borrow(), [[Event::Mouse(MOUSEEVENTF_WHEEL.0, 120)]]);
}

#[test]
fn all_events_of_an_action_are_sent_at_once() {
    let (mut output, seen, steps) = output(0);
    output.perform(&Action::Keys(vec![Key::KEY_A])).unwrap();
    output.perform(&Action::Scroll(-2)).unwrap();
    output.perform(&Action::Scroll(100)).unwrap();
    let wheel = |data| vec![Event::Mouse(MOUSEEVENTF_WHEEL.0, data)];
    let a = vec![place(0x1e, false, true), place(0x1e, false, false)];
    assert_eq!(*seen.borrow(), [a, wheel(-240), wheel(12_000)]);
    assert!(steps.borrow().is_empty());
}

#[test]
fn the_brightness_changes_without_a_key() {
    let (mut output, seen, steps) = output(0);
    output.perform(&Action::Keys(vec![Key::KEY_BRIGHTNESSUP])).unwrap();
    output.perform(&Action::Keys(vec![Key::KEY_BRIGHTNESSDOWN])).unwrap();
    output.perform(&Action::Keys(vec![Key::KEY_FN, Key::KEY_BRIGHTNESSDOWN])).unwrap();
    assert_eq!(*steps.borrow(), [1, -1]);
    assert!(seen.borrow().is_empty(), "{seen:?}");
}

#[test]
fn a_failure_is_logged_and_releases_the_keys() {
    let (mut output, seen, _) = output(2);
    let ctrl_a = Action::Keys(vec![Key::KEY_LEFTCTRL, Key::KEY_A]);
    let log = logged(|| output.perform(&ctrl_a).unwrap());
    assert!(log.contains("WARN"), "{log}");
    let released = vec![place(0x1e, false, false), place(0x1d, false, false)];
    assert_eq!(seen.borrow().len(), 2);
    assert_eq!(seen.borrow()[1], released);
    output.perform(&Action::Scroll(1)).unwrap();
    assert_eq!(seen.borrow().len(), 3, "it goes on");
}

#[derive(Clone, Default)]
struct Log(Arc<Mutex<Vec<u8>>>);

impl Write for Log {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().write(bytes)
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn logged(action: impl FnOnce()) -> String {
    let log = Log::default();
    let writer = log.clone();
    listener::keep_another();
    let subscriber =
        tracing_subscriber::fmt().with_ansi(false).with_writer(move || writer.clone()).finish();
    tracing::subscriber::with_default(subscriber, action);
    let bytes = log.0.lock().unwrap().clone();
    String::from_utf8(bytes).unwrap()
}

#[test]
fn a_key_without_a_match_is_named_once() {
    let config = |keys: &str| {
        let text = format!("[[default.function]]\ntitle = \"A\"\npress = {{ keys = [{keys}] }}");
        Config::parse(&text).unwrap()
    };
    let (mut output, seen, _) = output(0);
    let mut offer = |keys| logged(|| output.offer(&config(keys)).unwrap());
    assert_eq!(offer(r#""KEY_A", "KEY_BRIGHTNESSUP", "BTN_MIDDLE""#), "");
    let log = offer(r#""KEY_A", "KEY_FN", "KEY_MICMUTE", "KEY_FN""#);
    assert_eq!(log.matches("KEY_FN").count(), 1, "{log}");
    assert_eq!(log.matches("KEY_MICMUTE").count(), 1, "{log}");
    assert!(!log.contains("KEY_A "), "{log}");
    let log = offer(r#""KEY_FN", "BTN_TASK""#);
    assert!(log.contains("BTN_TASK") && !log.contains("KEY_FN"), "{log}");
    assert!(seen.borrow().is_empty());
}

// Radial menus. How they work is in `windows_wheel.rs`.

/// Says that Tab is down, and keeps what would be sent.
#[derive(Clone, Default)]
struct TestDesk(Arc<Mutex<Vec<Event>>>, Arc<Mutex<Option<&'static str>>>);

impl Desk for TestDesk {
    fn send(&self, inputs: &[INPUT]) -> io::Result<()> {
        let mut seen = self.0.lock().unwrap();
        for input in inputs {
            // SAFETY: the type says that it is this one.
            let is_movement = input.r#type == INPUT_MOUSE
                && unsafe { input.Anonymous.mi }.dwFlags.contains(MOUSEEVENTF_MOVE);
            seen.push(if is_movement { Event::Mouse(MOUSEEVENTF_MOVE.0, 0) } else { event(input) });
        }
        Ok(())
    }

    fn view(&self) -> View {
        let screens = Area { left: 0, top: 0, width: 1920, height: 1080 };
        View { screens, middle: (960.0, 540.0), scale: 1.0, cursor: Some((100, 100)) }
    }

    fn takes_input(&self) -> Option<bool> {
        Some(true)
    }

    fn is_down(&self, button: Key) -> bool {
        button == Key::KEY_TAB
    }

    fn has_driver(&self) -> bool {
        *self.1.lock().unwrap() != Some("no driver")
    }

    fn want_controller(&self, wanted: bool) {
        let mut controller = self.1.lock().unwrap();
        if *controller != Some("no driver") {
            *controller = wanted.then_some("wanted");
        }
    }

    fn has_controller(&self) -> bool {
        false
    }

    fn control(&self, _: Controls) {}
}

impl TestDesk {
    fn take(&self) -> Vec<Event> {
        std::mem::take(&mut *self.0.lock().unwrap())
    }
}

/// An output whose radial menus go to this desk.
fn output_with_desk() -> (Output, TestDesk) {
    let desk = TestDesk::default();
    (Output::with(|_| Ok(()), |_| (), |_| false, Grips::new(desk.clone())), desk)
}

/// A configuration with these wheels, each with its name.
fn wheels(all: &[(&str, &str)]) -> Config {
    let functions = all.iter().map(|(title, wheel)| {
        format!("[[default.function]]\ntitle = \"{title}\"\nwheel = {{ {wheel} }}\n")
    });
    Config::parse(&functions.collect::<String>()).unwrap()
}

#[test]
fn a_wheel_that_windows_cannot_use_is_named_once_with_the_reason() {
    let (mut output, desk) = output_with_desk();
    *desk.1.lock().unwrap() = Some("no driver");
    let config = wheels(&[
        ("Weapons", "hold = \"KEY_TAB\""),
        ("Items", "hold = \"BTN_TL\""),
        ("Gadgets", "hold = \"KEY_Q\", aim = \"left-stick\""),
        ("Lamp", "hold = \"KEY_BRIGHTNESSUP\""),
    ]);
    let log = logged(|| output.offer(&config).unwrap());
    let line = |title: &str| log.lines().find(|line| line.contains(title)).unwrap_or_default();
    for title in ["Items", "Gadgets"] {
        assert!(line(title).contains("does nothing, because it needs a controller"), "{log}");
        assert!(line(title).contains("ViGEmBus"), "{log}");
    }
    assert!(line("Lamp").contains("does nothing, because Windows cannot hold"), "{log}");
    assert!(!log.contains("Weapons"), "{log}");
    assert_eq!(logged(|| output.offer(&config).unwrap()), "");
    let more = wheels(&[("Items", "hold = \"BTN_TL\""), ("Maps", "hold = \"BTN_TR\"")]);
    let log = logged(|| output.offer(&more).unwrap());
    assert!(log.contains("Maps") && !log.contains("Items"), "{log}");
}

/// The settings window calls each new one the same.
#[test]
fn wheels_with_the_same_name_are_told_apart_by_their_app() {
    let (mut output, desk) = output_with_desk();
    *desk.1.lock().unwrap() = Some("no driver");
    let wheel = |which: &str, hold: &str| {
        format!("[[{which}.function]]\ntitle = \"Menu\"\nwheel = {{ hold = \"{hold}\" }}\n")
    };
    let text = [
        "[[app]]\nmatch = [\"Racer.exe\"]\n".into(),
        wheel("app", "BTN_TL"),
        "[[app]]\ntitle = [\"Farm\"]\n".into(),
        wheel("app", "BTN_TR"),
        "[[app]]\nmatch = [\"paint\"]\n".into(),
        wheel("app", "KEY_TAB"),
        wheel("default", "KEY_BRIGHTNESSUP"),
    ];
    let config = Config::parse(&text.concat()).unwrap();
    let log = logged(|| output.offer(&config).unwrap());
    assert_eq!(log.lines().count(), 3, "{log}");
    for (app, reason) in [
        ("`Menu` for `racer.exe` does nothing", "ViGEmBus"),
        ("`Menu` for `farm` does nothing", "ViGEmBus"),
        ("`Menu` for all other apps does nothing", "cannot hold"),
    ] {
        assert!(log.lines().any(|line| line.contains(app) && line.contains(reason)), "{log}");
    }
    assert_eq!(logged(|| output.offer(&config).unwrap()), "");
}

/// Whoever does not need one has none that other games see.
#[test]
fn there_is_a_controller_while_a_wheel_needs_it_and_the_user_is_there() {
    let (mut output, desk) = output_with_desk();
    let is_wanted = || desk.1.lock().unwrap().is_some();
    let (with, without) =
        (wheels(&[("A", "hold = \"BTN_TL\"")]), wheels(&[("A", "hold = \"KEY_Q\"")]));
    let log = logged(|| output.offer(&with).unwrap());
    assert!(is_wanted() && log.is_empty(), "{log}");
    output.withdraw().unwrap();
    assert!(!is_wanted());
    output.offer(&with).unwrap();
    output.offer(&without).unwrap();
    assert!(!is_wanted());
    let stick = wheels(&[("A", "hold = \"KEY_Q\", aim = \"left-stick\"")]);
    output.offer(&stick).unwrap();
    assert!(is_wanted());
}

#[tokio::test(start_paused = true)]
async fn a_wheel_holds_and_points() {
    let (mut output, desk) = output_with_desk();
    let wheel = wheels(&[("W", "hold = \"KEY_Q\"")]).default.functions[0].wheel.unwrap();
    output.grip(Grip::Open(wheel)).unwrap();
    assert_eq!(desk.take(), [place(0x10, false, true)]);
    output.grip(Grip::Point(90.0)).unwrap();
    assert_eq!(desk.take(), [Event::Mouse(MOUSEEVENTF_MOVE.0, 0); 2]);
    output.grip(Grip::Close).unwrap();
    assert_eq!(desk.take(), [place(0x10, false, false)]);
}

/// From a run that was killed. Later, a button that is down belongs to the user.
#[tokio::test(start_paused = true)]
async fn only_the_first_configuration_releases_what_is_still_down() {
    let (mut output, desk) = output_with_desk();
    let config = wheels(&[("A", "hold = \"KEY_Q\""), ("B", "hold = \"KEY_TAB\"")]);
    output.offer(&config).unwrap();
    assert_eq!(desk.take(), [place(0xf, false, false)]);
    output.offer(&config).unwrap();
    assert!(desk.take().is_empty());
}

#[tokio::test(start_paused = true)]
async fn the_mouse_does_not_come_back_after_the_user_has_left() {
    let (mut output, desk) = output_with_desk();
    let config = wheels(&[("W", "hold = \"KEY_Q\", aim = \"mouse\", back = true")]);
    output.grip(Grip::Open(config.default.functions[0].wheel.unwrap())).unwrap();
    output.grip(Grip::Point(90.0)).unwrap();
    tokio::time::sleep(Duration::from_millis(300)).await;
    output.grip(Grip::Close).unwrap();
    assert!(desk.take().contains(&Event::Mouse(MOUSEEVENTF_MOVE.0, 0)));
    output.withdraw().unwrap();
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert!(desk.take().is_empty());
}

#[test]
fn windows_has_a_name_for_each_button_that_can_be_held() {
    for (key, expected) in [
        (Key::KEY_TAB, vec![VK_TAB]),
        (Key::KEY_LEFTALT, vec![VK_LMENU]),
        (Key::KEY_RIGHTCTRL, vec![VK_RCONTROL]),
        (Key::KEY_RIGHT, vec![VK_RIGHT]),
        (Key::KEY_KP6, vec![VK_RIGHT, VK_NUMPAD6]),
        (Key::KEY_KPDOT, vec![VK_DELETE, VK_DECIMAL]),
        (Key::KEY_VOLUMEUP, vec![VK_VOLUME_UP]),
        (Key::BTN_LEFT, vec![VK_LBUTTON]),
        (Key::BTN_RIGHT, vec![VK_RBUTTON]),
        (Key::BTN_MIDDLE, vec![VK_MBUTTON]),
        (Key::BTN_SIDE, vec![VK_XBUTTON1]),
        (Key::BTN_EXTRA, vec![VK_XBUTTON2]),
        (Key::KEY_BRIGHTNESSUP, vec![]),
        (Key::BTN_TL, vec![]),
    ] {
        assert_eq!(keys::virtual_keys(key), expected, "{key:?}");
    }
    // A program can have another keyboard layout than odial.
    let mut layouts = [HKL::default(); 64];
    // SAFETY: the list is as long as it says.
    let count = unsafe { GetKeyboardLayoutList(Some(&mut layouts)) } as usize;
    for layout in &layouts[..count] {
        const Y: u32 = 0x15;
        // SAFETY: only takes numbers, and the layout is one of Windows.
        let name = unsafe { MapVirtualKeyExW(Y, MAPVK_VSC_TO_VK_EX, Some(*layout)) };
        assert!(keys::virtual_keys(Key::KEY_Y).contains(&VIRTUAL_KEY(name as u16)), "{layout:?}");
    }
    // Some keys of other countries have none with this keyboard layout.
    let nameless: Vec<_> = all_keys()
        .filter(|key| keys::held(*key).is_some() && keys::virtual_keys(*key).is_empty())
        .collect();
    println!("without a name: {nameless:?}");
    assert!(nameless.len() < 10, "{nameless:?}");
}
