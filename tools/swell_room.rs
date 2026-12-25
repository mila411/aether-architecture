#![forbid(unsafe_code)]
//! Swell's offline reader. Preserve the precision and signs of
//! selected Rust records verbatim. First run the independent archive check.
use std::{env, fs};
const ROOM: &str = "docs/swell/index.html";
const START: &str = "<script id=\"archive\" type=\"text/plain\">\n";
const END: &str = "\n</script>";

fn project(name: &str, n: usize) -> String {
    let raw = fs::read_to_string(format!("docs/swell/{name}.csv")).unwrap();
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
        project("shafts", 966),
        project("boxes", 25),
        project("standby", 45),
        project("orbit", 289),
        project("late", 481),
        project("direction", 1630),
        project("steering", 194),
        project("duration", 388),
        project("places", 65),
        project("fork", 483),
        project("travel", 488),
        project("extrema", 30),
        project("resonance", 804),
        project("lengths", 1215),
        project("regions", 1681),
        project("bridge", 128),
        project("flux", 1272),
        project("rises", 8),
        project("meters", 18),
        project("marginal", 97),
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
    println!("Swell · {} tables · {} bytes", views.len(), new.len());
}
