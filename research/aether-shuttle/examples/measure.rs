#![forbid(unsafe_code)]
//! Write one reproducible table to standard output. Choose a fresh path.
use std::env;
mod bridge;
mod clocks;
mod echoes;
mod native;
mod order;
mod races;
mod thermal;
fn num(x: Option<f64>) -> String {
    x.map(|v| format!("{v:.10}")).unwrap_or_else(|| "NA".into())
}
fn main() {
    match env::args().nth(1).as_deref() {
        Some("races") => races::races(),
        Some("film") => races::film(),
        Some("boundaries") => races::boundaries(),
        Some("decisions") => races::races_native(false),
        Some("processes") => races::races_native(true),
        Some("spans") => bridge::spans(),
        Some("collapse") => bridge::collapse(),
        Some("dark") => bridge::dark(),
        Some("copies") => bridge::copies(),
        Some("thresholds") => order::thresholds(),
        Some("order") => order::order(),
        Some("nulls") => order::nulls(),
        Some("thermal") => thermal::fitting(),
        Some("positions") => thermal::positions(),
        Some("rhythm") => clocks::rhythm(),
        Some("marks") => clocks::marks(),
        Some("glass") => clocks::glass(),
        Some("tipping") => echoes::tipping(),
        Some("echoes") => echoes::echoes(),
        Some("circuits") => echoes::circuits(),
        Some("adaptive") => echoes::adaptive(),
        Some("pairing") => echoes::pairing(),
        Some("delivery") => native::delivery(false),
        Some("native") => native::delivery(true),
        _ => {
            eprintln!("unknown table");
            std::process::exit(1)
        }
    }
}
