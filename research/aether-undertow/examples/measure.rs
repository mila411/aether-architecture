#![forbid(unsafe_code)]
mod bend;
mod clients;
mod contact;
mod exchange;
mod optics;
mod rotations;
mod weights;
fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("launches") => optics::launches(),
        Some("field") => optics::field(),
        Some("bridge") => optics::bridge(),
        Some("restart") => optics::restart(),
        Some("histogram") => optics::histogram(),
        Some("finite") => optics::finite(),
        Some("aperture") => optics::aperture(),
        Some("powers") => weights::powers(),
        Some("weight") => weights::weight(),
        Some("flows") => contact::flows(),
        Some("contact") => contact::contact(),
        Some("coherent") => contact::coherent(),
        Some("geometry") => contact::geometry(),
        Some("clock") => contact::clock(),
        Some("surface") => contact::surface(),
        Some("wires") => clients::wires(true),
        Some("inline") => clients::wires(false),
        Some("passages") => clients::passages(true),
        Some("direct") => clients::passages(false),
        Some("twins") => clients::twins(),
        Some("routed") => clients::routed(),
        Some("separation") => clients::separation(),
        Some("rotors") => rotations::rotors(),
        Some("convergence") => rotations::convergence(),
        Some("locations") => rotations::locations(),
        Some("aliases") => rotations::aliases(),
        Some("exchange") => exchange::measure(),
        Some("curves") => bend::curves(),
        Some("spread") => bend::spread(),
        Some("sphere") => bend::sphere(),
        _ => {
            eprintln!("choose launches, field, bridge, restart, histogram, finite, aperture, powers, weight, flows, contact, coherent, geometry, clock, surface, wires, inline, passages, direct, twins, routed, separation, rotors, convergence, locations, aliases, curves, spread, sphere, exchange");
            std::process::exit(2)
        }
    }
}
