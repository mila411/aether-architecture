#![forbid(unsafe_code)]
mod local;
mod populations;
mod ports;
mod reactions;
mod readings;
mod sectors;
mod transport;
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
        Some("paths") => ports::paths(),
        Some("wires") => ports::wires(false),
        Some("wires-native") => ports::wires(true),
        Some("readers") => ports::readers(false),
        Some("readers-native") => ports::readers(true),
        Some("shells") => sectors::shells(),
        Some("widths") => sectors::widths(),
        Some("pairing") => sectors::pairing(),
        Some("drawings") => sectors::drawings(),
        Some("lamps") => ports::lamps(false),
        Some("lamps-native") => ports::lamps(true),
        Some("retention") => readings::retention(),
        Some("delay") => readings::delay(),
        Some("selection") => readings::selection(),
        Some("travel") => sectors::travel(),
        Some("dipoles") => sectors::dipoles(),
        Some("scans") => reactions::scans(),
        Some("bridge") => transport::bridge(),
        Some("encounters") => transport::encounters(),
        Some("continuous") => transport::continuous(),
        Some("trough") => transport::trough(),
        Some("contacts") => local::contacts(),
        Some("asynchronous") => local::asynchronous(),
        _ => {
            eprintln!("unknown measurement");
            std::process::exit(2);
        }
    }
}
