#![forbid(unsafe_code)]
//! Laboratory programmes. No intervention, deadline or scoring rule
//! in this target is linked to the running medium.
mod action;
mod clients;
mod survey;
fn main() {
    let mut args = std::env::args().skip(1);
    match args.next().as_deref() {
        Some("shapes") => survey::shapes(),
        Some("processes") => clients::compare(true),
        Some("inline") => clients::compare(false),
        Some("action") => action::action(),
        Some("stillness") => action::stillness(),
        Some("budgets") => action::budgets(),
        _ => panic!("unknown table"),
    }
    assert!(args.next().is_none());
}
