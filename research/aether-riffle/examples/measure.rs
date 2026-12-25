#![forbid(unsafe_code)]
mod populations;
mod reactions;
fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("states") => populations::states(),
        Some("edges") => populations::edges(),
        Some("movie") => populations::movie(),
        Some("wait") => populations::wait(),
        Some("size") => populations::size(),
        Some("ancestry") => populations::ancestry(),
        Some("handed") => populations::handed(),
        Some("passage") => reactions::passage(),
        Some("products") => reactions::products(),
        Some("locations") => reactions::locations(),
        Some("windows") => reactions::windows(),
        _ => {
            eprintln!("unknown measurement");
            std::process::exit(2);
        }
    }
}
