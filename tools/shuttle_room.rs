#![forbid(unsafe_code)]
//! Refresh the offline Shuttle instruments from checked records. No
//! JavaScript simulation and no network access are needed to open them.
use std::{env, fs};
const INDEX: &str = "docs/shuttle/index.html";
const START: &str = "<script id=\"archive\" type=\"text/plain\">\n";
const END: &str = "\n</script>";
fn main() {
    let mut tables = Vec::new();
    for (name, n) in [
        ("races", 128),
        ("film", 579),
        ("marks", 455),
        ("glass", 84),
        ("rhythm", 1935),
        ("decisions", 48),
        ("tipping", 12),
        ("circuits", 48),
        ("pairing", 128),
        ("order", 42),
        ("nulls", 81),
        ("copies", 72),
        ("dark", 156),
        ("thresholds", 144),
    ] {
        let csv = fs::read_to_string(format!("docs/shuttle/{name}.csv")).unwrap();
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
        assert!(args.is_empty(), "shuttle_room [--write]");
        assert!(
            next == html,
            "stale Shuttle records, check the tables and use --write"
        );
        println!("Shuttle · 14 embedded tables agree");
    }
}
