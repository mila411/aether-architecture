#![forbid(unsafe_code)]
//! The measurement layer may see times and ledgers. No classification
//! is an argument to the physics.
mod pairs;
mod solo;

fn main() {
    let name = std::env::args().nth(1).unwrap_or_default();
    match name.as_str() {
        "pairs" => pairs::grid(),
        "solo" => solo::run(),
        _ => {
            eprintln!("choose pairs, solo");
            std::process::exit(1);
        }
    }
}
