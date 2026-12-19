use std::io::Write;
use std::process::{Command, Output, Stdio};

fn sea(args: &[&str]) -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_sea"));
    c.arg("fusion").args(args);
    c
}
fn ok(args: &[&str]) -> String {
    let out = sea(args).output().unwrap();
    assert!(
        out.status.success(),
        "{:?}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}
fn answer(args: &[&str], data: &str) -> Output {
    let mut child = sea(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(data.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}
fn reading(args: &[&str], tape: &str) -> Vec<String> {
    let out = answer(args, tape);
    assert!(
        out.status.success(),
        "{:?}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .nth(1)
        .unwrap()
        .split(',')
        .map(str::to_owned)
        .collect()
}

#[test]
fn an_oriented_crest_and_its_mirror_have_the_same_unordered_past() {
    let forward = ok(&["measure", "+-", "fused"]);
    let reverse = ok(&["measure", "-+", "fused"]);
    let row = |x: &str| {
        x.lines()
            .nth(1)
            .unwrap()
            .split(',')
            .map(|v| v.parse::<f64>().unwrap())
            .collect::<Vec<_>>()
    };
    assert_eq!(forward.lines().count(), 2);
    assert_eq!(forward.lines().next(), Some("early,crest,late"));
    let (a, b) = (row(&forward), row(&reverse));
    assert_eq!(a.len(), 3);
    assert!((a[0] - b[2]).abs() < 1e-10 && (a[0] - b[0]).abs() > 0.004);
    for (code, tape) in [("+-", forward), ("-+", reverse)] {
        assert_eq!(&reading(&["read", "5"], &tape)[..2], &[code, "+-"]);
        assert_eq!(
            &reading(&["read", "5", "fold"], &tape)[..2],
            &["unknown", "+-"]
        );
    }
}

#[test]
fn a_reader_rejects_time_side_another_eye_and_nonphysical_numbers() {
    let good = "early,crest,late\n1,2,1\n";
    for data in [
        "",
        "early,crest,late,t\n1,2,1,12\n",
        "early,crest,late\n1,2,1,A\n",
        "early,crest,late\nNaN,1,1\n",
        "early,crest,late\n0,1,0\n",
        "early,crest,late\n1,101,1\n",
        &good.repeat(2),
    ] {
        let out = answer(&["read"], data);
        assert!(!out.status.success() && out.stdout.is_empty());
    }
    for args in [
        &["read", "8"][..],
        &["read", "5", "east"],
        &["measure", "x+", "fused"],
        &["measure", "+-", "a"],
    ] {
        let out = answer(args, good);
        assert!(!out.status.success());
    }
}

#[test]
fn the_replay_is_an_offline_projection_of_the_log() {
    let page = ok(&["report", concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs")]);
    let expected = include_bytes!("../../../docs/fusion/index.html");
    assert_eq!(page.len(), expected.len());
    assert!(page.as_bytes() == expected);
    for name in [
        "transport",
        "course",
        "profiles",
        "scan",
        "scores",
        "trigger",
        "traces",
    ] {
        assert!(page.contains(&format!("@fusion/{name}\n")));
    }
    assert!(!page.contains("@@RECORDS@@") && !page.contains("<script src="));
}
