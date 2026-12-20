#![forbid(unsafe_code)]
//! The measurement layer may see times and ledgers. No classification
//! is an argument to the physics.
mod solo;

fn main() {
    let name = std::env::args().nth(1).unwrap_or_default();
    match name.as_str() {
        "solo" => solo::run(),
        _ => {
            eprintln!("choose solo");
            std::process::exit(1);
        }
    }
}
