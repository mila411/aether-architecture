#![forbid(unsafe_code)]
#[path = "observe/physics.rs"]
mod physics;
fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("paths") => physics::paths(false),
        Some("field") => physics::paths(true),
        Some("onset") => physics::onset(),
        Some("addition") => physics::addition(),
        Some("balanced") => physics::balanced_masks(),
        _ => {
            eprintln!("choose a table in docs/wake/README.md");
            std::process::exit(2)
        }
    }
}
