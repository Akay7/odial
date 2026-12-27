//! Prints the class and executable of the active window for a few seconds (KDE Plasma).

#[cfg(target_os = "linux")]
fn main() -> zbus::Result<()> {
    linux::main()
}

#[cfg(not(target_os = "linux"))]
fn main() {
    println!("This example is only for Linux.");
}

#[cfg(target_os = "linux")]
mod linux {
    use std::sync::Arc;
    use std::time::Duration;

    use odial::config::Config;
    use odial::linux::kde;
    use odial::setup::Setup;
    use tokio::sync::watch;
    use zbus::connection::Builder;

    #[tokio::main(flavor = "current_thread")]
    pub async fn main() -> zbus::Result<()> {
        // Only the menus for the settings window would need the right ones.
        let config = Config::parse("").expect("the defaults are valid");
        let setup = Setup::new(config, (0x2808, 0x0357), true).expect("the touchpad is known");
        let (_setups, setups) = watch::channel(Arc::new(setup));
        let (connection, reports) = kde::connect(Builder::session(), setups).await?;
        let mut windows = reports.windows;
        kde::claim_name(&connection).await?;
        let script = std::env::temp_dir().join(format!("odial-example-{}.js", std::process::id()));
        kde::load_script(&connection, &script).await?;
        let end = tokio::time::Instant::now() + Duration::from_secs(3);
        while let Ok(Ok(())) = tokio::time::timeout_at(end, windows.changed()).await {
            let window = windows.borrow_and_update().window.clone();
            println!("class {:?}, executable {:?}", window.class, window.executable);
        }
        kde::unload_script(&connection, &script).await
    }
}
