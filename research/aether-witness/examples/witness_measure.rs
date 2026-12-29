#![forbid(unsafe_code)]
//! Reuse the paid optical boundary to change only the local instrument.
mod meter;
use meter::{loss, sharing, throw};
use std::{env, fs, path::PathBuf};
fn main() {
    let mut args = env::args_os().skip(1);
    let dir = PathBuf::from(args.next().expect("witness_measure ROADS NEW_DIRECTORY"));
    let out = PathBuf::from(args.next().unwrap());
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
    for t in &tapes {
        throw::run(t, &mut throws, &mut votes, &mut paths);
        loss::run(t, &mut loss, &mut hands, &mut trace);
        sharing::run(t, &mut bounds, &mut sharing);
    }
    for (name, contents) in [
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
