//! Values that Windows itself knows, for the value commands of a configuration.

use std::io;

use clap::ValueEnum;
use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::{IMMDeviceEnumerator, MMDeviceEnumerator, eConsole, eRender};
use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance};

use super::brightness::{Panel, Screen, explain};
use super::com::Com;

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Quantity {
    /// Of the output that is used now. It does not matter whether the sound is off
    Volume,
    /// Of the built-in screen
    Brightness,
}

impl Quantity {
    /// Which one a value command asks odial for, if it does nothing else. It is then read at once:
    /// to start `cmd` and odial for it takes about 200 ms, and the dial would show it in jumps.
    pub fn asked_by(command: &str) -> Option<Self> {
        let words: Vec<_> = command.split_whitespace().collect();
        let ["odial", "--value", name] = words[..] else { return None };
        Self::from_str(name, false).ok()
    }

    /// In percent, as Windows shows it.
    pub fn read(self) -> io::Result<u8> {
        match self {
            Self::Volume => volume(),
            Self::Brightness => brightness().map_err(explain),
        }
    }
}

fn volume() -> io::Result<u8> {
    let _com = Com::start()?;
    // SAFETY: this thread may use COM as long as `_com` exists, which is dropped last.
    let part = unsafe {
        let devices: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let output = devices.GetDefaultAudioEndpoint(eRender, eConsole)?;
        output.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None)?.GetMasterVolumeLevelScalar()?
    };
    Ok((part * 100.0).round() as u8)
}

fn brightness() -> io::Result<u8> {
    Panel::connect()?.brightness()
}
