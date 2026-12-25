use aether_swell::interface::{presence, turns, Reader::*};
use aether_swell::{
    enclosure::{prove, Region::*},
    shaft::Route::*,
};
use std::io::Write;
use std::process::{Command, Stdio};

fn run(args: &[&str], input: &str, ok: bool) -> String {
    let mut child = Command::new(env!("CARGO_BIN_EXE_swell"))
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
    let out = child.wait_with_output().unwrap();
    assert_eq!(out.status.success(), ok, "{:?} {:?}", args, out.stderr);
    String::from_utf8(out.stdout).unwrap()
}
#[test]
fn separate_processes_get_only_their_readings() {
    let sample = |x| run(&["wave", x, "0.375"], "", true);
    assert_eq!(sample("one"), sample("two"));
    assert_eq!(run(&["presence"], &sample("two"), true), "2\n".repeat(193));
    for (x, choice) in [("one", "right\n"), ("two", "left\n")] {
        let s = run(
            &["steer", x, "0.75", "1.0471975511965976", "empty", "4"],
            "",
            true,
        );
        assert_eq!(run(&["read", "order"], &s, true), choice);
    }
    let s = run(&["fork", "split", "1.5", "4.7"], "", true);
    assert_eq!(s, run(&["fork", "pair", "1.5", "4.7"], "", true));
    assert_eq!(run(&["read", "order"], "", true), "");
    for bad in ["nan", "NaN 1", "0 -1", "3 4 5", "inf 2", "\n"] {
        assert_eq!(run(&["read", "order"], bad, false), "");
    }
    for args in [
        vec!["work", "ghost", "box"],
        vec!["melt", "pairs", "..a"],
        vec!["presence", "0"],
        vec!["ring", "two", "inf", "1"],
        vec!["rack", "teeth", "sum", "-1"],
    ] {
        assert_eq!(run(&args, "", false), "")
    }
}
#[test]
fn the_work_report_hides_who_moved() {
    let c = prove(Box, 128).unwrap();
    assert_eq!(turns(c, Coupled).unwrap(), [1, 0]);
    assert_eq!(turns(c, Locked).unwrap(), [0, 1]);
    assert_eq!(turns(c, Diverted).unwrap(), [1, 1]);
    assert_eq!(turns(prove(Heavy, 128).unwrap(), Coupled).unwrap(), [0, 0]);
    assert_eq!(turns(prove(Weak, 128).unwrap(), Coupled).unwrap(), [1, 1]);
    assert_eq!(Order.read([0., 0.]).unwrap(), "even");
    assert_eq!(presence(1e-100).unwrap(), 2);
    assert_eq!(presence(-1.).unwrap(), 2);
    assert_eq!(presence(0.).unwrap(), 0);
    assert!(presence(f64::NAN).is_err());
}
