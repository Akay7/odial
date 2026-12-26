//! That there is only one window for the usual configuration file. Nothing is opened here: what
//! happens to the other window is only pretended.

#![cfg(target_os = "windows")]

use std::cell::{Cell, RefCell};

use anyhow::bail;
use odial_settings::windows::only::{OnlyWindow, bring_with, claim_with};
use windows::Win32::Foundation::{HANDLE, HWND};
use windows::Win32::Security::{
    ACL, ACL_REVISION, InitializeAcl, InitializeSecurityDescriptor, PSECURITY_DESCRIPTOR,
    SECURITY_ATTRIBUTES, SECURITY_DESCRIPTOR, SetSecurityDescriptorDacl,
};
use windows::Win32::System::SystemServices::SECURITY_DESCRIPTOR_REVISION;
use windows::Win32::System::Threading::CreateMutexW;
use windows::core::{HSTRING, Owned};

fn name(test: &str) -> String {
    format!(r"Local\odial-test-{}-{test}", std::process::id())
}

fn new(name: &str) -> OnlyWindow {
    let only = claim_with(name, || panic!("there is no other"), |_| panic!("there is no other"));
    only.unwrap().expect("nobody has it")
}

const WINDOW: HWND = HWND(1 as _);

#[test]
fn a_second_start_raises_the_first_window() {
    let name = name("second");
    let first = new(&name);
    let raised = Cell::new(None);
    let raise = |window| {
        raised.set(Some(window));
        Ok(())
    };
    assert!(claim_with(&name, || Some(WINDOW), raise).unwrap().is_none());
    assert_eq!(raised.get(), Some(WINDOW));
    drop(first);
    new(&name);
}

#[test]
fn a_window_that_closes_meanwhile_is_replaced() {
    let name = name("closing");
    let first = RefCell::new(Some(new(&name)));
    let find = || first.borrow().as_ref().map(|_| WINDOW);
    let raise = |_| {
        *first.borrow_mut() = None;
        bail!("it does not come to the front")
    };
    assert!(claim_with(&name, find, raise).unwrap().is_some());
}

#[test]
fn a_window_that_stays_behind_is_a_problem() {
    let name = name("behind");
    let _first = new(&name);
    let raise = |_| bail!("it does not come to the front");
    let error = claim_with(&name, || Some(WINDOW), raise).err().expect("it is raised");
    assert!(error.to_string().contains("to the front"), "{error}");
}

/// Windows refuses a program that got no input, and a finger on the touchpad is none for it.
#[test]
fn a_window_that_windows_keeps_behind_is_raised_after_an_empty_event() {
    let (asked, sent) = (Cell::new(0), Cell::new(0));
    let ask = || asked.set(asked.get() + 1);
    let send = || {
        sent.set(sent.get() + 1);
        Ok(())
    };
    bring_with(ask, || true, send).unwrap();
    assert_eq!((asked.take(), sent.take()), (0, 0), "it is in front already, as a new one can be");
    bring_with(ask, || asked.get() == 1, send).unwrap();
    assert_eq!((asked.take(), sent.take()), (1, 0), "it was allowed at once");
    bring_with(ask, || sent.get() == 1 && asked.get() == 2, send).unwrap();
    assert_eq!((asked.take(), sent.take()), (2, 1));

    let error = bring_with(ask, || false, || bail_io("no")).unwrap_err();
    assert!(error.to_string().contains("to the front"), "{error}");
}

fn bail_io(text: &str) -> std::io::Result<()> {
    Err(std::io::Error::other(text))
}

/// As if it was started as administrator.
#[test]
fn a_window_of_a_program_with_more_rights_counts_too() {
    let name = name("rights");
    let mut nobody = ACL::default();
    let mut description = SECURITY_DESCRIPTOR::default();
    let to = PSECURITY_DESCRIPTOR((&raw mut description).cast());
    // SAFETY: everything lives until the end of this block, and has the size that is given.
    let _first: Owned<HANDLE> = unsafe {
        InitializeAcl(&mut nobody, size_of::<ACL>() as u32, ACL_REVISION).unwrap();
        InitializeSecurityDescriptor(to, SECURITY_DESCRIPTOR_REVISION).unwrap();
        SetSecurityDescriptorDacl(to, true, Some(&nobody), false).unwrap();
        let rights = SECURITY_ATTRIBUTES {
            nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: to.0,
            ..Default::default()
        };
        Owned::new(CreateMutexW(Some(&rights), false, &HSTRING::from(&name)).unwrap())
    };
    let is_raised = Cell::new(false);
    let raise = |_| {
        is_raised.set(true);
        Ok(())
    };
    assert!(claim_with(&name, || Some(WINDOW), raise).unwrap().is_none());
    assert!(is_raised.get());
}
