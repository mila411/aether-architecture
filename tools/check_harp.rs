#![forbid(unsafe_code)]
//! Standalone verifier. No simulator, optical propagator or plotting code.
//! Run from the repository root. See docs/harp/CHECKS.md.
#[path = "harp/duet.rs"]
mod duet;
#[path = "harp/lamp.rs"]
mod lamp;
#[path = "harp/rest.rs"]
mod rest;
#[path = "harp/rotor.rs"]
mod rotor;
#[path = "harp/spectrum.rs"]
mod spectrum;
#[path = "harp/split.rs"]
mod split;
#[path = "harp/table.rs"]
mod table;
#[path = "harp/turn.rs"]
mod turn;
#[path = "harp/wells.rs"]
mod wells;
use std::{collections::BTreeSet, env, fs, path::Path};

const ROOT: &str = "docs/harp";
// Stem, data rows, FNV-1a checksum of the saved bytes, column types.
// n finite number, h binary64 bits, s text, - unused in this table.
// The checksum detects accidental edits. Replication compares every byte.
#[rustfmt::skip]
const FILES:&[(&str,usize,u64,&str)]=&[
    ("accelerated", 1009, 0x4a0745692e3479a7, "nnnnnns"),
    ("balance", 42, 0xb96412e0523dcb05, "snnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnn"),
    ("balance_fit", 220, 0xed8dcdd865054722, "nnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnn"),
    ("blocks", 4, 0x852868794db935a3, "nnnnn"),
    ("carriage", 486, 0x78e33b0e36eae394, "ssssnnnnnnnnnnnnnnns"),
    ("cone", 112, 0x521f24a798239214, "snnnnnnsnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnn"),
    ("dense", 16, 0x6a25f3989eff8e44, "nnnnn"),
    ("device", 4097, 0xce5c077ac816f6d3, "nnn"),
    ("duet", 113, 0xd2c5488a4a7bb5a5, "snnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnn"),
    ("duet_controls", 904, 0xdfaed2a7718e20eb, "snsnnnnnnnnnnnnnnnnnnnnnn"),
    ("duet_light", 508, 0x3031756261ae4a23, "nnnnnnnnnnnnnn"),
    ("duet_site", 256, 0xcbd7599d640b0016, "nnnnnnnnnnnnnnn"),
    ("engagements", 22, 0x5927edc2238af40f, "nnnnn"),
    ("frozen", 4097, 0x2e51b1a89f113eac, "nnnnnnnnnnnnnnnnn"),
    ("minima", 16, 0x99e8d43c0fa26e49, "nnnnn"),
    ("motion", 2487, 0x015c78b59099d52f, "snnnnnnnnnnnnnnn"),
    ("overlap", 2809, 0x9d13c08bcf40e55d, "nnnsnnnsn"),
    ("pad", 368, 0x27c27367db5d8700, "snnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnn"),
    ("pad_planes", 598, 0x87259cca582f8dca, "snnnnnnnnnnnn"),
    ("pad_trace", 1920, 0xb4673e95452d4a2e, "snnnnnnnnnnnnnnnnn"),
    ("phase", 288, 0xaad1f013934b8170, "nnnnsnnnnnnnnnnnnnnnnnnnnnnnnnnnnn"),
    ("port", 480, 0xa2152572e4a72064, "ssssnnnnnnnnnnnnnnnnnnnss"),
    ("rest", 5, 0x5b25a66ee7bbf88a, "nnnnnnnnnnnnnsnnnnnnnnnnnnnnnnnnnnnnnnnnn"),
    ("rest_seed", 512, 0x80be3cd01ccf60b9, "nhh"),
    ("returns", 1960, 0xa239675ba2446a2a, "ssnnnnhnnnn"),
    ("rotor", 2026, 0x037c3eea99851597, "nnnnnnnnnnnnnn"),
    ("scale", 130, 0x633331c2254d1039, "snnnnsnnnnnnnnnnnnnnnnnnnnnsnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnn"),
    ("seed", 112, 0xe69f28f26af4c442, "nnn"),
    ("spectrum", 513, 0xac0fb9f9dacf6fe8, "nsn-nnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnn"),
    ("split", 71, 0x384b9848d700c78c, "snnnnnnnnnnnnnnnnnnnn"),
    ("strip", 1920, 0x6ba0a889c79b2c37, "snnnnnnnn"),
    ("turn", 264, 0x24f1f9e3c23b09fa, "nnsnnnnnnnnnnnnnnnnnnnnnnnnnnnnn"),
    ("weak", 144, 0x7e354c3fc5efe8a4, "ns-nnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnn"),
    ("well_changes", 387, 0xffb02fc7519db456, "nnnsnnnnnsnnnnnnnnnnnnnnnn"),
    ("well_map", 2809, 0xe5dd9a44122eb9cd, "nnnnnnnnnnnnnnnnnnnnnnnnnnn"),
    ("well_sites", 2688, 0x9e457df714ae2de5, "nnnnnnnnnn"),
    ("well_trace", 5967, 0x0d83bdba49ccd59b, "nnnsnnnnnnnn"),
    ("wells", 945, 0x19cd2809b361afea, "nnnsnnnnnnnnnnnnnnnnnnnnnnn"),
    ("wheels", 284, 0xc5627bfc45911f9a, "snsnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnn"),
    ("window", 1009, 0x9909744c02609914, "nnnnnnns"),
];

fn stamp(v: &str) -> u64 {
    v.bytes().fold(0xcbf29ce484222325, |h, x| {
        (h ^ u64::from(x)).wrapping_mul(0x100000001b3)
    })
}
fn cell(kind: u8, s: &str) -> bool {
    match kind {
        b'n' => s.parse::<f64>().is_ok_and(f64::is_finite),
        b'h' => {
            s.len() == 16
                && s.bytes().all(|x| x.is_ascii_hexdigit())
                && u64::from_str_radix(s, 16).is_ok_and(|x| f64::from_bits(x).is_finite())
        }
        b's' => !s.is_empty() && s.trim() == s,
        b'-' => s.is_empty(),
        _ => false,
    }
}
fn verify(dir: &Path, claims: bool) {
    let saved = Path::new(ROOT);
    let names: BTreeSet<_> = fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .filter(|s| s.ends_with(".csv"))
        .collect();
    let wanted: BTreeSet<_> = FILES.iter().map(|s| format!("{}.csv", s.0)).collect();
    assert_eq!(wanted.len(), FILES.len());
    assert_eq!(names, wanted, "unexpected or missing tables");
    let mut total = 0;
    for &(stem, rows, expected, kinds) in FILES {
        let name = format!("{stem}.csv");
        let reference = fs::read_to_string(saved.join(&name)).unwrap();
        assert_eq!(stamp(&reference), expected, "saved {name} changed");
        let data = fs::read_to_string(dir.join(&name)).unwrap();
        if !claims {
            assert!(reference == data, "{name} differs from the archive");
        }
        assert!(data.ends_with('\n') && data.is_ascii() && !data.contains(['\r', '"']));
        let mut lines = data.lines();
        let h = lines.next().unwrap();
        assert_eq!(Some(h), reference.lines().next(), "{name} header");
        assert_eq!(
            h.split(',').collect::<BTreeSet<_>>().len(),
            kinds.len(),
            "{name}"
        );
        let mut n = 0;
        for line in lines {
            n += 1;
            let mut fields = line.split(',');
            for (i, kind) in kinds.bytes().enumerate() {
                assert!(
                    fields.next().is_some_and(|s| cell(kind, s)),
                    "{name} row {n} field {}",
                    i + 1
                );
            }
            assert!(fields.next().is_none(), "{name} row {n} extra field");
        }
        assert_eq!(n, rows, "{name} count");
        total += n;
    }
    assert_eq!(total, 42598);
    spectrum::check(dir);
    wells::check(dir);
    rest::check(dir);
    lamp::check(dir);
    rotor::check(dir);
    duet::check(dir);
    turn::check(dir);
    split::check(dir);
    let mode = if claims {
        "claims only"
    } else {
        "matching bytes and claims"
    };
    println!(
        "Harp verified {total} records in {} tables ({mode})",
        FILES.len()
    );
}
fn main() {
    let args: Vec<_> = env::args_os().skip(1).collect();
    match args.as_slice() {
        [] => verify(Path::new(ROOT), false),
        [path] => verify(Path::new(path), false),
        [mode, path] if mode == "--claims" => verify(Path::new(path), true),
        _ => panic!("check_harp [[--claims] DIRECTORY]"),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn representations_are_not_interchangeable() {
        assert!(cell(b'n', "4.314e-27") && cell(b'h', "8000000000000000") && cell(b'-', ""));
        for bad in ["", "NaN", "inf", "-inf", "1e720"] {
            assert!(!cell(b'n', bad));
        }
        for bad in ["fff0000000000000", "7ff8000000000000", "1", "xyz"] {
            assert!(!cell(b'h', bad));
        }
        assert!(!cell(b'-', "0"));
    }
    #[test]
    fn stable_byte_order() {
        assert_eq!(stamp("hello"), 0xa430d84680aabd0b);
        assert_ne!(stamp("1.0\n"), stamp("1\n"));
    }
}
