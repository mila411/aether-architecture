#![forbid(unsafe_code)]
//! Refresh the offline Selvage instruments from checked records. No
//! JavaScript simulation and no network access are needed to open them.
use std::{env, fs};
const INDEX: &str = "docs/selvage/index.html";
const START: &str = "<script id=\"archive\" type=\"text/plain\">\n";
const END: &str = "\n</script>";
fn main() {
    let mut tables = Vec::new();
    for (name, n) in [
        ("runs", 44),
        ("trace", 3366),
        ("twins", 21),
        ("map", 68),
        ("brake", 44),
        ("eyes", 240),
        ("meters", 52),
        ("witness", 30),
        ("transfer", 68),
        ("delivery", 12),
        ("velocity", 118),
        ("imitation", 24),
        ("poses", 161),
        ("later", 6),
        ("arcs", 138),
        ("coast", 24),
        ("rulers", 22),
        ("old", 105),
        ("overlap", 109),
    ] {
        let csv = fs::read_to_string(format!("docs/selvage/{name}.csv")).unwrap();
        let mut lines = csv.lines();
        let width = lines.next().unwrap().split(',').count();
        assert_eq!(lines.clone().count(), n);
        assert!(csv
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b",+-_.\n".contains(&b)));
        for row in lines {
            assert_eq!(row.split(',').count(), width);
            assert!(row.split(',').all(|x| !x.is_empty()))
        }
        tables.push(format!("@{name}\n{}", csv.trim_end()));
    }
    let html = fs::read_to_string(INDEX).unwrap();
    let (head, rest) = html.split_once(START).unwrap();
    let (_, tail) = rest.split_once(END).unwrap();
    assert!(!tail.contains(START));
    let next = format!("{head}{START}{}{END}{tail}", tables.join("\n"));
    let args = env::args().skip(1).collect::<Vec<_>>();
    if args == ["--write"] {
        fs::write(INDEX, next).unwrap()
    } else {
        assert!(args.is_empty(), "selvage_room [--write]");
        assert!(
            next == html,
            "stale Selvage records, check the tables and use --write"
        );
        println!("Selvage · 19 embedded tables agree");
    }
}
