//! The program itself, with folders and names of its own.

#![cfg(target_os = "windows")]

#[path = "../../tests/shared/job.rs"]
mod job;
#[path = "../../tests/shared/program.rs"]
mod program;

use std::cell::RefCell;
use std::os::windows::io::AsRawHandle;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread::sleep;
use std::time::{Duration, Instant};
use std::{env, fs};

use job::Job;
use odial::windows::messages::{Kind, MessageThread};
use tempfile::TempDir;
use windows::Win32::Foundation::{HANDLE, HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GWL_EXSTYLE, GetForegroundWindow, GetWindowLongPtrW, GetWindowThreadProcessId,
    IsIconic, IsWindowVisible, LSFW_LOCK, LSFW_UNLOCK, LockSetForegroundWindow, PostMessageW,
    SW_MINIMIZE, SW_SHOW, SetForegroundWindow, ShowWindow, ShowWindowAsync, WM_CLOSE,
    WS_EX_TOOLWINDOW,
};
use windows::core::BOOL;

/// Set on GitHub. On a computer that somebody uses, the windows are in the way for a moment.
/// AGENTS.md says how to run these tests.
const VARIABLES: [&str; 2] = ["CI", "ODIAL_TAKE_FOCUS"];

/// Longer than the program itself waits for another window. The first window after the start of a
/// computer needs the longest, because all its fonts are read from the disk: 18 s have been seen.
const LIMIT: Duration = Duration::from_secs(60);

/// Longer than a new window tries to come to the front.
const LONG_ENOUGH: Duration = Duration::from_millis(1500);

/// A folder with a copy of the program, which only finds windows of this copy. All programs end
/// with it, also if a test fails or is stopped.
struct Place {
    home: TempDir,
    program: PathBuf,
    started: RefCell<Vec<Child>>,
    job: Job,
}

impl Place {
    fn new() -> Self {
        let home = tempfile::tempdir().unwrap();
        let program = home.path().join("odial-settings.exe");
        let original = env!("CARGO_BIN_EXE_odial-settings");
        program::put(original, &program);
        Self { home, program, started: RefCell::default(), job: Job::new() }
    }

    fn path(&self) -> &Path {
        self.home.path()
    }

    /// Gives back the number of the program in `started`.
    fn start(&self, arguments: &[&str]) -> usize {
        let program = Command::new(&self.program)
            .args(arguments)
            .env("APPDATA", self.path())
            .env("LOCALAPPDATA", self.path())
            .env("TMP", self.path())
            .env("TEMP", self.path())
            .env("ODIAL_PIPES", self.path().file_name().unwrap())
            .env_remove("ODIAL_LOG")
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let handle = HANDLE(program.as_raw_handle());
        self.started.borrow_mut().push(program);
        self.job.add(handle);
        self.started.borrow().len() - 1
    }

    fn status(&self, program: usize) -> Option<ExitStatus> {
        self.started.borrow_mut()[program].try_wait().unwrap()
    }

    fn end(&self, program: usize) -> ExitStatus {
        until("the end of a program", || self.status(program))
    }

    /// The window of a program that has one.
    fn look(&self, program: usize) -> Option<HWND> {
        struct Search(u32, Option<HWND>);
        extern "system" fn look(window: HWND, search: LPARAM) -> BOOL {
            // SAFETY: it is the one below, which waits meanwhile.
            let search = unsafe { &mut *(search.0 as *mut Search) };
            let mut process = 0;
            // SAFETY: only the number of the process is written.
            let is_visible = unsafe {
                GetWindowThreadProcessId(window, Some(&mut process));
                // winit has a tool window that nobody sees.
                let style = GetWindowLongPtrW(window, GWL_EXSTYLE) as u32;
                IsWindowVisible(window).as_bool() && style & WS_EX_TOOLWINDOW.0 == 0
            };
            if is_visible && process == search.0 {
                search.1 = Some(window);
            }
            search.1.is_none().into()
        }
        let mut search = Search(self.started.borrow()[program].id(), None);
        // SAFETY: `search` is only used until this returns. It is an error if the search ends early.
        let _ = unsafe { EnumWindows(Some(look), LPARAM(&raw mut search as isize)) };
        search.1
    }

    fn window(&self, program: usize) -> HWND {
        until("a window", || {
            assert_eq!(self.status(program), None, "it has ended: {}", self.log());
            self.look(program)
        })
    }

    fn log(&self) -> String {
        fs::read_to_string(self.path().join("odial").join("odial-settings.log")).unwrap_or_default()
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        for program in self.started.get_mut() {
            // It may have ended. The folder can only be removed after its end.
            let _ = program.kill();
            let _ = program.wait();
        }
    }
}

fn until<T>(what: &str, look: impl Fn() -> Option<T>) -> T {
    let start = Instant::now();
    loop {
        if let Some(found) = look() {
            return found;
        }
        assert!(start.elapsed() < LIMIT, "no sign of {what}");
        sleep(Duration::from_millis(10));
    }
}

fn close(window: HWND) {
    // SAFETY: it fails if the window is gone.
    unsafe { PostMessageW(Some(window), WM_CLOSE, WPARAM(0), LPARAM(0)) }.unwrap();
}

#[test]
fn it_opens_no_console() {
    let program = fs::read(env!("CARGO_BIN_EXE_odial-settings")).unwrap();
    let program = String::from_utf8_lossy(&program);
    let entry = program.split_once("<consoleAllocationPolicy").expect("no entry").1;
    assert!(entry.split_once("</").unwrap().0.ends_with(">detached"));
}

#[test]
fn without_a_window_there_is_none_to_raise() {
    let place = Place::new();
    let program = place.start(&["--raise"]);
    let status = until("the end", || {
        assert_eq!(place.look(program), None, "it must not open one");
        place.status(program)
    });
    assert_eq!(status.code(), Some(1));
    assert!(place.log().contains("no settings window is open"), "{}", place.log());
}

/// Only one test at a time can have a window in front. Nothing if they must not open any.
fn alone() -> Option<MutexGuard<'static, ()>> {
    static ALONE: Mutex<()> = Mutex::new(());
    if VARIABLES.iter().all(|name| env::var_os(name).is_none()) {
        println!("skipped: it opens windows");
        return None;
    }
    // Another test may have failed.
    Some(ALONE.lock().unwrap_or_else(PoisonError::into_inner))
}

fn in_front() -> HWND {
    // SAFETY: always allowed.
    unsafe { GetForegroundWindow() }
}

/// A window of this test that is in front, and that Windows keeps there. It has no size.
struct InFront(MessageThread);

impl InFront {
    fn new() -> Self {
        let own = MessageThread::start("in front", Kind::TopLevel, |_| Ok(()), |(), _| None);
        let own = Self(own.unwrap());
        // SAFETY: the window exists, and its thread answers.
        let _ = unsafe { ShowWindow(own.0.window(), SW_SHOW) };
        own.come();
        // SAFETY: always allowed. Only the program in front can do that.
        unsafe { LockSetForegroundWindow(LSFW_LOCK) }.unwrap();
        own
    }

    fn come(&self) {
        until("the window of the test in front", || {
            // SAFETY: as above.
            let _ = unsafe { SetForegroundWindow(self.0.window()) };
            (in_front() == self.0.window()).then_some(())
        });
    }
}

impl Drop for InFront {
    fn drop(&mut self) {
        // SAFETY: as above. The lock can already be gone, because the user can end it by a click.
        let _ = unsafe { LockSetForegroundWindow(LSFW_UNLOCK) };
    }
}

/// As after a touch on the dial, which gives no program the right to come to the front.
#[test]
fn a_new_window_that_windows_keeps_behind_comes_to_the_front() {
    let Some(_alone) = alone() else { return };
    let other = InFront::new();
    let place = Place::new();
    let program = place.start(&[]);
    let window = place.window(program);
    // The lock ends if somebody uses the computer. Then this test says nothing.
    println!("kept behind: {}", in_front() != window);
    until("the new window in front", || (in_front() == window).then_some(()));
    close(window);
    assert!(place.end(program).success());
    // Only then it can end the lock.
    other.come();
}

#[test]
fn there_is_one_window_for_the_usual_file() {
    let Some(_alone) = alone() else { return };
    let place = Place::new();
    let first = place.start(&[]);
    let window = place.window(first);
    until("a new window in front", || (in_front() == window).then_some(()));

    let second = place.start(&[]);
    // Windows only lets a program do that if the user has just used it, or what has started it. So
    // these tests have to be started by hand, and nothing else may be used meanwhile.
    let raises = |program| {
        let status = place.end(program);
        assert!(status.success(), "{status}: {}", place.log());
        assert_eq!(in_front(), window, "another window is in front");
    };
    raises(second);
    assert_eq!((place.status(first), place.look(first)), (None, Some(window)));

    // SAFETY: always allowed.
    let is_minimised = || unsafe { IsIconic(window).as_bool() };
    // SAFETY: as above.
    let _ = unsafe { ShowWindowAsync(window, SW_MINIMIZE) };
    until("a minimised window", || is_minimised().then_some(()));
    raises(place.start(&["--raise"]));
    assert!(!is_minimised(), "it is not raised");

    // One for another file does not count, also while it is in front.
    let other = place.path().join("other.toml");
    let another = place.start(&["--config", other.to_str().unwrap()]);
    let other_window = place.window(another);
    until("the other window in front", || (in_front() == other_window).then_some(()));
    raises(place.start(&[]));
    // It may still be opening. But it was in front, so it does not come back by itself.
    let start = Instant::now();
    while start.elapsed() < LONG_ENOUGH {
        assert_eq!(in_front(), window, "not any more after {:?}", start.elapsed());
        sleep(Duration::from_millis(10));
    }
    raises(place.start(&["--raise"]));
    close(other_window);
    assert!(place.end(another).success());
    assert_eq!(place.status(first), None);

    // While the first one is closing. As long as its window is there, it would only be raised.
    close(window);
    until("the end of the window", || place.look(first).is_none().then_some(()));
    let next = place.start(&[]);
    assert!(place.end(first).success());
    close(place.window(next));
    assert!(place.end(next).success());

    let both = [place.start(&[]), place.start(&[])];
    let (open, ended) = until("the end of one of both", || {
        let ended = both.iter().position(|program| place.status(*program).is_some())?;
        Some((both[1 - ended], both[ended]))
    });
    assert!(place.end(ended).success(), "{}", place.log());
    close(place.window(open));
    assert!(place.end(open).success());
    assert!(!place.path().join("odial").join("config.toml").exists(), "nothing was saved");
}
