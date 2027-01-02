//! What Windows has for the keys of a configuration.
//!
//! Scan codes are those of the messages of Windows, with 0xE0 in the upper byte for the extended
//! ones: 0x4D is the 6 of the number pad, and 0xE04D is the arrow to the right.

use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, GetKeyboardLayoutList, HKL, INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE,
    KEYBD_EVENT_FLAGS, KEYBDINPUT, KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP, KEYEVENTF_SCANCODE,
    MAPVK_VSC_TO_VK_EX, MOUSE_EVENT_FLAGS, MOUSEEVENTF_ABSOLUTE, MOUSEEVENTF_LEFTDOWN,
    MOUSEEVENTF_LEFTUP, MOUSEEVENTF_MIDDLEDOWN, MOUSEEVENTF_MIDDLEUP, MOUSEEVENTF_MOVE,
    MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP, MOUSEEVENTF_VIRTUALDESK, MOUSEEVENTF_WHEEL,
    MOUSEEVENTF_XDOWN, MOUSEEVENTF_XUP, MOUSEINPUT, MapVirtualKeyExW, VIRTUAL_KEY, VK_ADD,
    VK_BROWSER_BACK, VK_BROWSER_FAVORITES, VK_BROWSER_FORWARD, VK_BROWSER_HOME, VK_BROWSER_REFRESH,
    VK_BROWSER_SEARCH, VK_BROWSER_STOP, VK_DECIMAL, VK_HANGUL, VK_HANJA, VK_HELP, VK_LAUNCH_APP1,
    VK_LAUNCH_APP2, VK_LAUNCH_MAIL, VK_LAUNCH_MEDIA_SELECT, VK_LBUTTON, VK_MBUTTON,
    VK_MEDIA_NEXT_TRACK, VK_MEDIA_PLAY_PAUSE, VK_MEDIA_PREV_TRACK, VK_MEDIA_STOP, VK_NUMPAD0,
    VK_NUMPAD1, VK_NUMPAD2, VK_NUMPAD3, VK_NUMPAD4, VK_NUMPAD5, VK_NUMPAD6, VK_NUMPAD7, VK_NUMPAD8,
    VK_NUMPAD9, VK_PAUSE, VK_RBUTTON, VK_SLEEP, VK_SUBTRACT, VK_VOLUME_DOWN, VK_VOLUME_MUTE,
    VK_VOLUME_UP, VK_XBUTTON1, VK_XBUTTON2,
};
use windows::Win32::UI::WindowsAndMessaging::{WHEEL_DELTA, XBUTTON1, XBUTTON2};

use super::output::MARK;
use crate::config::Key;

/// The kernel of Linux numbers keys up to this one by their scan code.
const LAST_SAME: u16 = Key::KEY_KPDOT.code();

const EXTENDED: u16 = 0xe0;

/// The other keys that are pressed by their place. The keyboard layout says what they mean.
const PLACES: [(Key, u16); 39] = [
    (Key::KEY_102ND, 0x56),
    (Key::KEY_F11, 0x57),
    (Key::KEY_F12, 0x58),
    (Key::KEY_F13, 0x64),
    (Key::KEY_F14, 0x65),
    (Key::KEY_F15, 0x66),
    (Key::KEY_F16, 0x67),
    (Key::KEY_F17, 0x68),
    (Key::KEY_F18, 0x69),
    (Key::KEY_F19, 0x6a),
    (Key::KEY_F20, 0x6b),
    (Key::KEY_F21, 0x6c),
    (Key::KEY_F22, 0x6d),
    (Key::KEY_F23, 0x6e),
    (Key::KEY_F24, 0x76),
    (Key::KEY_KPENTER, 0xe01c),
    (Key::KEY_RIGHTCTRL, 0xe01d),
    (Key::KEY_KPSLASH, 0xe035),
    (Key::KEY_SYSRQ, 0xe037),
    (Key::KEY_RIGHTALT, 0xe038),
    (Key::KEY_HOME, 0xe047),
    (Key::KEY_UP, 0xe048),
    (Key::KEY_PAGEUP, 0xe049),
    (Key::KEY_LEFT, 0xe04b),
    (Key::KEY_RIGHT, 0xe04d),
    (Key::KEY_END, 0xe04f),
    (Key::KEY_DOWN, 0xe050),
    (Key::KEY_PAGEDOWN, 0xe051),
    (Key::KEY_INSERT, 0xe052),
    (Key::KEY_DELETE, 0xe053),
    (Key::KEY_LEFTMETA, 0xe05b),
    (Key::KEY_RIGHTMETA, 0xe05c),
    (Key::KEY_COMPOSE, 0xe05d),
    // Of other countries
    (Key::KEY_KATAKANAHIRAGANA, 0x70),
    (Key::KEY_RO, 0x73),
    (Key::KEY_HENKAN, 0x79),
    (Key::KEY_MUHENKAN, 0x7b),
    (Key::KEY_YEN, 0x7d),
    (Key::KEY_KPCOMMA, 0x7e),
];

/// Keys that mean a function and not a place, with the scan code that they have on keyboards. If
/// two have the same one, the first is what a keyboard means by it.
const FUNCTIONS: [(Key, VIRTUAL_KEY, u16); 25] = [
    (Key::KEY_PAUSE, VK_PAUSE, 0x45),
    (Key::KEY_HELP, VK_HELP, 0x63),
    (Key::KEY_HANJA, VK_HANJA, 0x71),
    (Key::KEY_HANGEUL, VK_HANGUL, 0x72),
    (Key::KEY_PREVIOUSSONG, VK_MEDIA_PREV_TRACK, 0xe010),
    (Key::KEY_NEXTSONG, VK_MEDIA_NEXT_TRACK, 0xe019),
    (Key::KEY_MUTE, VK_VOLUME_MUTE, 0xe020),
    (Key::KEY_CALC, VK_LAUNCH_APP2, 0xe021),
    (Key::KEY_PLAYPAUSE, VK_MEDIA_PLAY_PAUSE, 0xe022),
    (Key::KEY_STOPCD, VK_MEDIA_STOP, 0xe024),
    (Key::KEY_VOLUMEDOWN, VK_VOLUME_DOWN, 0xe02e),
    (Key::KEY_VOLUMEUP, VK_VOLUME_UP, 0xe030),
    (Key::KEY_HOMEPAGE, VK_BROWSER_HOME, 0xe032),
    (Key::KEY_WWW, VK_BROWSER_HOME, 0xe032),
    (Key::KEY_SLEEP, VK_SLEEP, 0xe05f),
    (Key::KEY_SEARCH, VK_BROWSER_SEARCH, 0xe065),
    (Key::KEY_BOOKMARKS, VK_BROWSER_FAVORITES, 0xe066),
    (Key::KEY_REFRESH, VK_BROWSER_REFRESH, 0xe067),
    (Key::KEY_STOP, VK_BROWSER_STOP, 0xe068),
    (Key::KEY_FORWARD, VK_BROWSER_FORWARD, 0xe069),
    (Key::KEY_BACK, VK_BROWSER_BACK, 0xe06a),
    (Key::KEY_COMPUTER, VK_LAUNCH_APP1, 0xe06b),
    (Key::KEY_FILE, VK_LAUNCH_APP1, 0xe06b),
    (Key::KEY_MAIL, VK_LAUNCH_MAIL, 0xe06c),
    (Key::KEY_MEDIA, VK_LAUNCH_MEDIA_SELECT, 0xe06d),
];

/// The number pad while Num Lock is on, from this scan code on.
const FIRST_NUMBER: u16 = Key::KEY_KP7.code();
const NUMBERS: [VIRTUAL_KEY; 13] = [
    VK_NUMPAD7,
    VK_NUMPAD8,
    VK_NUMPAD9,
    VK_SUBTRACT,
    VK_NUMPAD4,
    VK_NUMPAD5,
    VK_NUMPAD6,
    VK_ADD,
    VK_NUMPAD1,
    VK_NUMPAD2,
    VK_NUMPAD3,
    VK_NUMPAD0,
    VK_DECIMAL,
];

/// How a key or button is pressed on Windows.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Match {
    /// By its scan code
    Place(u16),
    /// By its function, with its scan code
    Function(VIRTUAL_KEY, u16),
    /// By what presses and what releases it, and its number if both can mean several
    Button(MOUSE_EVENT_FLAGS, MOUSE_EVENT_FLAGS, u16),
    /// Windows has no key for the brightness, so this is a step of it.
    Brightness(i32),
}

impl Match {
    fn of(key: Key) -> Option<Self> {
        let place = || PLACES.iter().find(|entry| entry.0 == key).map(|entry| entry.1);
        let function = || FUNCTIONS.iter().find(|entry| entry.0 == key);
        Some(match key {
            Key::BTN_LEFT => Self::Button(MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP, 0),
            Key::BTN_RIGHT => Self::Button(MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP, 0),
            Key::BTN_MIDDLE => Self::Button(MOUSEEVENTF_MIDDLEDOWN, MOUSEEVENTF_MIDDLEUP, 0),
            Key::BTN_SIDE | Key::BTN_BACK => {
                Self::Button(MOUSEEVENTF_XDOWN, MOUSEEVENTF_XUP, XBUTTON1)
            }
            Key::BTN_EXTRA | Key::BTN_FORWARD => {
                Self::Button(MOUSEEVENTF_XDOWN, MOUSEEVENTF_XUP, XBUTTON2)
            }
            Key::KEY_BRIGHTNESSUP => Self::Brightness(1),
            Key::KEY_BRIGHTNESSDOWN => Self::Brightness(-1),
            _ if (1..=LAST_SAME).contains(&key.code()) => Self::Place(key.code()),
            _ => match place() {
                Some(code) => Self::Place(code),
                None => function().map(|(_, key, code)| Self::Function(*key, *code))?,
            },
        })
    }

    /// Nothing for the brightness.
    fn input(self, is_down: bool) -> Option<INPUT> {
        match self {
            Self::Place(code) => Some(keyboard(VIRTUAL_KEY(0), code, KEYEVENTF_SCANCODE, is_down)),
            Self::Function(key, code) => Some(keyboard(key, code, KEYBD_EVENT_FLAGS(0), is_down)),
            Self::Button(down, up, number) => {
                Some(mouse(if is_down { down } else { up }, number.into()))
            }
            Self::Brightness(_) => None,
        }
    }
}

fn keyboard(key: VIRTUAL_KEY, code: u16, mut flags: KEYBD_EVENT_FLAGS, is_down: bool) -> INPUT {
    if code >> 8 == EXTENDED {
        flags |= KEYEVENTF_EXTENDEDKEY;
    }
    if !is_down {
        flags |= KEYEVENTF_KEYUP;
    }
    let ki =
        KEYBDINPUT { wVk: key, wScan: code & 0xff, dwFlags: flags, time: 0, dwExtraInfo: MARK };
    INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki } }
}

fn mouse(flags: MOUSE_EVENT_FLAGS, data: i32) -> INPUT {
    // Windows reads the number with its sign again.
    let data = data as u32;
    let mi =
        MOUSEINPUT { mouseData: data, dwFlags: flags, dwExtraInfo: MARK, ..Default::default() };
    INPUT { r#type: INPUT_MOUSE, Anonymous: INPUT_0 { mi } }
}

/// One event of the mouse that does nothing: no way, no button, no wheel.
pub fn nothing() -> INPUT {
    mouse(MOUSE_EVENT_FLAGS(0), 0)
}

/// What a combination of keys is on Windows.
pub struct Shortcut {
    /// Presses the keys in order.
    pub presses: Vec<INPUT>,
    /// Releases them in reverse.
    pub releases: Vec<INPUT>,
    /// Steps of the brightness, up or down. If a key means one, no key at all is pressed: without
    /// it, Win and Alt would open a menu.
    pub brightness: i32,
}

/// Nothing if Windows does not have one of the keys. Then none of them may be pressed.
pub fn shortcut(keys: &[Key]) -> Option<Shortcut> {
    let matches: Vec<_> = keys.iter().map(|key| Match::of(*key)).collect::<Option<_>>()?;
    let step = |key: &Match| if let Match::Brightness(step) = key { Some(*step) } else { None };
    let steps: Vec<_> = matches.iter().filter_map(step).collect();
    let pressed = if steps.is_empty() { &matches[..] } else { &[] };
    Some(Shortcut {
        presses: pressed.iter().filter_map(|key| key.input(true)).collect(),
        releases: pressed.iter().rev().filter_map(|key| key.input(false)).collect(),
        brightness: steps.iter().sum(),
    })
}

/// Whether Windows has this key, or something else for it.
pub fn has_match(key: Key) -> bool {
    Match::of(key).is_some()
}

/// Turns the wheel. Positive is up.
pub fn wheel(steps: i32) -> INPUT {
    mouse(MOUSEEVENTF_WHEEL, steps * WHEEL_DELTA as i32)
}

/// What presses a key or button and what releases it, if it can stay down.
pub fn held(key: Key) -> Option<(INPUT, INPUT)> {
    let key = Match::of(key)?;
    key.input(true).zip(key.input(false))
}

/// Whether both are the same button for Windows.
pub fn is_same(one: Key, other: Key) -> bool {
    Match::of(one) == Match::of(other)
}

/// Whether it is down now, whoever holds it. With a program of an administrator in front, Windows
/// says no for all of them. One that it has no name for counts as down, because nobody can know.
pub fn is_down(key: Key) -> bool {
    let names = virtual_keys(key);
    // SAFETY: only takes a number. The sign of the answer says whether the key is down.
    names.is_empty() || names.iter().any(|key| unsafe { GetAsyncKeyState(key.0.into()) < 0 })
}

/// What Windows can call a key. That depends on the keyboard layout, and each program can have
/// another one. Those of the number pad have another name with Num Lock.
pub fn virtual_keys(key: Key) -> Vec<VIRTUAL_KEY> {
    match Match::of(key) {
        Some(Match::Place(code)) => {
            let number = code.checked_sub(FIRST_NUMBER).and_then(|at| NUMBERS.get(usize::from(at)));
            let mut names = Vec::new();
            for layout in layouts() {
                // SAFETY: only takes numbers, and the layout is one of Windows.
                let name = unsafe { MapVirtualKeyExW(code.into(), MAPVK_VSC_TO_VK_EX, layout) };
                let name = VIRTUAL_KEY(name as u16);
                if name.0 != 0 && !names.contains(&name) {
                    names.push(name);
                }
            }
            names.into_iter().chain(number.copied()).collect()
        }
        Some(Match::Function(key, _)) => vec![key],
        Some(Match::Button(down, _, number)) => vec![match down {
            MOUSEEVENTF_LEFTDOWN => VK_LBUTTON,
            MOUSEEVENTF_RIGHTDOWN => VK_RBUTTON,
            MOUSEEVENTF_MIDDLEDOWN => VK_MBUTTON,
            _ if number == XBUTTON1 => VK_XBUTTON1,
            _ => VK_XBUTTON2,
        }],
        Some(Match::Brightness(_)) | None => Vec::new(),
    }
}

/// All keyboard layouts that the user can choose, or the one of odial if there is no list.
fn layouts() -> Vec<Option<HKL>> {
    // SAFETY: the list is as long as it says.
    let list = unsafe {
        let mut list = vec![HKL::default(); GetKeyboardLayoutList(None).max(0) as usize];
        let length = GetKeyboardLayoutList(Some(&mut list)).max(0) as usize;
        list.truncate(length);
        list
    };
    if list.is_empty() { vec![None] } else { list.into_iter().map(Some).collect() }
}

/// Moves the mouse to the right and down.
pub fn movement((x, y): (i32, i32)) -> INPUT {
    moved(MOUSEEVENTF_MOVE, x, y)
}

/// Puts the cursor at a place on all screens together, of which each side has 65536 parts.
pub fn place((x, y): (i32, i32)) -> INPUT {
    moved(MOUSEEVENTF_MOVE | MOUSEEVENTF_ABSOLUTE | MOUSEEVENTF_VIRTUALDESK, x, y)
}

fn moved(flags: MOUSE_EVENT_FLAGS, dx: i32, dy: i32) -> INPUT {
    let mi = MOUSEINPUT { dx, dy, dwFlags: flags, dwExtraInfo: MARK, ..Default::default() };
    INPUT { r#type: INPUT_MOUSE, Anonymous: INPUT_0 { mi } }
}

/// The scan code of a key.
pub fn code(key: Key) -> Option<u16> {
    match Match::of(key)? {
        Match::Place(code) | Match::Function(_, code) => Some(code),
        Match::Button(..) | Match::Brightness(_) => None,
    }
}

/// The key with this scan code. 0x45 is Num Lock, although messages also have it for Pause, and
/// 0xE045 for Num Lock.
pub fn from_code(code: u16) -> Option<Key> {
    if (1..=LAST_SAME).contains(&code) {
        return Key::from_code(code);
    }
    let places = PLACES.iter().map(|entry| (entry.0, entry.1));
    let functions = FUNCTIONS.iter().map(|entry| (entry.0, entry.2));
    places.chain(functions).find(|entry| entry.1 == code).map(|entry| entry.0)
}
