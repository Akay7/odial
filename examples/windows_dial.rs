//! Tries the touchpad, the light, the keys and the commands of odial on Windows.
//!
//! `cargo run --example windows_dial -- MODE`, see `--help`. `describe`, `record` and `touches`
//! only read. The others switch the light, press keys, change the brightness or start programs.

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
    use std::fmt::Write;
    use std::fs;
    use std::io;
    use std::path::{Path, PathBuf};
    use std::sync::{Arc, mpsc};
    use std::time::{Duration, Instant};

    use anyhow::Context;
    use clap::Parser;
    use odial::config::{Config, Profile};
    use odial::daemon::{Inputs, Machine, Presence, Standing, Touches, operate};
    use odial::dial::{Dial, Effect};
    use odial::setup::{Setup, Sources};
    use odial::windows::desktop::Desktop;
    use odial::windows::devices::{Devices, Light};
    use odial::windows::modifiers::Modifiers;
    use odial::windows::output::Output;
    use odial::windows::reports::Description;
    use odial::windows::touchpad::{Device, TouchReader, choose, input, list};
    use tokio::sync::watch;
    use tokio::time::{sleep, timeout};
    use windows::Win32::Devices::HumanInterfaceDevice::{
        HIDP_CAPS, HIDP_VALUE_CAPS, HidP_GetCaps, HidP_GetValueCaps, HidP_Input,
        HidP_SetUsageValue, HidP_SetUsageValueArray, PHIDP_PREPARSED_DATA,
    };

    /// Fields that only the maker of the touchpad knows are on this page.
    const MAKER: u16 = 0xff01;

    #[derive(Parser)]
    enum Mode {
        /// Save what Windows knows about the reports of the touchpad
        Describe { file: PathBuf },
        /// Save the reports of at most ten seconds, without the fields that only the maker knows
        Record {
            file: PathBuf,
            #[arg(default_value_t = 10, value_parser = clap::value_parser!(u64).range(1..=10))]
            seconds: u64,
        },
        /// Print touches
        Touches {
            #[arg(default_value_t = 20)]
            seconds: u64,
        },
        /// Switch the light on and off
        Light,
        /// Do something after three seconds, as in the configuration: "{ keys = ['KEY_A'] }"
        Act { action: String },
        /// Be the dial, but without the active window and without a picture
        Dial {
            #[arg(default_value_t = 60)]
            seconds: u64,
            /// Instead of the built-in configuration
            config: Option<PathBuf>,
        },
    }

    pub async fn main() -> anyhow::Result<()> {
        tracing_subscriber::fmt().with_env_filter("odial=debug").init();
        let mode = Mode::parse();
        let touchpad = choose(list()?).context("no ASUS touchpad found")?;
        let data = touchpad.description()?;
        match mode {
            Mode::Describe { file } => fs::write(file, data)?,
            Mode::Record { file, seconds } => {
                record(&touchpad, &data, &file, Duration::from_secs(seconds)).await?;
            }
            Mode::Touches { seconds } => {
                let reader = TouchReader::new(&touchpad, Description::new(&data)?, || {})?;
                print(reader, Duration::from_secs(seconds)).await?;
            }
            Mode::Light => {
                let length = Description::new(&data)?.feature_length();
                let light = Light::open(Path::new(&touchpad.path), length)?;
                for is_on in [true, false, true, false] {
                    println!("{}", if is_on { "on" } else { "off" });
                    light.set(is_on)?;
                    sleep(Duration::from_secs(2)).await;
                }
            }
            Mode::Act { action } => act(&action).await?,
            Mode::Dial { seconds, config } => {
                run_dial(config.as_deref(), Duration::from_secs(seconds)).await?;
            }
        }
        Ok(())
    }

    async fn print(mut touches: TouchReader, time: Duration) -> anyhow::Result<()> {
        println!("up to {:?}, for {time:?}", touches.far_corner());
        let start = Instant::now();
        let printing = async {
            loop {
                for touch in touches.next().await? {
                    println!("{:6} ms {touch:?}", start.elapsed().as_millis());
                }
            }
        };
        timeout(time, printing).await.unwrap_or(Ok(()))
    }

    /// Each line has the time in milliseconds and the bytes of one report.
    async fn record(
        touchpad: &Device,
        description: &[u8],
        file: &Path,
        time: Duration,
    ) -> anyhow::Result<()> {
        let (sender, inputs) = mpsc::channel();
        let start = Instant::now();
        let source = move |message| {
            let input = input(message)?;
            // Nobody takes it after the end.
            let _ = sender.send((start.elapsed(), input.clone()));
            Some(input)
        };
        let reader =
            TouchReader::with_source(touchpad, Description::new(description)?, source, || {})?;
        print(reader, time).await?;

        let mut text = String::new();
        for (time, input) in inputs.try_iter().filter(|(_, input)| input.device == touchpad.handle)
        {
            for report in input.data.chunks_exact(input.size.max(1)) {
                let mut report = report.to_vec();
                clear_fields_of_the_maker(description, &mut report)?;
                write!(text, "{}", time.as_millis())?;
                report.iter().try_for_each(|byte| write!(text, " {byte:02x}"))?;
                text.push('\n');
            }
        }
        println!("{} reports", text.lines().count());
        Ok(fs::write(file, text)?)
    }

    /// Nobody can say what they tell about the finger.
    fn clear_fields_of_the_maker(description: &[u8], report: &mut [u8]) -> anyhow::Result<()> {
        // Not bytes, because of the alignment.
        let mut data = vec![0_u64; description.len().div_ceil(8)];
        for (to, from) in data.iter_mut().zip(description.chunks(8)) {
            let mut bytes = [0; 8];
            bytes[..from.len()].copy_from_slice(from);
            *to = u64::from_ne_bytes(bytes);
        }
        let how = PHIDP_PREPARSED_DATA(data.as_ptr() as isize);
        let mut caps = HIDP_CAPS::default();
        // SAFETY: the description is from Windows, and lives as long as `data`. This is the same
        // for all calls here.
        unsafe { HidP_GetCaps(how, &mut caps) }.ok()?;
        let mut count = caps.NumberInputValueCaps;
        let mut fields = vec![HIDP_VALUE_CAPS::default(); count.into()];
        // SAFETY: the list has room for `count` fields.
        unsafe { HidP_GetValueCaps(HidP_Input, fields.as_mut_ptr(), &mut count, how) }.ok()?;
        for field in fields.iter().filter(|field| field.UsagePage == MAKER) {
            if Some(&field.ReportID) != report.first() {
                continue;
            }
            // SAFETY: it is a single usage if it is not a range, and that is then the first one.
            let (first, last) = unsafe {
                if field.IsRange != 0 {
                    (field.Anonymous.Range.UsageMin, field.Anonymous.Range.UsageMax)
                } else {
                    (field.Anonymous.NotRange.Usage, field.Anonymous.NotRange.Usage)
                }
            };
            let part = Some(field.LinkCollection);
            for usage in first..=last {
                // SAFETY: as above.
                unsafe {
                    if field.ReportCount > 1 {
                        let bits = usize::from(field.BitSize) * usize::from(field.ReportCount);
                        let zeros = vec![0; bits.div_ceil(8)];
                        HidP_SetUsageValueArray(HidP_Input, MAKER, part, usage, &zeros, how, report)
                    } else {
                        HidP_SetUsageValue(HidP_Input, MAKER, part, usage, 0, how, report)
                    }
                }
                .ok()?;
            }
        }
        Ok(())
    }

    async fn act(action: &str) -> anyhow::Result<()> {
        let config = format!("[[default.function]]\ntitle = \"Try\"\npress = {action}");
        let config = Config::parse(&config)?;
        let action = config.default.functions[0].press.as_ref().context("nothing to do")?;
        let mut output = Output::new();
        output.offer(&config)?;
        println!("in three seconds: {action:?}");
        sleep(Duration::from_secs(3)).await;
        output.perform(action)?;
        // For the end of a command, and for the brightness, which has a thread of its own
        sleep(Duration::from_secs(2)).await;
        Ok(())
    }

    async fn run_dial(config: Option<&Path>, time: Duration) -> anyhow::Result<()> {
        let config = Config::parse(&config.map_or(Ok(String::new()), fs::read_to_string)?)?;
        let devices = Devices::open()?;
        let id = (devices.touchpad.vendor, devices.touchpad.product);
        let setup = Setup::new(config.clone(), id, false)?;
        let devices = devices.check(false)?;
        let (_sources, setups) = Sources::new(setup.clone());
        let desktop = Desktop::connect(&devices.touchpad, setups.clone()).await?;
        let (mut touches, output, light) = devices.start(&desktop)?;
        let settings = config.settings.clone();
        let profile = Arc::new(config.default.clone());
        let dial = Dial::new(settings, setup.layout, touches.far_corner(), profile);
        let mut hardware = Hardware { config, output, light };
        let windows = desktop.windows.clone();
        println!("swipe from the corner icon to the centre; it ends after {time:?}");
        // Only the gestures of odial itself switch the dial here.
        let (_switch, switch) = watch::channel(None);
        let inputs = Inputs { setups, windows, switch };
        let mut keys = Modifiers::new();
        operate(inputs, dial, &mut touches, &mut keys, &mut Always, &mut hardware, sleep(time))
            .await?;
        desktop.close().await;
        Ok(())
    }

    /// Whoever starts this example is at the screen.
    struct Always;

    impl Presence for Always {
        async fn changed(&mut self) -> io::Result<()> {
            std::future::pending().await
        }

        async fn check(&mut self) -> io::Result<Standing> {
            Ok(Standing::Here)
        }
    }

    struct Hardware {
        config: Config,
        output: Output,
        light: Option<Light>,
    }

    impl Machine for Hardware {
        fn use_profile(&mut self, _profile: &Arc<Profile>) {}

        fn arrive(&mut self) -> io::Result<()> {
            self.output.offer(&self.config)
        }

        fn use_config(&mut self, config: &Config) {
            self.config = config.clone();
        }

        fn renew(&mut self) -> io::Result<()> {
            self.output.offer(&self.config)
        }

        fn leave(&mut self) -> io::Result<()> {
            Ok(())
        }

        fn perform(&mut self, effect: Effect) -> io::Result<()> {
            println!("{effect:?}");
            match (effect, &self.light) {
                (Effect::Switch(is_on), Some(light)) => light.set(is_on),
                (Effect::Run(action), _) => self.output.perform(&action),
                _ => Ok(()),
            }
        }

        fn use_front(&mut self, _: bool) {}

        fn use_keys(&mut self, _: bool) {}

        fn is_settings_open(&mut self) -> bool {
            false
        }
    }
}
