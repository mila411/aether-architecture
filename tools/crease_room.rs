#![forbid(unsafe_code)]
//! Crease's offline reader. Preserve the precision and signs of
//! selected Rust records verbatim. First run the independent archive check.
use std::{env, fs};
const ROOM: &str = "docs/crease/index.html";
const START: &str = "<script id=\"archive\" type=\"text/plain\">\n";
const END: &str = "\n</script>";

fn project(name: &str, n: usize) -> String {
    let raw = fs::read_to_string(format!("docs/crease/{name}.csv")).unwrap();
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
        project("profiles", 1028),
        project("emitters", 257),
        project("orders", 108),
        project("equivalence", 14),
        project("masses", 28),
        project("echo", 48),
        project("arrivals", 2052),
        project("ports", 12),
        project("responses", 960),
        project("lengths", 24),
        project("pinned", 202),
        project("drag", 96),
        project("turns", 2895),
        project("ends", 75),
        project("wall", 1284),
        project("corners", 128),
        project("bounds", 96),
        project("map", 961),
        project("response", 132),
        project("delivery", 108),
        project("projection", 205),
        project("constant", 64),
        project("race", 6),
        project("replica", 315),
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
    println!("Crease · {} tables · {} bytes", views.len(), new.len());
}
