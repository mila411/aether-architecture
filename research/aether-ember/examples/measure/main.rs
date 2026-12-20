#![forbid(unsafe_code)]
//! The measurement layer may see times and ledgers. No classification
//! is an argument to the physics.
mod barrier;
mod birth;
mod circuit;
mod device;
mod dial;
mod donor;
mod legacy;
mod pairs;
mod rings;
mod solo;
mod tune;

fn main() {
    let name = std::env::args().nth(1).unwrap_or_default();
    match name.as_str() {
        "pairs" => pairs::grid(),
        "controls" => pairs::controls(),
        "ports" => pairs::history(true),
        "trajectory" => pairs::history(false),
        "schedules" => pairs::schedules(),
        "rings" => rings::run(),
        "tuning" => tune::run(),
        "joined" => rings::joined(),
        "dial" => dial::run(),
        "barrier" => barrier::run(),
        "device" => device::cases(),
        "widths" => device::widths(),
        "light" => device::light(),
        "charges" => device::charges(),
        "birth" => birth::run(),
        "circuit" => circuit::run(false),
        "feedback" => circuit::run(true),
        "onset" => circuit::onset(),
        "donor" => donor::run(),
        "handoff" => legacy::run(false),
        "tap_delay" => legacy::run(true),
        "solo" => solo::run(),
        _ => {
            eprintln!(
                "choose handoff, tap_delay, donor, onset, circuit, feedback, birth, charges, device, widths, light, barrier, dial, joined, tuning, rings, controls, ports, trajectory, schedules, pairs, solo"
            );
            std::process::exit(1);
        }
    }
}
