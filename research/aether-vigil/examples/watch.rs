#![forbid(unsafe_code)]
#[path = "watch/ball.rs"]
mod ball;
#[path = "watch/circulation.rs"]
mod circulation;
#[path = "watch/duo.rs"]
mod duo;
#[path = "watch/long.rs"]
mod long;
#[path = "watch/network.rs"]
mod network;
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
        Some("cover") => ball::cover(),
        Some("edges") => ball::edges(),
        Some("spring") => circulation::spring(),
        Some("orbit") => circulation::orbit(),
        Some("returns") => network::returns(),
        Some("paths") => network::paths(),
        Some("aperture") => network::aperture(),
        Some("pairs") => network::pairs(),
        Some("duet") => duo::duet(),
        Some("dialogue") => duo::dialogue(),
        _ => {
            eprintln!("choose a table from docs/vigil/README.md");
            std::process::exit(2)
        }
    }
}
