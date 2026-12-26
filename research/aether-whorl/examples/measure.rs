#![forbid(unsafe_code)]
//! Rebuild a single table on stdout. Physical trials take no observations
//! as inputs. The optional process replay requires the two local binaries.
mod clients;
mod exits;
mod motion;

use aether_whorl::{light::Past, Pair};

fn mark(t: Option<f64>) -> String {
    t.map_or("NA".into(), |v| format!("{v:.11}"))
}
fn label(p: Past) -> &'static str {
    match p {
        Past::Positive => "plus",
        Past::Negative => "minus",
        _ => unreachable!(),
    }
}
fn event(v: Pair) -> &'static str {
    match (v.0 > 1., v.1 > 1.) {
        (true, false) => "sum",
        (false, true) => "difference",
        (false, false) => "none",
        _ => "both",
    }
}
fn main() {
    let a = std::env::args().skip(1).collect::<Vec<_>>();
    assert_eq!(a.len(), 1);
    match a[0].as_str() {
        "runs" => motion::runs(),
        "trace" => motion::trace(),
        "bodies" => motion::bodies(),
        "compare" => motion::compare(),
        "map" => motion::map(256),
        "map-fine" => motion::map(512),
        "bounds" => motion::bounds(),
        "release" => exits::release(),
        "loads" => exits::loads(),
        "road" => exits::road(),
        "residue" => exits::residue(),
        "errors" => exits::errors(),
        "receipts" => exits::receipts(),
        "delivery" => clients::receipts(false),
        "native" => clients::receipts(true),
        _ => panic!("expected a table listed in docs/whorl/README.md"),
    }
}
