#![forbid(unsafe_code)]
use aether_kindling::{optics::*, *};
#[path = "measure/heat.rs"]
mod heat;

fn main() {
    match std::env::args().nth(1).as_deref().unwrap_or("") {
        "thermal" => heat::thermal(),
        "seams" => heat::seams(),
        "repeat" => heat::repeat(false),
        "calibrate" => heat::repeat(true),
        "reuse" => heat::reuse(),
        _ => {
            eprintln!("Choose a table listed in docs/kindling/README.md");
            std::process::exit(2)
        }
    }
}
