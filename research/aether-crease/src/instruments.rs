//! Outside instruments. These never participate in a force calculation.
use crate::{
    alias::{History, Reader},
    drive::Route,
    proof::{prove, Bound, Region, SCALE},
    Result,
};

pub fn history(name: &str) -> Result<History> {
    History::ALL
        .into_iter()
        .find(|h| h.label() == name)
        .ok_or("unknown history")
}
/// A sample at a corresponding return ray in the exact pair. Only
/// powers leave the instrument. The label is chosen by the laboratory.
pub fn powers(h: History, fraction: f64) -> Result<[f64; 2]> {
    let x = match h {
        History::One | History::Two => 0,
        _ => -2,
    };
    let r = Reader::new(fraction, 0.1)?.observe(h, 8, 64, 64)?;
    let v = r[(x + 8) as usize];
    Ok([v.field.powi(2), v.second_power])
}
pub fn installation(name: &str) -> Result<Route> {
    Route::ALL
        .into_iter()
        .find(|r| r.label() == name)
        .ok_or("unknown installation")
}
pub fn region(name: &str) -> Result<Region> {
    match name {
        "nominal" => Ok(Region::Nominal),
        "box" => Ok(Region::Box),
        "meter" => Ok(Region::Meter),
        "positive" => Ok(Region::Positive),
        "neutral" => Ok(Region::Neutral),
        "negative" => Ok(Region::Negative),
        _ => Err("unknown region"),
    }
}
fn completed(bound: Bound) -> Result<i128> {
    if bound.low < 0
        || bound.high < bound.low
        || bound.low / SCALE != bound.high / SCALE
        || bound.low > 0 && bound.low % SCALE == 0
    {
        return Err("no unique certified whole turn");
    }
    Ok(bound.low / SCALE)
}
/// The witness is the whole lifetime interval. No output for an
/// unsupported experiment or for an interval straddling a pitch.
pub fn audited(route: Route, area: Region) -> Result<[i128; 3]> {
    let empty = matches!(route, Route::Diverted | Route::Locked);
    let c = prove(area, if empty { Route::Shared } else { route }, 512)?;
    let [a, b, d] = c.travel;
    let off = completed(c.no_return)?;
    Ok([
        if route == Route::Locked {
            0
        } else {
            completed(a)?
        },
        if empty { off } else { completed(b)? },
        if empty { off } else { completed(d)? },
    ])
}
