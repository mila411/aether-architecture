use std::process::Command;

fn run(command: &str) -> String {
    let o = Command::new(env!("CARGO_BIN_EXE_wake"))
        .arg(command)
        .output()
        .unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    assert!(o.stderr.is_empty());
    String::from_utf8(o.stdout).unwrap()
}

#[test]
fn interruption_does_not_retract_light_or_publish_an_unsent_commit() {
    let text = run("processes");
    assert_eq!(text, run("local"));
    let mut counts = [0; 6];
    for row in text.lines().skip(1) {
        let r: Vec<_> = row.split(',').collect();
        assert_eq!(r.len(), 23);
        match r[0] {
            "sealed" => {
                counts[0] += 1;
                assert_eq!(r[5], r[6]);
                assert_eq!(&r[11..17], &["4", "3", "0", "0", "0", "0"]);
            }
            "unreported" => {
                counts[1] += 1;
                assert_eq!(&r[4..8], &["7", "b01102532", "b011025", "false"]);
                assert_eq!(
                    &r[13..22],
                    &["1", "0", "1", "0", "s4v2", "New", "4", "6", "true"]
                );
            }
            "prefix" | "invalid" => {
                counts[if r[0] == "prefix" { 2 } else { 3 }] += 1;
                assert_eq!(r[6], "b");
                assert_eq!(&r[11..17], &["1", "0", "3", "0", "3", "0"]);
            }
            "reordered" => {
                counts[4] += 1;
                assert_eq!(&r[5..8], &["b011025", "b100125", "false"]);
                assert_eq!(&r[12..15], &["3", "0", "2"]);
            }
            "value" => {
                counts[5] += 1;
                assert_eq!(&r[5..8], &["b011025", "b011024", "false"]);
                assert_eq!(&r[12..15], &["3", "0", "1"]);
                assert_eq!(r[20], "5");
            }
            _ => panic!("unexpected condition"),
        }
    }
    assert_eq!(counts, [96, 2, 64, 2, 2, 2]);
}

#[test]
fn malformed_trials_never_become_a_measurement() {
    for input in [
        ["opposite", "000000000000"],
        ["opposite", "00000011111+"],
        ["inherit", "48"],
        ["order", "0"],
        ["order", "49"],
    ] {
        let child = Command::new(env!("CARGO_BIN_EXE_wake"))
            .args(input)
            .output()
            .unwrap();
        assert!(!child.status.success());
        assert!(child.stdout.is_empty());
    }
}
