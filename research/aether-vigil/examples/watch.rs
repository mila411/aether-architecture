#![forbid(unsafe_code)]
#[path = "watch/physics.rs"]
mod physics;
#[path = "watch/starting.rs"]
mod starting;
fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("wake") => starting::wake(),
        Some("orders") => starting::orders(),
        Some("motion") => starting::motion(),
        Some("beats") => physics::beats(),
        Some("mechanics") => physics::mechanics(),
        Some("phase_scan") => physics::phase_scan(),
        Some("cost") => physics::cost(),
        _ => {
            eprintln!("choose a table from docs/vigil/README.md");
            std::process::exit(2)
        }
    }
}
