//! Prints the touchpad odial would use. Reads only.

#[cfg(target_os = "linux")]
fn main() -> std::io::Result<()> {
    linux::main()
}

#[cfg(not(target_os = "linux"))]
fn main() {
    println!("This example is only for Linux.");
}

#[cfg(target_os = "linux")]
mod linux {
    use std::path::Path;

    use odial::linux::touchpad::{SYS_CLASS_INPUT, TouchReader, find, open};

    #[tokio::main(flavor = "current_thread")]
    pub async fn main() -> std::io::Result<()> {
        let touchpad = find(Path::new(SYS_CLASS_INPUT))?;
        println!("{touchpad:#?}");
        if let Some(touchpad) = touchpad {
            println!("{:?}", TouchReader::new(open(&touchpad.event)?)?.far_corner());
        }
        Ok(())
    }
}
