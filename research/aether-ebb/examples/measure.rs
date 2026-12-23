#![forbid(unsafe_code)]
//! Laboratory programmes. No intervention, deadline or scoring rule
//! in this target is linked to the running medium.
mod clients;
mod survey;
fn main() {
    let mut args = std::env::args().skip(1);
    match args.next().as_deref() {
        Some("shapes") => survey::shapes(),
        Some("processes") => clients::compare(true),
        Some("inline") => clients::compare(false),
        _ => panic!("unknown table"),
    }
    assert!(args.next().is_none());
}
