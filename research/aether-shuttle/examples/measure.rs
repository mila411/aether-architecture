#![forbid(unsafe_code)]
//! Write one reproducible table to standard output. Choose a fresh path.
use std::env;
mod clocks;
mod echoes;
mod native;
fn num(x: Option<f64>) -> String {
    x.map(|v| format!("{v:.10}")).unwrap_or_else(|| "NA".into())
}
fn main() {
    match env::args().nth(1).as_deref() {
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
