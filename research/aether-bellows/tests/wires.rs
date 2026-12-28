#![forbid(unsafe_code)]
use std::{
    io::Write,
    process::{Command, Stdio},
};

fn run(args: &[&str], line: &str) -> (bool, String) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_bellows"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(line.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    (out.status.success(), String::from_utf8(out.stdout).unwrap())
}

#[test]
fn a_reader_gets_two_numbers_and_nothing_else() {
    let mut both = String::new();
    for (g, dir) in [("0.5", "L"), ("-0.5", "R")] {
        let (ok, line) = run(&["order", g, "0"], "");
        assert!(ok);
        assert_eq!(line.split_whitespace().count(), 2);
        assert_eq!(run(&["read", "1e-9"], &line), (true, format!("{dir}\n")));
        let (ok, line) = run(&["ring", g, "-0.009828485"], "");
        assert!(ok);
        both += &line;
    }
    assert_eq!(run(&["read", "1e-10"], &both), (true, "tie\ntie\n".into()));
}

#[test]
fn the_laboratory_can_wait_past_the_receipt_without_a_copy() {
    for g in 0..=4 {
        let (ok, line) = run(&["spacing", &g.to_string(), "0", "0.00000095"], "");
        assert!(ok);
        let work = line
            .split_whitespace()
            .find_map(|x| x.strip_prefix("work_at_cut="))
            .unwrap()
            .parse::<f64>()
            .unwrap();
        assert_eq!(work > 0., g % 2 == 0);
    }
    assert!(!run(&["spacing", "5", "0", "0.00000095"], "").0);
    let (ok, orbit) = run(&["orbit", "1.75", "1", "0.25"], "");
    assert!(ok && orbit.contains("contacts=1 deliveries=1"));
    assert_eq!(orbit.matches("power_start=").count(), 1);
}

#[test]
fn no_copy_on_eof_and_no_hidden_tag() {
    let exchange = ["exchange", "1.5", "0", "0.00000095", "1"];
    let (ok, a) = run(&exchange, "");
    assert!(ok && a.lines().count() == 1);
    assert_eq!(
        run(&["light", "1.5", "0", "0.00000125"], ""),
        (true, a.clone())
    );
    assert_eq!(run(&["listen"], &a), (true, "T\n".into()));
    assert_eq!(run(&["listen"], ""), (true, String::new()));
    let (ok, b) = run(&exchange, "copy\n");
    assert!(ok && b.starts_with(&a) && b.lines().count() == 2);
    assert_eq!(run(&exchange, "wait\n"), (false, a));
    for text in [" \n", "NaN 2\n", "1 inf\n", "1 -1\n", "3 2 true\n", "1\n"] {
        assert_eq!(run(&["listen"], text), (false, String::new()));
    }
}
