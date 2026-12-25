#![forbid(unsafe_code)]
//! Riffle's offline reader. Preserve signs, leading zeroes and integer
//! probability weights verbatim. First run the independent archive check.
use std::{env, fs};
const ROOM: &str = "docs/riffle/index.html";
const START: &str = "<script id=\"archive\" type=\"text/plain\">\n";
const END: &str = "\n</script>";

fn project(name: &str, n: usize) -> String {
    let raw = fs::read_to_string(format!("docs/riffle/{name}.csv")).unwrap();
    let mut rows = raw.lines();
    let head = rows.next().unwrap();
    let width = head.split(',').count();
    let mut result = format!("@{name}\n{head}");
    assert_eq!(rows.clone().count(), n);
    for row in rows {
        let cells: Vec<_> = row.split(',').collect();
        assert_eq!(cells.len(), width);
        assert!(cells.iter().all(|s| !s.is_empty()
            && s.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b" /+_-.".contains(&b))));
        result.push('\n');
        result.push_str(row);
    }
    result
}

fn main() {
    let views = [
        project("continuous", 1386),
        project("drawings", 36),
        project("lamps", 16),
        project("pairing", 16),
        project("passage", 41),
        project("retention", 48),
        project("scans", 36),
        project("selection", 48),
        project("travel", 6),
        project("trough", 15),
        project("widths", 34),
        project("windows", 64),
        project("wires", 30),
    ];
    let html = fs::read_to_string(ROOM).unwrap();
    assert_eq!(html.matches(START).count(), 1);
    let (top, tail) = html.split_once(START).unwrap();
    let (old, end) = tail.split_once(END).unwrap();
    let new = views.join("\n");
    match env::args().skip(1).collect::<Vec<_>>().as_slice() {
        [cmd] if cmd == "--write" => {
            fs::write(ROOM, format!("{top}{START}{new}{END}{end}")).unwrap()
        }
        [cmd] if cmd == "--check" => assert!(old == new, "offline projection is stale"),
        _ => panic!("use --write or --check"),
    }
    println!("Riffle · {} tables · {} bytes", views.len(), new.len());
}
