//! Shows the pictures of the dial one after the other on Windows, without odial.
//!
//! `cargo run -p odial-display --example views -- [SECONDS] [STYLE]`, with the time for each
//! picture. It touches neither the touchpad nor what odial has saved. The dial can be dragged,
//! and is at the same place the next time. It is gone at the end in every case.

#[cfg(target_os = "windows")]
fn main() -> anyhow::Result<()> {
    on_windows::main()
}

#[cfg(not(target_os = "windows"))]
fn main() {
    println!("This example is only for Windows.");
}

#[cfg(target_os = "windows")]
mod on_windows {
    use std::process;
    use std::thread;
    use std::time::Duration;

    use anyhow::{Context, bail};
    use clap::{Parser, ValueEnum, value_parser};
    use odial::config::{Display, Size, Style};
    use odial::windows::pipe::{self, Connection, Names, Program};
    use odial_display::platform::{self, OwnArguments};
    use odial_display::windows::receiver::Receiver;
    use serde_json::{Value, json};
    use tokio::time::sleep;

    /// For the start and the end, in addition to the time of the pictures.
    const REST: Duration = Duration::from_secs(10);

    #[derive(Parser)]
    struct Arguments {
        /// How long each picture is shown
        #[arg(default_value_t = 3, value_parser = value_parser!(u64).range(1..=60))]
        seconds: u64,
        #[arg(value_enum, default_value_t = Look::Windows)]
        style: Look,
        /// Smaller, as with `size = "compact"`
        #[arg(long)]
        compact: bool,
    }

    #[derive(Clone, Copy, ValueEnum)]
    enum Look {
        Windows,
        Classic,
    }

    pub fn main() -> anyhow::Result<()> {
        let arguments = Arguments::parse();
        let folder = std::env::temp_dir().join("odial-views");
        // SAFETY: there is no other thread yet.
        unsafe { std::env::set_var("LOCALAPPDATA", &folder) };

        let pictures = pictures();
        let time = Duration::from_secs(arguments.seconds);
        let limit = time * u32::try_from(pictures.len())? + REST;
        thread::spawn(move || {
            thread::sleep(limit);
            eprintln!("The dial did not end by itself.");
            process::exit(1);
        });

        let prefix = format!("odial-views-{}", process::id());
        let names = Names { prefix, ..Names::own()? };
        let requests = Receiver::listen_on(&names);
        thread::spawn(move || {
            if let Err(error) = send(&names, &pictures, time) {
                eprintln!("{error:#}");
                process::exit(1);
            }
        });

        let display = Display {
            style: match arguments.style {
                Look::Windows => Style::Windows,
                Look::Classic => Style::Classic,
            },
            size: if arguments.compact { Size::Compact } else { Size::Normal },
            ..Display::default()
        };
        println!("The place of the dial is kept in {}.", folder.display());
        platform::run(OwnArguments {}, display, requests, || bail!("there is no configuration"))
    }

    /// What odial would send, with the names for the output.
    fn pictures() -> Vec<(&'static str, Value)> {
        let menu = |selected: Value| {
            json!({
                "enabled": true,
                "titles": ["Scroll", "Volume", "Brightness", "Undo and redo"],
                "icons": [
                    "rotation-allowed-symbolic.svg",
                    "audio-volume-medium-symbolic.svg",
                    "brightness-high.svg",
                    "edit-undo.svg",
                ],
                "selected": selected,
            })
        };
        let function = |title: &str, value: Value, unit: Value| json!({"enabled": true, "title": title, "value": value, "unit": unit});
        vec![
            ("menu", menu(Value::Null)),
            ("selected part", menu(json!(1))),
            ("value", function("Volume", json!("40"), json!("%"))),
            ("function without a value", function("Scroll", Value::Null, Value::Null)),
            ("pressed centre", json!({"enabled": true, "input": "center", "title": "Volume"})),
        ]
    }

    #[tokio::main(flavor = "current_thread")]
    async fn send(names: &Names, pictures: &[(&str, Value)], time: Duration) -> anyhow::Result<()> {
        let pipe = pipe::connect(names, Program::Display).await.context("no display")?;
        let mut odial = Connection::new(pipe, 1000);
        for (name, picture) in pictures {
            println!("{name}");
            odial.write(picture).await?;
            sleep(time).await;
        }
        odial.write(&json!({"enabled": false})).await?;
        sleep(Duration::from_millis(500)).await;
        odial.write(&json!({"type": "stop"})).await?;
        // The process ends as soon as the display has read it.
        odial.read().await?;
        Ok(())
    }
}
