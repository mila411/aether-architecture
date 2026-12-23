#![forbid(unsafe_code)]
//! Laboratory programmes. No intervention, deadline or scoring rule
//! in this target is linked to the running medium.
mod action;
mod clients;
mod dilation;
mod edge;
mod limits;
mod load;
mod order;
mod survey;
mod waits;
fn date(t: Option<f64>) -> String {
    t.map_or_else(|| "none".into(), |x| x.to_string())
}
fn main() {
    let mut args = std::env::args().skip(1);
    match args.next().as_deref() {
        Some("shapes") => survey::shapes(),
        Some("processes") => clients::compare(true),
        Some("inline") => clients::compare(false),
        Some("union") => action::union(),
        Some("stamps") => load::stamps(),
        Some("receipts") => clients::receipts(true),
        Some("replay") => clients::receipts(false),
        Some("window") => action::window(),
        Some("action") => action::action(),
        Some("stillness") => action::stillness(),
        Some("budgets") => action::budgets(),
        Some("contact") => waits::contact(),
        Some("forks") => waits::forks(),
        Some("price") => waits::price(),
        Some("prefix") => waits::prefix(),
        Some("critical") => waits::critical(),
        Some("questions") => waits::questions(),
        Some("scales") => limits::scales(),
        Some("tails") => limits::tails(),
        Some("fray") => limits::fray(),
        Some("exposure") => limits::exposure(),
        Some("strokes") => limits::strokes(),
        Some("separation") => load::separation(),
        Some("spectrum") => load::spectrum(),
        Some("smooth") => load::smooth(),
        Some("memory") => load::memory(),
        Some("corners") => load::corners(),
        Some("phase") => load::phase(),
        Some("stress") => load::stress(),
        Some("order") => order::order(),
        Some("ripple") => order::ripple(),
        Some("controls") => order::controls(),
        Some("visits") => order::visits(),
        Some("edge") => edge::edge(),
        Some("gauge") => dilation::gauge(),
        Some("slip") => dilation::slip(),
        Some("span") => dilation::span(),
        _ => panic!("unknown table"),
    }
    assert!(args.next().is_none());
}
