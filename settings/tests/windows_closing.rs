//! What the program does when another one asks it to close. It runs on a desktop of its own that
//! nobody sees, with folders and names of its own.

#![cfg(target_os = "windows")]

#[path = "../../tests/shared/job.rs"]
mod job;
#[path = "../../tests/shared/program.rs"]
mod program;

use std::collections::BTreeMap;
use std::env;
use std::ffi::OsString;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use std::thread::sleep;
use std::time::{Duration, Instant};

use job::Job;
use odial::windows::settings::find_usual_of;
use windows::Win32::Foundation::{GENERIC_ALL, HANDLE, HWND, LPARAM, WAIT_OBJECT_0, WPARAM};
use windows::Win32::System::StationsAndDesktops::{
    CreateDesktopW, DESKTOP_CONTROL_FLAGS, SetThreadDesktop,
};
use windows::Win32::System::Threading::{
    CREATE_UNICODE_ENVIRONMENT, CreateProcessW, GetExitCodeProcess, PROCESS_INFORMATION,
    STARTUPINFOW, TerminateProcess, WaitForSingleObject,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetClassNameW, GetWindowThreadProcessId, IsIconic, PostMessageW, SMTO_NORMAL,
    SW_MINIMIZE, SendMessageTimeoutW, ShowWindowAsync, WM_CLOSE,
};
use windows::core::{BOOL, HSTRING, Owned, PWSTR};

/// Longer than the program needs on a busy computer.
const LIMIT: Duration = Duration::from_secs(60);

/// What winit calls the window that nobody sees, and the other one.
const HIDDEN: &str = "Winit Thread Event Target";
const VISIBLE: &str = "Window Class";

/// A program that ends with the test, also if that fails or is stopped.
struct Running {
    process: Owned<HANDLE>,
    id: u32,
    _job: Job,
}

impl Running {
    fn start(program: &Path, home: &Path, desktop: &str) -> Self {
        let mut desktop: Vec<u16> = desktop.encode_utf16().chain([0]).collect();
        let startup = STARTUPINFOW {
            cb: size_of::<STARTUPINFOW>() as u32,
            lpDesktop: PWSTR(desktop.as_mut_ptr()),
            ..Default::default()
        };
        let mut variables: BTreeMap<OsString, OsString> = env::vars_os().collect();
        for name in ["APPDATA", "LOCALAPPDATA", "TMP", "TEMP"] {
            variables.insert(name.into(), home.into());
        }
        variables.insert("ODIAL_PIPES".into(), home.file_name().unwrap().into());
        variables.remove(&OsString::from("ODIAL_LOG"));
        let mut block: Vec<u16> = Vec::new();
        for (name, value) in &variables {
            block.extend(name.encode_wide().chain(['=' as u16]).chain(value.encode_wide()));
            block.push(0);
        }
        block.push(0);
        let mut started = PROCESS_INFORMATION::default();
        // SAFETY: all texts end with a zero and live longer than the call. Both handles are new.
        unsafe {
            CreateProcessW(
                &HSTRING::from(program),
                None,
                None,
                None,
                false,
                CREATE_UNICODE_ENVIRONMENT,
                Some(block.as_ptr().cast()),
                None,
                &startup,
                &mut started,
            )
            .unwrap();
            drop(Owned::new(started.hThread));
            let job = Job::new();
            job.add(started.hProcess);
            Self { process: Owned::new(started.hProcess), id: started.dwProcessId, _job: job }
        }
    }

    /// Of the program, if it has ended by itself in time.
    fn end(&self) -> Option<u32> {
        let mut status = 0;
        // SAFETY: the handle is open, and there is room for the number.
        unsafe {
            if WaitForSingleObject(*self.process, LIMIT.as_millis() as u32) != WAIT_OBJECT_0 {
                return None;
            }
            GetExitCodeProcess(*self.process, &mut status).unwrap();
        }
        Some(status)
    }

    /// All windows that `taskkill` finds, also those that nobody sees, with their kind.
    fn windows(&self) -> Vec<(HWND, String)> {
        extern "system" fn look(window: HWND, found: LPARAM) -> BOOL {
            // SAFETY: it is the list below, which waits meanwhile.
            unsafe { &mut *(found.0 as *mut Vec<HWND>) }.push(window);
            true.into()
        }
        let mut found: Vec<HWND> = Vec::new();
        // SAFETY: `found` is only used until this returns. It is an error if there are none.
        let _ = unsafe { EnumWindows(Some(look), LPARAM(&raw mut found as isize)) };
        let is_own = |window: &HWND| {
            let mut process = 0;
            // SAFETY: there is room for the number.
            unsafe { GetWindowThreadProcessId(*window, Some(&mut process)) };
            process == self.id
        };
        let with_kind = |window| {
            let mut name = [0; 64];
            // SAFETY: it writes at most as much as there is room.
            let length = unsafe { GetClassNameW(window, &mut name) };
            (window, String::from_utf16_lossy(&name[..usize::try_from(length).unwrap()]))
        };
        found.into_iter().filter(is_own).map(with_kind).collect()
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        // It may have ended. The folder can only be removed after its end.
        // SAFETY: the handle is open.
        unsafe {
            let _ = TerminateProcess(*self.process, 1);
            WaitForSingleObject(*self.process, LIMIT.as_millis() as u32);
        }
    }
}

/// This thread only sees the windows on a new desktop from now on.
fn change_to_own_desktop(test: &str) -> Option<String> {
    let name = format!("odial-closing-{}-{test}", std::process::id());
    // SAFETY: the name lives longer than the call. The desktop is gone when the test ends.
    unsafe {
        let flags = DESKTOP_CONTROL_FLAGS(0);
        let name = HSTRING::from(&name);
        match CreateDesktopW(&name, None, None, flags, GENERIC_ALL.0, None) {
            Ok(desktop) => SetThreadDesktop(desktop).unwrap(),
            Err(error) => {
                eprintln!("skipped: no desktop: {error}");
                return None;
            }
        }
    }
    Some(name)
}

fn until<T>(what: &str, look: impl Fn() -> Option<T>) -> T {
    let start = Instant::now();
    loop {
        if let Some(found) = look() {
            return found;
        }
        assert!(start.elapsed() < LIMIT, "no sign of {what}");
        sleep(Duration::from_millis(5));
    }
}

/// Asks all hidden windows of the program to close when `is_time` says so, and then the visible one
/// like its cross.
fn check(test: &str, is_time: impl Fn(&Running, &str) -> bool) {
    let Some(desktop) = change_to_own_desktop(test) else { return };
    let home = tempfile::tempdir().unwrap();
    let program = home.path().join("odial-settings.exe");
    program::put(env!("CARGO_BIN_EXE_odial-settings"), &program);
    let running = Running::start(&program, home.path(), &desktop);
    let path = program.display().to_string();
    until("the right moment", || is_time(&running, &path).then_some(()));

    // Setup uses `taskkill`, which asks all of them.
    let windows = running.windows();
    assert!(windows.iter().any(|(_, kind)| kind == HIDDEN), "{windows:?}");
    for (window, _) in windows.into_iter().filter(|(_, kind)| kind != VISIBLE) {
        // It waits until the window has done what it does then. Closing one can also close others.
        // SAFETY: it fails if the window is gone.
        unsafe {
            SendMessageTimeoutW(window, WM_CLOSE, WPARAM(0), LPARAM(0), SMTO_NORMAL, 5000, None)
        };
    }
    let window = until("an open window", || find_usual_of(&path));
    // SAFETY: as above.
    unsafe { PostMessageW(Some(window), WM_CLOSE, WPARAM(0), LPARAM(0)) }.unwrap();
    assert_eq!(running.end(), Some(0), "the window does not close any more");
}

#[test]
fn it_still_closes_after_its_hidden_windows_were_asked_to() {
    // It is marked when the program knows that it is open.
    check("open", |_, path| find_usual_of(path).is_some());
}

#[test]
fn it_also_closes_while_it_is_minimised() {
    check("minimised", |_, path| {
        let Some(window) = find_usual_of(path) else { return false };
        // SAFETY: both only fail if the window is gone.
        unsafe {
            let _ = ShowWindowAsync(window, SW_MINIMIZE);
            IsIconic(window).as_bool()
        }
    });
}

#[test]
fn it_also_does_if_they_were_asked_while_it_was_opening() {
    // On a very busy computer it can be open by now. Then this is the same as the other test.
    check("opening", |running, _| running.windows().iter().any(|(_, kind)| kind == VISIBLE));
}
