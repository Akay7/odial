//! The touchpad and its light.
// STAND-IN: `read-windows-touchpad` replaces it. There is no touchpad, so `open` always fails,
// and nothing else here can exist.

use std::convert::Infallible;
use std::io;

use anyhow::bail;

use super::output::Output;
use crate::daemon::Touches;
use crate::touch::{Point, Touch};

pub struct Touchpad {
    pub vendor: u16,
    pub product: u16,
}

/// The devices, opened before anything is known about the configuration. Errors wait until it
/// is clear that they matter.
pub struct Devices {
    pub touchpad: Touchpad,
    never: Infallible,
}

impl Devices {
    pub fn open() -> anyhow::Result<Self> {
        bail!("no ASUS touchpad found")
    }

    /// Fails if odial cannot do without what is missing.
    pub fn check(self, _installed: bool) -> anyhow::Result<Usable> {
        match self.never {}
    }
}

/// Devices that are enough for the dial.
pub struct Usable {
    pub touchpad: Touchpad,
    never: Infallible,
}

impl Usable {
    /// Must be called within a Tokio runtime.
    pub fn start(self) -> anyhow::Result<(TouchReader, Output, Option<Light>)> {
        match self.never {}
    }
}

/// Reads touches from the touchpad.
pub struct TouchReader(Infallible);

impl TouchReader {
    /// The largest position, at the bottom right.
    pub fn far_corner(&self) -> Point {
        match self.0 {}
    }
}

impl Touches for TouchReader {
    async fn next(&mut self) -> io::Result<Vec<Touch>> {
        match self.0 {}
    }
}

/// The light that shows the dial on the touchpad.
pub struct Light(Infallible);

impl Light {
    pub fn set(&self, _on: bool) -> io::Result<()> {
        match self.0 {}
    }
}
