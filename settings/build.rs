#[path = "../packaging/windows/resources.rs"]
mod resources;

fn main() {
    resources::build_in("odial-settings", "odial settings", "..");
}
