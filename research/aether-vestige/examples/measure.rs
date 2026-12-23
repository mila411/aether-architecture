#![forbid(unsafe_code)]
//! Outside the world. No measurement in this binary goes back to a contact.
mod bench;

fn main() {
    let key = std::env::args().nth(1).expect("give a table name");
    match key.as_str() {
        "paths" | "episodes" | "intervene" | "routes" | "cuts" | "sparks" | "elsewhere"
        | "tied" | "local" => bench::causes(&key),
        "ask" => bench::ask(),
        "splice" => bench::splice(),
        "coupled" | "controls" | "window" | "pair" => bench::joined(&key),
        "junction" | "draws" | "scale" | "switches" | "repeat" => bench::twins(&key),
        "location" | "hold" | "rebuild" | "refine" | "routes_mesh" | "frontier" | "both"
        | "mesh" | "changes" | "soft" => bench::limits(&key),
        "phase" | "readers" | "match" => bench::phase(&key),
        _ => panic!("unknown table {key}"),
    }
}
