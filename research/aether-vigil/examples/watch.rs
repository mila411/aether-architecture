#![forbid(unsafe_code)]
#[path = "watch/long.rs"]
mod long;
#[path = "watch/physics.rs"]
mod physics;
#[path = "watch/starting.rs"]
mod starting;
#[path = "watch/stream.rs"]
mod stream;
fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("wake") => starting::wake(),
        Some("orders") => starting::orders(),
        Some("motion") => starting::motion(),
        Some("beats") => physics::beats(),
        Some("mechanics") => physics::mechanics(),
        Some("phase_scan") => physics::phase_scan(),
        Some("cost") => physics::cost(),
        Some("prefixes") => stream::prefixes(),
        Some("words") => stream::words(),
        Some("background") => stream::background(),
        Some("jitter") => long::jitter(),
        Some("strings") => long::strings(),
        _ => {
            eprintln!("choose a table from docs/vigil/README.md");
            std::process::exit(2)
        }
    }
}
