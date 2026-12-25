#![forbid(unsafe_code)]
//! Weft's offline reader. Preserve signs, leading zeroes and integer
//! probability weights verbatim. First run the independent archive check.
use std::{env, fs};
const ROOM: &str = "docs/weft/index.html";
const START: &str = "<script id=\"archive\" type=\"text/plain\">\n";
const END: &str = "\n</script>";

fn project(name: &str, n: usize) -> String {
    let raw = fs::read_to_string(format!("docs/weft/{name}.csv")).unwrap();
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
        project("circuit", 516),
        project("audition", 120),
        project("orders", 12),
        project("division", 128),
        project("dial", 26),
        project("curves", 570),
        project("forever", 5),
        project("gaps", 300),
        project("rises", 7),
        project("signs", 160),
        project("costs", 120),
        project("masks", 3556),
        project("walks", 10),
        project("panels", 301),
        project("sevens", 128),
        project("twins", 1032),
        project("perturb", 99),
        project("echoes", 660),
        project("judges", 28),
        project("standby", 8),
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
    println!("Weft · {} tables · {} bytes", views.len(), new.len());
}
