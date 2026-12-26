//! COM, through which some parts of Windows are reached.

use std::io;
use std::marker::PhantomData;

use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx, CoUninitialize};

/// Lets this thread use COM as long as it exists. Everything from COM has to be gone before.
pub struct Com {
    /// It belongs to its thread.
    _here: PhantomData<*const ()>,
}

impl Com {
    pub fn start() -> io::Result<Self> {
        // SAFETY: always allowed, and `drop` balances it.
        unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.ok()?;
        Ok(Self { _here: PhantomData })
    }
}

impl Drop for Com {
    fn drop(&mut self) {
        // SAFETY: this is the thread that has started it.
        unsafe { CoUninitialize() };
    }
}
