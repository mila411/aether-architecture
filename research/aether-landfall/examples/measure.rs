#![forbid(unsafe_code)]
//! The laboratory. Nothing here is linked into the operating program.
mod closed;
mod crossing;
mod early;
mod inherit;
mod load;
mod mixing;
mod radiance;
mod tide;
mod witness;

fn main() {
    let mut args = std::env::args().skip(1);
    match args.next().as_deref() {
        Some("crossings") => crossing::crossings(),
        Some("names") => crossing::names(),
        Some("events") => crossing::events(),
        Some("report") => crossing::report(),
        Some("cycles") => crossing::cycles(),
        Some("exchange") => crossing::exchange(),
        Some("focus") => mixing::focus(),
        Some("census") => mixing::census(),
        Some("questions") => mixing::questions(),
        Some("gas") => mixing::gas(),
        Some("early") => early::early(),
        Some("bounds") => load::bounds(),
        Some("loads") => load::loads(),
        Some("breaks") => load::breaks(),
        Some("paths") => load::paths(),
        Some("chances") => radiance::chances(),
        Some("faint") => radiance::faint(),
        Some("drift") => radiance::drift(),
        Some("selection") => witness::selection(),
        Some("trace") => witness::trace(),
        Some("inline") => witness::processes(false),
        Some("processes") => witness::processes(true),
        Some("collector") => inherit::collector(),
        Some("transfer") => inherit::transfer(),
        Some("five") => closed::five(),
        Some("company") => closed::company(),
        Some("closed") => closed::closed(),
        Some("trials") => closed::trials(),
        Some("tolerance") => closed::tolerance(),
        Some("delayed") => closed::delayed(),
        Some("prices") => closed::prices(),
        Some("tide") => tide::tide(),
        Some("renewals") => tide::renewals(false),
        Some("dark") => tide::renewals(true),
        Some("vanishing") => tide::vanishing(),
        _ => panic!("unknown measurement"),
    }
    assert!(args.next().is_none());
}

fn close(x: f64, y: f64) {
    assert!(
        (x - y).abs() <= 2e-11 * (1.0 + x.abs()),
        "energy or value {x} vs {y}"
    );
}

fn flag(b: bool) -> usize {
    usize::from(b)
}
