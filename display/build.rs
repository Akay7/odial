//! Builds the manifest into the program on Windows. On Linux there is nothing to do.

use std::env;
use std::path::Path;

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    if env::var("CARGO_CFG_TARGET_OS").is_ok_and(|system| system == "windows") {
        let folder = env::var("CARGO_MANIFEST_DIR").expect("Cargo sets it");
        let manifest = Path::new(&folder).join("../dist/windows.manifest");
        println!("cargo::rerun-if-changed={}", manifest.display());
        println!("cargo::rustc-link-arg-bins=/MANIFEST:EMBED");
        println!("cargo::rustc-link-arg-bins=/MANIFESTINPUT:{}", manifest.display());
    }
}
