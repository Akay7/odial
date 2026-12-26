//! For the `build.rs` of each crate: what Windows wants to find in the file of a program. There
//! is nothing to do for Linux.

use std::env;
use std::path::Path;

/// Builds the manifest, the icon and the version information into `program`. Windows shows
/// `name` for it, such as in the Task Manager. `root` is the way to the folder of the workspace.
pub fn build_in(program: &str, name: &str, root: &str) {
    println!("cargo::rerun-if-changed=build.rs");
    if env::var("CARGO_CFG_TARGET_OS").is_ok_and(|system| system != "windows") {
        return;
    }
    let folder = env::var("CARGO_MANIFEST_DIR").expect("Cargo sets it");
    let root = Path::new(&folder).join(root);
    let manifest = root.join("dist/windows.manifest");
    let icon = root.join("dist/odial.ico");
    for file in [&manifest, &icon, &root.join("packaging/windows/resources.rs")] {
        println!("cargo::rerun-if-changed={}", file.display());
    }
    println!("cargo::rustc-link-arg-bins=/MANIFEST:EMBED");
    println!("cargo::rustc-link-arg-bins=/MANIFESTINPUT:{}", manifest.display());
    describe(program, name, &icon);
}

#[cfg(windows)]
fn describe(program: &str, name: &str, icon: &Path) {
    let mut resource = winresource::WindowsResource::new();
    resource.set_icon(icon.to_str().expect("the folder has a name in Unicode"));
    resource.set("FileDescription", name).set("ProductName", "odial").set("CompanyName", "odial");
    resource.set("OriginalFilename", &format!("{program}.exe"));
    resource.compile_for(program).expect("the resource compiler of the Windows SDK is needed");
}

/// Other systems have no compiler for this. It is enough to check the code there.
#[cfg(not(windows))]
fn describe(_: &str, _: &str, _: &Path) {
    println!("cargo::warning=the program gets no icon and no version, because this is not Windows");
}
