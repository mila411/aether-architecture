#![forbid(unsafe_code)]
#[path = "watch/starting.rs"]
mod starting;
fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("wake") => starting::wake(),
        Some("orders") => starting::orders(),
        Some("motion") => starting::motion(),
        _ => {
            eprintln!("choose a table from docs/vigil/README.md");
            std::process::exit(2)
        }
    }
}
