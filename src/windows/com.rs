//! COM, through which some parts of Windows are reached.

use std::io;
use std::marker::PhantomData;

use windows::Win32::System::Com::{
    COINIT, COINIT_APARTMENTTHREADED, COINIT_MULTITHREADED, CoInitializeEx, CoUninitialize,
};

/// Lets this thread use COM as long as it exists. Everything from COM has to be gone before.
pub struct Com {
    /// It belongs to its thread.
    _here: PhantomData<*const ()>,
}

impl Com {
    pub fn start() -> io::Result<Self> {
        Self::with(COINIT_MULTITHREADED)
    }

    /// For what has to stay on one thread, which then has to pass messages.
    pub fn for_this_thread() -> io::Result<Self> {
        Self::with(COINIT_APARTMENTTHREADED)
    }

    fn with(kind: COINIT) -> io::Result<Self> {
        // SAFETY: always allowed, and `drop` balances it.
        unsafe { CoInitializeEx(None, kind) }.ok()?;
        Ok(Self { _here: PhantomData })
    }
}

impl Drop for Com {
    fn drop(&mut self) {
        // SAFETY: this is the thread that has started it.
        unsafe { CoUninitialize() };
    }
}
