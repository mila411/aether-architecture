//! Reproducible controls for the second phase. Unlike the operating
//! instrument, this laboratory may copy a state and inspect its interior.
#[path = "ether_world/archive.rs"]
mod archive;
#[path = "ether_world/cross.rs"]
mod cross;
#[path = "ether_world/glow.rs"]
mod glow;
#[path = "ether_world/light.rs"]
mod light;
#[path = "ether_world/mesh.rs"]
mod mesh;
#[path = "ether_world/ring.rs"]
mod ring;

type Result<T = ()> = std::result::Result<T, &'static str>;

fn main() -> Result {
    match std::env::args().nth(1).as_deref() {
        Some("interface") => light::interface(),
        Some("drift") => light::drift(),
        Some("timing") => cross::timing(),
        Some("cross") => cross::check(),
        Some("dark") => cross::dark(),
        Some("glow") => glow::measure(),
        Some("sheet") => mesh::sheet(),
        Some("mesh") => mesh::limits(),
        Some("growth") => archive::sheet(false),
        Some("birth") => archive::sheet(true),
        Some("cycle") => archive::cycle(),
        Some("free") => archive::free(),
        Some("assumptions") => ring::assumptions(),
        Some("controls") => ring::controls(),
        Some("series") => ring::series(),
        Some("traces") => ring::traces(),
        _ => Err("use growth, birth, free, cycle, interface, drift, dark, cross, glow, timing, controls, series, traces, assumptions, mesh or sheet"),
    }
}
