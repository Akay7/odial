//! Checks that one open `/dev/uinput` can make a second virtual device after the first is gone,
//! which odial needs for a new key in a reloaded configuration. Presses nothing.
//!
//! Needs access to `/dev/uinput`, so build it first and then run it as root:
//! `cargo build --example uinput_reuse && sudo target/debug/examples/uinput_reuse`

#[cfg(target_os = "linux")]
fn main() -> anyhow::Result<()> {
    linux::main()
}

#[cfg(not(target_os = "linux"))]
fn main() {
    println!("This example is only for Linux.");
}

#[cfg(target_os = "linux")]
mod linux {
    use std::path::{Path, PathBuf};
    use std::thread::sleep;
    use std::time::Duration;
    use std::{fs, io};

    use anyhow::{Context, ensure};
    use evdev::KeyCode;
    use odial::config::Config;
    use odial::linux::output::{self, Output};

    const NAME: &str = "odial DialPad";

    pub fn main() -> anyhow::Result<()> {
        let config = |key: &str| {
            Config::parse(&format!(
                "[[default.function]]\ntitle = \"Test\"\npress = {{ keys = [\"{key}\"] }}"
            ))
        };
        // A running odial has one of its own.
        let others = devices()?;
        let mut output = Output::new(output::open().context("cannot open /dev/uinput")?);

        output.offer(&config("KEY_F13")?).context("cannot create the first device")?;
        let first = the_new_one(&others)?;
        ensure!(offers(&first, KeyCode::KEY_F13)?, "the first device lacks its key");
        println!("first device:  {}", first.display());

        output.offer(&config("KEY_F13")?)?;
        ensure!(the_new_one(&others)? == first, "it was replaced although no key was missing");

        output.offer(&config("KEY_F14")?).context("cannot create the second device")?;
        let second = the_new_one(&others)?;
        ensure!(second != first, "the first device is still there");
        ensure!(offers(&second, KeyCode::KEY_F14)?, "the second device lacks its key");
        println!("second device: {}", second.display());

        drop(output);
        sleep(Duration::from_millis(200));
        ensure!(devices()? == others, "a device was left behind");
        println!("OK: one open /dev/uinput can make several devices, one after the other");
        Ok(())
    }

    /// The devices with odial's name, as directories in /sys.
    fn devices() -> io::Result<Vec<PathBuf>> {
        let mut found = Vec::new();
        for entry in fs::read_dir("/sys/class/input")? {
            let path = entry?.path();
            let name = fs::read_to_string(path.join("name")).unwrap_or_default();
            if name.trim_end() == NAME {
                found.push(path);
            }
        }
        found.sort();
        Ok(found)
    }

    fn the_new_one(others: &[PathBuf]) -> anyhow::Result<PathBuf> {
        let mut new = devices()?;
        new.retain(|path| !others.contains(path));
        ensure!(new.len() == 1, "expected one new device, found {new:?}");
        Ok(new.remove(0))
    }

    fn offers(device: &Path, key: KeyCode) -> anyhow::Result<bool> {
        // Groups of 64 bits in hexadecimal, the highest first.
        let text = fs::read_to_string(device.join("capabilities/key"))?;
        let group = text.split_whitespace().rev().nth(usize::from(key.0 / 64)).unwrap_or("0");
        Ok(u64::from_str_radix(group, 16)? >> (key.0 % 64) & 1 == 1)
    }
}
