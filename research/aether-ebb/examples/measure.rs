#![forbid(unsafe_code)]
//! Laboratory programmes. No intervention, deadline or scoring rule
//! in this target is linked to the running medium.
mod survey;
fn main() {
    let mut args = std::env::args().skip(1);
    match args.next().as_deref() {
        Some("shapes") => survey::shapes(),
        _ => panic!("unknown table"),
    }
    assert!(args.next().is_none());
}
