//! Prints the touchpad odial would use. Reads only.

use std::path::Path;

use odial::touchpad::{SYS_CLASS_INPUT, TouchReader, find, open};

#[tokio::main(flavor = "current_thread")]
async fn main() -> std::io::Result<()> {
    let touchpad = find(Path::new(SYS_CLASS_INPUT))?;
    println!("{touchpad:#?}");
    if let Some(touchpad) = touchpad {
        println!("width: {}", TouchReader::new(open(&touchpad.event)?)?.width());
    }
    Ok(())
}
