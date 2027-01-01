#![forbid(unsafe_code)]
use std::process::Command;

fn call(args: &str) -> String {
    let r = Command::new(env!("CARGO_BIN_EXE_notch"))
        .args(args.split_whitespace())
        .output()
        .unwrap();
    assert!(r.status.success(), "{:?}", r.stderr);
    String::from_utf8(r.stdout).unwrap()
}
#[test]
fn replay_without_a_table() {
    let s = call("edge");
    assert_eq!(s.matches("first=727").count(), 2);
    assert!(s.contains("first=-1") && s.contains("ridge=213") && s.contains("stored=true"));
    assert!(call("bath 1978").contains("ridge=183"));
    let s = call("ceiling 1978");
    assert!(s.contains("stored=false") && s.contains("stored=true"));
    let s = call("twins");
    assert_eq!(s.matches("offset 247").count(), 2);
    assert!(s.contains("61 hidden") && s.contains("first=370"));
}
#[test]
fn raw_stream_has_no_account() {
    let s = call("stream like 8230");
    assert_eq!(s.lines().count(), 4098);
    assert_eq!(s.lines().next(), Some("tick,f,v,x,p,y,s,u,z"));
    assert!(s.lines().last().unwrap().starts_with("4096,"));
    let report = call("carry like 8230");
    assert!(
        report.contains("purchase=3581 strict=3581") && report.contains("since ridge=+0.657067")
    );
    assert!(call("carry blank 8487").contains("purchase=3249 strict=-1"));
}
#[test]
fn unsupported_runs_fail_closed() {
    for args in [
        "edge 1",
        "edge 32 more",
        "carry like",
        "carry bad 32",
        "bath -1",
        "twins 0",
        "edge 4096",
        "carry like 0 32 hand none",
    ] {
        let r = Command::new(env!("CARGO_BIN_EXE_notch"))
            .args(args.split_whitespace())
            .output()
            .unwrap();
        assert_eq!(r.status.code(), Some(2));
        assert!(!String::from_utf8_lossy(&r.stderr).contains("panicked"));
    }
}
