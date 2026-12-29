#![forbid(unsafe_code)]
//! Reuse the paid optical boundary to change only the local instrument.
mod meter;
use meter::{carriage, cross, flight, loss, sharing, throw};
use std::{env, fs, path::PathBuf};
fn main() {
    let mut args = env::args_os().skip(1);
    let dir = PathBuf::from(
        args.next()
            .expect("witness_measure ROADS NEW_DIRECTORY [RESERVE]"),
    );
    let out = PathBuf::from(args.next().unwrap());
    let reserve = args.next().map(PathBuf::from);
    assert!(args.next().is_none());
    let tapes = meter::read(&dir);
    fs::create_dir(&out).unwrap();
    let [mut throws, mut votes, mut paths, mut loss, mut hands, mut trace, mut bounds, mut sharing] =
        [
            throw::THROWS,
            throw::VOTES,
            throw::PATHS,
            loss::LOSS,
            loss::HANDS,
            loss::TRACE,
            sharing::BOUNDS,
            sharing::SHARE,
        ]
        .map(String::from);
    let [mut flights, mut words, mut guide] =
        [flight::FLIGHT, flight::WORDS, flight::GUIDE].map(String::from);
    let mut exchange = String::from(cross::CROSS);
    for t in &tapes {
        cross::run(t, &mut exchange);
        flight::run(t, &mut flights, &mut words, &mut guide);
        throw::run(t, &mut throws, &mut votes, &mut paths);
        loss::run(t, &mut loss, &mut hands, &mut trace);
        sharing::run(t, &mut bounds, &mut sharing);
    }
    let [mut gauges, mut scores, mut path] =
        [carriage::SLIDES, carriage::SCORE, carriage::PATH].map(String::from);
    let more = reserve.map_or_else(Vec::new, |d| meter::read(&d));
    for t in tapes.iter().chain(&more) {
        carriage::run(t, &mut gauges, &mut scores, &mut path)
    }
    for (name, contents) in [
        ("cross", exchange),
        ("flight", flights),
        ("words", words),
        ("guide", guide),
        ("carriage", gauges),
        ("standards", scores),
        ("slide", path),
        ("throws", throws),
        ("votes", votes),
        ("paths", paths),
        ("loss", loss),
        ("hands", hands),
        ("trace", trace),
        ("bounds", bounds),
        ("sharing", sharing),
    ] {
        fs::write(out.join(format!("{name}.csv")), contents).unwrap()
    }
}
