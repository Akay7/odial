//! Prints the class and executable of the active window for a few seconds (KDE Plasma).

use std::time::Duration;

use odial::kde;
use zbus::connection::Builder;

#[tokio::main(flavor = "current_thread")]
async fn main() -> zbus::Result<()> {
    let (connection, mut windows) = kde::connect(Builder::session()).await?;
    kde::claim_name(&connection).await?;
    let script = std::env::temp_dir().join(format!("odial-example-{}.js", std::process::id()));
    kde::load_script(&connection, &script).await?;
    let end = tokio::time::Instant::now() + Duration::from_secs(3);
    while let Ok(Ok(())) = tokio::time::timeout_at(end, windows.changed()).await {
        let window = windows.borrow_and_update().clone();
        println!("class {:?}, executable {:?}", window.class, window.executable);
    }
    kde::unload_script(&connection, &script).await
}
