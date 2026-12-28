//! The pipes between the programs. Every test has names of its own.

#![cfg(target_os = "windows")]

use std::io;
use std::os::windows::io::AsRawHandle;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use odial::windows::pipe::{self, Lines, Listener, Names, Program};
use tokio::io::{AsyncReadExt, AsyncWriteExt, duplex};
use tokio::net::windows::named_pipe::{ClientOptions, ServerOptions};
use tokio::time::timeout;
use windows::Win32::Foundation::{ERROR_ACCESS_DENIED, HANDLE};
use windows::Win32::Security::Authorization::{
    ConvertSecurityDescriptorToStringSecurityDescriptorW,
    ConvertStringSecurityDescriptorToSecurityDescriptorW, ConvertStringSidToSidW, GetSecurityInfo,
    SDDL_REVISION_1, SE_KERNEL_OBJECT,
};
use windows::Win32::Security::{
    DACL_SECURITY_INFORMATION, DuplicateTokenEx, LABEL_SECURITY_INFORMATION,
    OBJECT_SECURITY_INFORMATION, OWNER_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR, PSID,
    SID_AND_ATTRIBUTES, SecurityImpersonation, SetTokenInformation, TOKEN_ADJUST_DEFAULT,
    TOKEN_DUPLICATE, TOKEN_IMPERSONATE, TOKEN_MANDATORY_LABEL, TOKEN_QUERY, TokenImpersonation,
    TokenIntegrityLevel,
};
use windows::Win32::System::SystemServices::SE_GROUP_INTEGRITY;
use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken, SetThreadToken};
use windows::core::{HSTRING, Owned, PWSTR, w};

const LIMIT: Duration = Duration::from_secs(10);
const PROGRAMS: [Program; 3] = [Program::Odial, Program::Display, Program::Session];

fn names() -> Names {
    static COUNT: AtomicU32 = AtomicU32::new(0);
    let number = COUNT.fetch_add(1, Ordering::Relaxed);
    let prefix = format!("odial-test-pipe-{}-{number}", std::process::id());
    Names { prefix, ..Names::own().unwrap() }
}

#[test]
fn every_user_session_and_program_has_a_name_of_its_own() {
    let name = |session, user: &str| Names { prefix: "odial".into(), session, user: user.into() };
    let one = name(1, "S-1-5-21-7");
    let paths = PROGRAMS.map(|program| one.path(program));
    let expected = [
        r"\\.\pipe\odial-1-S-1-5-21-7",
        r"\\.\pipe\odial-display-1-S-1-5-21-7",
        r"\\.\pipe\odial-session-1-S-1-5-21-7",
    ];
    assert_eq!(paths, expected);
    for program in PROGRAMS {
        assert_ne!(name(2, "S-1-5-21-7").path(program), one.path(program));
        assert_ne!(name(1, "S-1-5-21-8").path(program), one.path(program));
    }
}

/// All tests here replace the prefix, so they do not mind the variable.
#[test]
fn tests_can_choose_the_first_part_of_the_names() {
    let own = Names::own().unwrap();
    assert!(own.user.starts_with("S-1-"), "{own:?}");
    // SAFETY: always safe on Windows.
    unsafe { std::env::set_var("ODIAL_PIPES", "mine") };
    assert_eq!(Names::own().unwrap(), Names { prefix: "mine".into(), ..own.clone() });
    // SAFETY: as above.
    unsafe { std::env::remove_var("ODIAL_PIPES") };
    assert_eq!(Names::own().unwrap(), Names { prefix: "odial".into(), ..own });
}

#[tokio::test]
async fn a_name_belongs_to_the_first_who_takes_it() {
    let names = names();
    let _first = Listener::claim(&names, Program::Display).unwrap();
    let error = Listener::claim(&names, Program::Display).err().expect("taken twice");
    assert_eq!(error.kind(), io::ErrorKind::AddrInUse);
    assert!(error.to_string().contains("already running"), "{error}");
    Listener::claim(&names, Program::Odial).expect("another program");
}

#[tokio::test]
async fn a_name_is_free_again_when_its_program_has_ended() {
    let names = names();
    let mut first = Listener::claim(&names, Program::Odial).unwrap();
    let client = pipe::connect(&names, Program::Odial).await.unwrap();
    let connection = timeout(LIMIT, first.next()).await.unwrap().unwrap();
    // As an application that the dial has started. It ends with its input.
    let mut application = Command::new("cmd")
        .args(["/c", "pause"])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    drop((first, connection));
    let again = timeout(LIMIT, async {
        loop {
            match Listener::claim(&names, Program::Odial) {
                Ok(listener) => break listener,
                Err(_) => tokio::time::sleep(Duration::from_millis(10)).await,
            }
        }
    });
    let again = again.await;
    let is_running = application.try_wait().unwrap().is_none();
    drop(application.stdin.take());
    application.wait().unwrap();
    assert!(is_running, "the application has to outlive the first one");
    let _again = again.expect("the name is still taken");
    drop(client);
}

/// Whom it belongs to, who may use it, and how much Windows has to trust them.
const PARTS: OBJECT_SECURITY_INFORMATION = OBJECT_SECURITY_INFORMATION(
    OWNER_SECURITY_INFORMATION.0 | DACL_SECURITY_INFORMATION.0 | LABEL_SECURITY_INFORMATION.0,
);

/// The text of a security descriptor as Windows writes it.
fn normal(text: &str) -> String {
    let mut descriptor = PSECURITY_DESCRIPTOR::default();
    // SAFETY: the texts and the pointer live long enough. The little memory is not given back.
    unsafe {
        ConvertStringSecurityDescriptorToSecurityDescriptorW(
            &HSTRING::from(text),
            SDDL_REVISION_1,
            &mut descriptor,
            None,
        )
        .unwrap();
    }
    to_text(descriptor)
}

fn to_text(descriptor: PSECURITY_DESCRIPTOR) -> String {
    let mut text = PWSTR::null();
    // SAFETY: as above.
    unsafe {
        ConvertSecurityDescriptorToStringSecurityDescriptorW(
            descriptor,
            SDDL_REVISION_1,
            PARTS,
            &mut text,
            None,
        )
        .unwrap();
        text.to_string().unwrap()
    }
}

#[tokio::test]
async fn only_the_own_user_may_use_a_pipe() {
    let names = names();
    let mut listener = Listener::claim(&names, Program::Odial).unwrap();
    // Also those that are made later.
    for _ in 0..2 {
        let client = pipe::connect(&names, Program::Odial).await.unwrap();
        timeout(LIMIT, listener.next()).await.unwrap().unwrap();
        let mut descriptor = PSECURITY_DESCRIPTOR::default();
        // SAFETY: the handle is open, and the pointer lives long enough.
        let result = unsafe {
            GetSecurityInfo(
                HANDLE(client.as_raw_handle()),
                SE_KERNEL_OBJECT,
                PARTS,
                None,
                None,
                None,
                None,
                Some(&mut descriptor),
            )
        };
        result.ok().unwrap();
        let user = &names.user;
        let text = to_text(descriptor);
        let (rights, trust) = text.split_once("S:").expect("everybody is trusted");
        assert_eq!(rights, normal(&format!("O:{user}D:P(A;;FA;;;{user})")));
        assert!(trust.ends_with("(ML;;NWNRNX;;;ME)"), "{trust}");
    }
}

/// Lets this thread be a program of the same user that Windows trusts less, such as a part of a
/// browser.
fn with_low_integrity<T>(act: impl FnOnce() -> T) -> T {
    // SAFETY: all pointers live long enough, and the tokens are new. The little memory of `sid`
    // is not given back.
    unsafe {
        let mut own = HANDLE::default();
        OpenProcessToken(GetCurrentProcess(), TOKEN_DUPLICATE, &mut own).unwrap();
        let (own, mut low) = (Owned::new(own), HANDLE::default());
        let rights = TOKEN_IMPERSONATE | TOKEN_QUERY | TOKEN_ADJUST_DEFAULT;
        DuplicateTokenEx(*own, rights, None, SecurityImpersonation, TokenImpersonation, &mut low)
            .unwrap();
        let (low, mut sid) = (Owned::new(low), PSID::default());
        ConvertStringSidToSidW(w!("S-1-16-4096"), &mut sid).unwrap();
        let label = SID_AND_ATTRIBUTES { Sid: sid, Attributes: SE_GROUP_INTEGRITY as u32 };
        let label = TOKEN_MANDATORY_LABEL { Label: label };
        let length = size_of_val(&label) as u32;
        SetTokenInformation(*low, TokenIntegrityLevel, (&raw const label).cast(), length).unwrap();
        SetThreadToken(None, Some(*low)).unwrap();
        let result = act();
        SetThreadToken(None, None).unwrap();
        result
    }
}

/// Otherwise it could keep any number of connections, even without sending anything.
#[tokio::test]
async fn a_program_with_fewer_rights_gets_no_connection() {
    let names = names();
    let _listener = Listener::claim(&names, Program::Odial).unwrap();
    for (reads, writes) in [(true, true), (true, false), (false, true)] {
        let mut options = ClientOptions::new();
        options.read(reads).write(writes);
        let result = with_low_integrity(|| options.open(names.path(Program::Odial)));
        let error = result.err().and_then(|error| error.raw_os_error());
        assert_eq!(error, Some(ERROR_ACCESS_DENIED.0 as i32), "read {reads}, write {writes}");
    }
    pipe::connect(&names, Program::Odial).await.expect("this program itself");
}

#[tokio::test]
async fn several_programs_can_be_connected() {
    let names = names();
    let mut listener = Listener::claim(&names, Program::Odial).unwrap();
    let mut both = Vec::new();
    for _ in 0..5 {
        let client = pipe::connect(&names, Program::Odial).await.unwrap();
        both.push((client, timeout(LIMIT, listener.next()).await.unwrap().unwrap()));
    }
    for (number, (client, server)) in both.iter_mut().enumerate() {
        let mut received = [0];
        client.write_all(&[number as u8]).await.unwrap();
        timeout(LIMIT, server.read_exact(&mut received)).await.unwrap().unwrap();
        assert_eq!(received, [number as u8]);
        server.write_all(&[number as u8 + 100]).await.unwrap();
        timeout(LIMIT, client.read_exact(&mut received)).await.unwrap().unwrap();
        assert_eq!(received, [number as u8 + 100]);
    }
}

#[tokio::test]
async fn without_a_program_nobody_is_there() {
    let start = Instant::now();
    let error = pipe::connect(&names(), Program::Odial).await.unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::NotFound);
    // As long as for a program that is busy.
    assert!(start.elapsed() < Duration::from_secs(2), "nobody has to wait for that");
}

#[tokio::test]
async fn a_pipe_of_another_user_gets_nothing() {
    // The account of Windows itself, so this pipe with its name belongs to somebody else: us.
    let names = Names { user: "S-1-5-18".into(), ..names() };
    let mut stranger = ServerOptions::new().create(names.path(Program::Display)).unwrap();
    let error = pipe::connect(&names, Program::Display).await.unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::NotFound);
    timeout(LIMIT, stranger.connect()).await.unwrap().unwrap();
    let mut received = Vec::new();
    // The end, or that nobody is connected any more.
    let _ = timeout(LIMIT, stranger.read_to_end(&mut received)).await.expect("still connected");
    assert_eq!(received, b"");
}

#[tokio::test]
async fn a_program_that_is_busy_for_a_moment_is_reached() {
    let names = names();
    let mut listener = Listener::claim(&names, Program::Odial).unwrap();
    let _first = pipe::connect(&names, Program::Odial).await.unwrap();
    let error = pipe::try_connect(&names, Program::Odial).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::WouldBlock);
    let second = tokio::spawn({
        let names = names.clone();
        async move { pipe::connect(&names, Program::Odial).await }
    });
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert!(!second.is_finished());
    let _connection = timeout(LIMIT, listener.next()).await.unwrap().unwrap();
    timeout(LIMIT, second).await.unwrap().unwrap().unwrap();
}

#[tokio::test]
async fn a_program_that_stays_busy_is_given_up() {
    let names = names();
    let _listener = Listener::claim(&names, Program::Odial).unwrap();
    let _first = pipe::connect(&names, Program::Odial).await.unwrap();
    let start = Instant::now();
    let error = timeout(LIMIT, pipe::connect(&names, Program::Odial)).await.expect("for ever");
    assert_eq!(error.unwrap_err().kind(), io::ErrorKind::TimedOut);
    assert!(start.elapsed() >= Duration::from_secs(2));
}

// Lines

async fn next(lines: &mut Lines, reader: &mut (impl tokio::io::AsyncRead + Unpin)) -> String {
    let line = timeout(LIMIT, lines.next(reader)).await.expect("no line").unwrap();
    String::from_utf8(line.expect("the end")).unwrap()
}

#[tokio::test]
async fn messages_are_found_however_they_arrive() {
    let (mut sender, mut receiver) = duplex(1024);
    let mut lines = Lines::new(100);
    sender.write_all(b"in two").await.unwrap();
    // Waiting is cancelled in the middle.
    let waiting = timeout(Duration::from_millis(50), lines.next(&mut receiver)).await;
    assert!(waiting.is_err());
    sender.write_all(b" parts\nfirst\n\nthird\nrest").await.unwrap();
    for expected in ["in two parts", "first", "", "third"] {
        assert_eq!(next(&mut lines, &mut receiver).await, expected);
    }
    drop(sender);
    assert_eq!(lines.next(&mut receiver).await.unwrap(), None, "the rest is not a message");
}

#[tokio::test]
async fn a_message_has_a_greatest_length() {
    for (length, fits) in [(20_000, true), (20_001, false)] {
        // Whether the end comes together with the rest or later.
        for size in [1024, 64 * 1024] {
            let (mut sender, mut receiver) = duplex(size);
            let mut message = vec![b'x'; length];
            message.push(b'\n');
            let sending = tokio::spawn(async move { sender.write_all(&message).await });
            let mut lines = Lines::new(20_000);
            let result = timeout(LIMIT, lines.next(&mut receiver)).await.unwrap();
            if fits {
                assert_eq!(result.unwrap().unwrap().len(), length);
                sending.await.unwrap().unwrap();
            } else {
                let error = result.unwrap_err();
                assert_eq!(error.kind(), io::ErrorKind::InvalidData);
                assert!(!error.to_string().contains("xx"), "{error}");
            }
        }
    }
}

/// Without an end, so it must not wait for one and keep all of it.
#[tokio::test]
async fn an_endless_message_is_given_up() {
    let (mut sender, mut receiver) = duplex(1024);
    let sending = tokio::spawn(async move {
        for _ in 0..1024 {
            sender.write_all(&[b'x'; 1024]).await?;
        }
        io::Result::Ok(())
    });
    let result = timeout(LIMIT, Lines::new(20_000).next(&mut receiver)).await.unwrap();
    assert_eq!(result.unwrap_err().kind(), io::ErrorKind::InvalidData);
    drop(receiver);
    assert!(sending.await.unwrap().is_err(), "it was read to the end");
}
