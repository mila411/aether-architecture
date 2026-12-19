//! Cross the process boundary using only the three absorbed amounts.
mod support;
use std::{fs, path::Path, process::Command};

fn sea(args: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_sea"));
    command.arg("backaction").args(args);
    command
}

fn ok(args: &[&str]) -> String {
    let out = sea(args).output().unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn a_local_receipt_survives_a_pipe_to_an_independent_reader() {
    let a = ok(&["measure", "+-", "a", "0.25"]);
    let b = ok(&["measure", "+-", "b", "0.25"]);
    let amount = |reading: &str| {
        let mut rows = reading.lines();
        assert_eq!(rows.next(), Some("inner,middle,outer"));
        let bands: Vec<_> = rows
            .next()
            .unwrap()
            .split(',')
            .map(|x| x.parse::<f64>().unwrap())
            .collect();
        assert!(rows.next().is_none());
        assert_eq!(bands.len(), 3);
        assert!(bands.iter().all(|v| *v > 0.));
        bands.iter().sum::<f64>()
    };
    assert!((amount(&a) + amount(&b) - 0.112095773).abs() < 1e-9);
    assert_ne!(a, b);
    let out = support::pipe(&mut sea(&["read", "5"]), b.as_bytes());
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        out.stdout,
        b"own,other,ties,squared_bins,status\n-,+,1,0,unique\n"
    );
}

#[test]
fn extra_information_and_nonphysical_deposits_are_refused() {
    let tape = "inner,middle,outer\n0.1,0.2,0.3\n";
    for record in [
        "",
        "inner,middle,outer,t\n0.1,0.1,0.3,8.75\n",
        "inner,middle,outer\n0.1,0.1,0.3,A\n",
        "inner,middle,outer\n0.1,0.2\n",
        "inner,middle,outer\n0.1,-0.1,0.3\n",
        "inner,middle,outer\n0.1,NaN,0.3\n",
        "inner,middle,outer\n0.1,0.2,inf\n",
        "inner,middle,outer\n0.1,0.2,0.8\n",
        &tape.repeat(2),
        &format!("inner,middle,outer\n0.1,0.2,0.3{}\n", "0".repeat(512)),
    ] {
        let out = support::pipe(&mut sea(&["read"]), record.as_bytes());
        assert_eq!(out.status.code(), Some(1));
        assert!(out.stdout.is_empty());
    }
    for args in [
        &["read", "8"][..],
        &["read", "4", "b"],
        &["measure", "+-", "both", "0.5"],
        &["measure", "?+", "a", "0.5"],
        &["measure", "00", "a", "0"],
        &["run", "+-", "wave", "both", "NaN", "once"],
        &["run", "+-", "wave", "both", "1.2", "once"],
        &["run", "+-", "wave", "both", "0.2", "guess"],
        &["run", "+-", "wave", "both", "0.2", "train", "halt"],
    ] {
        let out = support::pipe(&mut sea(args), tape.as_bytes());
        assert_eq!(out.status.code(), Some(1), "{args:?}");
        assert!(out.stdout.is_empty());
    }
}

#[test]
fn the_live_world_reproduces_the_first_single_and_the_next_pair() {
    let tape = ok(&["run", "+-", "wave", "both", "0.25", "once"]);
    let mut single = None;
    let mut pair = None;
    assert_eq!(tape.lines().count(), 227);
    for row in tape.lines().skip(1) {
        let r: Vec<_> = row.split(',').collect();
        assert_eq!(&r[..6], &["+-", "wave", "both", "0.25", "once", "free"]);
        assert!((r[17].parse::<f64>().unwrap() - 0.112095773).abs() < 1e-9);
        if r[7..10] == ["1", "1", "1"] {
            single.get_or_insert(r[6]);
        }
        if single.is_some() && r[7..9] == ["2", "2"] {
            pair.get_or_insert(r[6]);
        }
    }
    assert_eq!((single, pair), (Some("11.15"), Some("12.7")));
}

#[test]
fn the_observatory_is_reproducible_from_plain_tables() {
    let docs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs");
    let page = ok(&["report", docs.to_str().unwrap()]);
    assert!(page.as_bytes() == fs::read(docs.join("backaction/index.html")).unwrap());
    for name in [
        "course", "profiles", "long", "cone", "feedback", "blackout", "stops", "equal",
    ] {
        assert_eq!(page.matches(&format!("@backaction/{name}\n")).count(), 1);
    }
    assert!(!page.contains("@@RECORDS@@") && !page.contains("<script src="));
    let missing = sea(&["report", "does-not-exist"]).output().unwrap();
    assert_eq!(missing.status.code(), Some(1));
    assert!(missing.stdout.is_empty());
}
