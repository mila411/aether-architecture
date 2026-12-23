#![forbid(unsafe_code)]
use std::{
    io::Write,
    process::{Command, Output, Stdio},
};

fn fresh(args: &[&str], input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_landfall"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

#[test]
fn one_receipt_is_not_a_turn() {
    for x in ["0 1 1 1", "-1.5 1 1 1"] {
        let response = fresh(&["meet"], x);
        assert!(response.status.success());
        let lines = String::from_utf8(response.stdout).unwrap();
        let stroke = lines.lines().nth(1).unwrap();
        assert_eq!(stroke, "+");
        assert_eq!(fresh(&["serve"], stroke).stdout, b"settle\n");
    }
}

#[test]
fn no_identity_or_date_field_in_the_transport() {
    for x in [
        "",
        "-1.5 1 1",
        "1 1 1 1 0",
        "1 1 1 inf",
        "-1.5 1 1 NaN",
        "7 -1.5 1 1 1",
    ] {
        let r = fresh(&["meet"], x);
        assert!(!r.status.success());
        assert!(r.stdout.is_empty());
    }
    assert!(!fresh(&["serve"], "+\n+").status.success());
}

#[test]
fn two_independent_processes_pass_only_light() {
    for sign in ["+", "-"] {
        let prior = fresh(&["pour", sign], "");
        assert!(prior.status.success());
        let mut light = String::from_utf8(prior.stdout).unwrap();
        assert_eq!(light.split_whitespace().count(), 4);
        light.push_str("1\n");
        let r = fresh(&["mix", "17", "64"], &light);
        assert!(r.status.success());
        if sign == "+" {
            assert!(r.stdout.is_empty());
        } else {
            assert_eq!(r.stdout, b"-\n");
        }
    }
}

#[test]
fn a_second_client_can_wait_for_paid_completion() {
    let e = fresh(&["report", "0.25"], "-1.5 1 1 1");
    assert!(e.status.success());
    assert_eq!(
        String::from_utf8(e.stdout).unwrap().lines().nth(1),
        Some("+")
    );
    for (price, x) in [("0.25", "0 1 1 1"), ("0", "-1.5 1 1 1")] {
        let m = fresh(&["report", price], x);
        assert!(m.status.success());
        assert_eq!(String::from_utf8(m.stdout).unwrap().lines().count(), 1);
    }
    assert!(!fresh(&["report", "NaN"], "-1.5 1 1 1").status.success());
}

#[test]
fn the_service_receives_the_preparation_too() {
    let seed = fresh(&["launch", "+"], "");
    let input = String::from_utf8(seed.stdout).unwrap();
    for (later, count) in [("1", 6), ("-1", 7)] {
        let feed = format!("{input}{}{}{}", "\n".repeat(7), later, "\n".repeat(8));
        let result = fresh(&["live", "3"], &feed);
        assert!(result.status.success());
        assert_eq!(result.stdout, b"+\n".repeat(count));
    }
}

#[test]
fn the_five_front_witness_works_without_rank_instructions() {
    let v = fresh(&["five"], "");
    assert!(v.status.success());
    let light = String::from_utf8(v.stdout).unwrap();
    assert_eq!(light.lines().count(), 1);
    assert_eq!(light.split_whitespace().count(), 5);
    for (q, acts) in [("1", 6), ("-1", 7)] {
        let batch = format!("{light}\n\n\n{q}{}", "\n".repeat(8));
        let r = fresh(&["live", "873"], &batch);
        assert!(r.status.success());
        assert_eq!(r.stdout, b"+\n".repeat(acts));
    }
}

#[test]
fn fresh_sprays_are_distinct_orders_of_the_same_light() {
    let mut bags = Vec::new();
    for name in ["born", "apart"] {
        let v = fresh(&["spray", name], "");
        assert!(v.status.success());
        let mut light = String::from_utf8(v.stdout).unwrap();
        let mut values = light
            .split_whitespace()
            .map(|v| v.parse::<f64>().unwrap())
            .collect::<Vec<_>>();
        values.sort_unstable_by(f64::total_cmp);
        bags.push(values);
        light.push_str("-1.5\n");
        let output = fresh(&["drift", "327661", "4"], &light);
        assert!(output.status.success());
        assert_eq!(output.stdout, b"+\n");
    }
    assert_eq!(bags[0].len(), 28);
    assert_eq!(bags[0], bags[1]);
}

#[test]
fn a_paid_return_can_leave_more_work_in_the_dark() {
    let input = format!("-2 0.5 1 1\n0.25\n-1\n-0.25\n{}", "\n".repeat(16));
    let free = fresh(&["live", "2130"], &input);
    let first = fresh(&["live", "2130", "first", "0.015625"], &input);
    let turn = fresh(&["live", "2130", "turn", "0.015625"], &input);
    assert!(free.status.success() && first.status.success() && turn.status.success());
    assert_eq!(free.stdout, b"+\n-\n");
    assert_eq!(turn.stdout, free.stdout);
    assert_eq!(first.stdout, b"+\n-\n+\n-\n-\n+\n");
    assert!(!fresh(&["live", "2130", "turn", "NaN"], &input)
        .status
        .success());
    assert!(!fresh(&["live", "2130", "label", "1"], &input)
        .status
        .success());
}
