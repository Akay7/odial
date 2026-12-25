//! The installed program file grants a group that may open the devices (setgid). The group is
//! only there to open them, and given up right after, so that nothing else can use it.

use nix::sys::prctl;
use nix::unistd::{getgid, getresgid, setresgid};

/// Calls `open` and then returns to the user's own group for good. Also tells whether there
/// was another group.
///
/// If there was, the user's other programs can no longer take open devices out of this process
/// either. Call it while there is only one thread, and use nothing in `open` that the user
/// controls.
pub fn with_granted_group<T>(open: impl FnOnce() -> T) -> nix::Result<(T, bool)> {
    let opened = open();
    let own = getgid();
    let groups = getresgid()?;
    let granted = groups.effective != own || groups.saved != own;
    if granted {
        setresgid(own, own, own)?;
        prctl::set_dumpable(false)?;
    }
    Ok((opened, granted))
}
