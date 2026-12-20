#![forbid(unsafe_code)]
//! The measurement layer may see times and ledgers. No classification
//! is an argument to the physics.
mod pairs;
mod solo;

fn main() {
    let name = std::env::args().nth(1).unwrap_or_default();
    match name.as_str() {
        "pairs" => pairs::grid(),
        "controls" => pairs::controls(),
        "ports" => pairs::history(true),
        "trajectory" => pairs::history(false),
        "schedules" => pairs::schedules(),
        "solo" => solo::run(),
        _ => {
            eprintln!("choose controls, ports, trajectory, schedules, pairs, solo");
            std::process::exit(1);
        }
    }
}
