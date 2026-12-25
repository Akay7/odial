//! The light that shows the dial on the touchpad.

const UNLOCK: u8 = 0x60;
const LOCK: u8 = 0x61;
const ACTIVATE: u8 = 0x01;
const DEACTIVATE: u8 = 0x00;

/// The feature reports that switch the light. The first byte is the report id.
pub fn reports(on: bool) -> [[u8; 5]; 2] {
    let commands = if on { [UNLOCK, ACTIVATE] } else { [LOCK, DEACTIVATE] };
    commands.map(|command| [0x0d, 0x14, 0x03, command, 0xad])
}
