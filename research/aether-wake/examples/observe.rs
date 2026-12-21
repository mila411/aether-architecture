#![forbid(unsafe_code)]
#[path = "observe/challenge.rs"]
mod challenge;
#[path = "observe/jobs.rs"]
mod jobs;
#[path = "observe/optical.rs"]
mod optical;
#[path = "observe/order.rs"]
mod order;
#[path = "observe/physics.rs"]
mod physics;
#[path = "observe/plates.rs"]
mod plates;
#[path = "observe/residue.rs"]
mod residue;
#[path = "observe/stability.rs"]
mod stability;
#[path = "observe/transfer.rs"]
mod transfer;
fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("paths") => physics::paths(false),
        Some("field") => physics::paths(true),
        Some("onset") => physics::onset(),
        Some("addition") => physics::addition(),
        Some("balanced") => physics::balanced_masks(),
        Some("modes") => stability::modes(),
        Some("rest") => stability::rest(),
        Some("wakes") => stability::wakes(),
        Some("words12") => optical::words12(),
        Some("lengths") => optical::lengths(),
        Some("optics") => optical::optics(),
        Some("larger") => optical::larger(),
        Some("horizon") => optical::horizon(),
        Some("cascade") => transfer::cascade(),
        Some("guide") => transfer::guide(),
        Some("inherit") => jobs::inherit(),
        Some("exposure") => jobs::exposure(),
        Some("ordering") => order::ordering(),
        Some("withdrawals") => challenge::withdrawals(),
        Some("prices") => challenge::prices(),
        Some("suffix") => challenge::suffix(),
        Some("plates") => plates::plates(),
        Some("twins") => plates::twins(),
        Some("jitter") => transfer::jitter(),
        Some("residue") => residue::residue(),
        Some("norms") => residue::norms(),
        Some("joint") => residue::joint(),
        _ => {
            eprintln!("choose a table in docs/wake/README.md");
            std::process::exit(2)
        }
    }
}
