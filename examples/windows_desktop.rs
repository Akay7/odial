//! Shows what odial knows about the desktop of Windows.
//!
//! `cargo run --example windows_desktop -- MODE [SECONDS]`, with one of these modes:
//!
//! - `watch` prints the active window, whether odial may act and why not, and whether the dial in
//!   the driver of ASUS is on, each time that one of them changes. It changes nothing.
//! - `hold` holds the pointer for five seconds. In that time, it sends one step of the wheel and
//!   one middle click. Touchpad and other mice stand still meanwhile.
//!
//! Without a number, `watch` ends after 20 seconds. It then says how much processor time it took.

#[cfg(target_os = "windows")]
#[tokio::main(flavor = "current_thread")]
async fn main() -> anyhow::Result<()> {
    on_windows::main().await
}

#[cfg(not(target_os = "windows"))]
fn main() {
    println!("This example is only for Windows.");
}

#[cfg(target_os = "windows")]
mod on_windows {
    use std::io;
    use std::time::Duration;

    use anyhow::{Context, bail};
    use odial::config::Window;
    use odial::daemon::{Presence, Standing};
    use odial::log::{filter, subscriber};
    use odial::windows::output::MARK;
    use odial::windows::pointer::{self, MouseHook};
    use odial::windows::{asus, presence, window};
    use tokio::sync::watch;
    use tokio::time::{Instant, sleep, sleep_until};
    use tracing_subscriber::util::SubscriberInitExt;
    use windows::Win32::Foundation::FILETIME;
    use windows::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes};
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        INPUT, INPUT_0, INPUT_MOUSE, MOUSE_EVENT_FLAGS, MOUSEEVENTF_MIDDLEDOWN,
        MOUSEEVENTF_MIDDLEUP, MOUSEEVENTF_WHEEL, MOUSEINPUT, SendInput,
    };

    const HOLD_TIME: Duration = Duration::from_secs(5);
    /// One step of a wheel.
    const STEP: u32 = 120;

    pub async fn main() -> anyhow::Result<()> {
        // The parts that are tried here only tell the log about their problems.
        subscriber(filter(), false, io::stderr).init();
        let mut arguments = std::env::args().skip(1);
        let mode = arguments.next();
        let seconds = arguments.next().map_or(Ok(20), |text| text.parse());
        let seconds = seconds.context("not a number of seconds")?;
        match mode.as_deref() {
            Some("watch") => watch(Duration::from_secs(seconds)).await,
            Some("hold") => hold().await,
            _ => bail!("which mode? watch or hold"),
        }
    }

    async fn watch(time: Duration) -> anyhow::Result<()> {
        let end = Instant::now() + time;
        let mut presence = presence::connect().await?;
        let (_follower, mut windows) = window::follow()?;
        let mut switch = asus::switch();
        show_window(&windows.borrow_and_update().window);
        show_switch(*switch.borrow_and_update());
        let mut last = None;
        loop {
            let standing = presence.check().await?;
            if last.as_ref() != Some(&standing) {
                match &standing {
                    Standing::Here => println!("odial may act"),
                    Standing::Away(reason) => println!("odial may not act: {reason}"),
                }
                last = Some(standing);
            }
            tokio::select! {
                () = sleep_until(end) => break,
                changed = presence.changed() => changed?,
                Ok(()) = windows.changed() => show_window(&windows.borrow_and_update().window),
                Ok(()) = switch.changed() => show_switch(*switch.borrow_and_update()),
            }
        }
        println!("{:?} of processor time in {time:?}", processor_time()?);
        Ok(())
    }

    fn show_window(window: &Window) {
        if *window == Window::default() {
            println!("no window, or a part of Windows itself");
        } else {
            let Window { class, executable, title } = window;
            println!("window {class:?}, executable {executable:?}, title {title:?}");
        }
    }

    fn show_switch(switch: Option<bool>) {
        match switch {
            Some(on) => println!("the dial in the driver of ASUS is {}", on_or_off(on)),
            None => println!("the driver has no dial, so odial switches its own"),
        }
    }

    fn on_or_off(on: bool) -> &'static str {
        if on { "on" } else { "off" }
    }

    fn processor_time() -> io::Result<Duration> {
        let mut times = [FILETIME::default(); 4];
        let [start, end, kernel, user] = &mut times;
        // SAFETY: only the times are written, and there is no handle to close.
        unsafe { GetProcessTimes(GetCurrentProcess(), start, end, kernel, user) }?;
        // In steps of 100 nanoseconds.
        let steps =
            |time: &FILETIME| u64::from(time.dwHighDateTime) << 32 | u64::from(time.dwLowDateTime);
        Ok(Duration::from_nanos((steps(kernel) + steps(user)) * 100))
    }

    async fn hold() -> anyhow::Result<()> {
        let (hold, wanted) = watch::channel(false);
        // As if odial switched the dial itself, so that also the click of a tap is stopped.
        let switch = watch::channel(None).1;
        let holding =
            tokio::spawn(pointer::follow(pointer::start(MouseHook::new)?, wanted, switch));
        hold.send_replace(true);
        println!("the pointer is held for {HOLD_TIME:?}");
        sleep(HOLD_TIME / 2).await;
        println!("now one step of the wheel and one middle click");
        send(MOUSEEVENTF_WHEEL, STEP)?;
        send(MOUSEEVENTF_MIDDLEDOWN, 0)?;
        send(MOUSEEVENTF_MIDDLEUP, 0)?;
        sleep(HOLD_TIME / 2).await;
        drop(hold);
        holding.await?;
        println!("the pointer is free");
        Ok(())
    }

    fn send(kind: MOUSE_EVENT_FLAGS, data: u32) -> io::Result<()> {
        let event =
            MOUSEINPUT { mouseData: data, dwFlags: kind, dwExtraInfo: MARK, ..Default::default() };
        let input = INPUT { r#type: INPUT_MOUSE, Anonymous: INPUT_0 { mi: event } };
        // SAFETY: the size is that of the only event.
        let sent = unsafe { SendInput(&[input], size_of::<INPUT>() as i32) };
        if sent == 1 { Ok(()) } else { Err(io::Error::last_os_error()) }
    }
}
