use aether_knock::protocol::{serve, Machine};
use std::process::Command;
fn cmd(args: &[&str]) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_knock"))
        .args(args)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}
#[test]
fn optical_wires_match_before_different_responses_are_visible() {
    let history = |w, t| cmd(&["record", w, "question", t]);
    let a = history("0", "3");
    assert_eq!(a, history("1", "3"));
    assert_eq!(a, "-1014 0 0 0\n0 0 0 0\n0 0 1014 0\n");
    assert_ne!(history("0", "4"), history("1", "4"));
}
#[test]
fn processing_preserves_the_price_of_an_unnecessary_replacement() {
    let actual = cmd(&["processes"]);
    assert_eq!(actual, cmd(&["inline"]));
    assert_eq!(actual.lines().count(), 41);
    let row = |prefix: &str| {
        actual
            .lines()
            .find(|s| s.starts_with(prefix))
            .unwrap()
            .split(',')
            .collect::<Vec<_>>()
    };
    let a = row("0,question,renew,");
    let b = row("1,question,renew,");
    assert_eq!(a[3..5], b[3..5]);
    assert_eq!(&a[8..10], &["replace", "wrong"]);
    assert_eq!(a[16], "42");
    assert_eq!(b[16], "0");
    assert_eq!(row("1,question,trust,")[17], "96");
    assert_eq!(row("1,reverse,echo,")[9], "right");
    for w in ["0", "1"] {
        let v = row(&format!("{w},question,listen,"));
        assert_eq!(v[6], "3");
        assert_eq!(v[9], "right");
    }
}
#[test]
fn new_children_read_only_light() {
    let table = cmd(&["fresh"]);
    assert_eq!(table, cmd(&["calls"]));
    for r in table.lines().skip(1) {
        let parts = r.split(',').collect::<Vec<_>>();
        assert_eq!(parts[1], parts[10]);
        assert!(parts[4]
            .split('/')
            .all(|s| s.split_whitespace().count() == 2));
        assert!(parts[3]
            .split('/')
            .next_back()
            .unwrap()
            .starts_with("last "));
    }
}
#[test]
fn malformed_wires_and_spurious_fields_fail() {
    for s in ["1 2 3", "0 0 0 0 ping", "0 0 0 1.0", "1 2 3 4294967296"] {
        assert!(serve(
            Machine::new(&["watch", "echo"]).unwrap(),
            s.as_bytes(),
            Vec::new()
        )
        .is_err());
    }
    assert!(Machine::new(&["watch", "unknown"]).is_err());
    assert!(Machine::new(&["read", "-"]).is_err());
    let mut m = Machine::new(&["watch", "echo"]).unwrap();
    assert_eq!(m.step("-2147483648 0 1 0").unwrap().0, "replace");
}
