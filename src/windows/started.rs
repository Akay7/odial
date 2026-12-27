//! Starting the settings window.

use std::fs::File;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::thread::{self, JoinHandle};
use std::{env, io};

use tracing::debug;
use windows::Win32::UI::WindowsAndMessaging::{ASFW_ANY, AllowSetForegroundWindow};

/// The program next to this one. All programs of odial are in one folder on Windows, so it is not
/// looked for in others.
pub fn settings_program() -> PathBuf {
    env::current_exe().unwrap_or_default().with_file_name("odial-settings.exe")
}

/// A program that was started from here.
pub struct Started(JoinHandle<()>);

impl Started {
    /// The lock is held until the program ends. It cannot be passed on: on Windows, it would be
    /// gone as soon as this program closes the file.
    pub fn new(command: &mut Command, lock: Option<File>) -> io::Result<Self> {
        // The program has a log of its own.
        let command = command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        // Only the program that was used last may bring a window to the front. After a click on
        // the dial, that is this one, and it passes that on until the next click or key. Windows
        // refuses to do so for only the new program, because that has no window yet. After a
        // touch, nobody has the right, and the settings program gets it by itself.
        // SAFETY: always allowed.
        if let Err(error) = unsafe { AllowSetForegroundWindow(ASFW_ANY) } {
            debug!("the settings have to come to the front by themselves: {error}");
        }
        let mut program = command.spawn()?;
        Ok(Self(thread::spawn(move || {
            // It fails if somebody else has waited, and then the program has ended, too.
            let _ = program.wait();
            // Closing the file does that, too, but perhaps only some time later.
            let _ = lock.map(|lock| lock.unlock());
        })))
    }

    pub fn is_running(&mut self) -> bool {
        !self.0.is_finished()
    }
}
