#![forbid(unsafe_code)]
//! Embed Rust observations in the offline instrument. No dynamics are
//! evaluated by its script. The write mode is explicit and reproducible.
use std::{env, fs};
const ROOM: &str = "docs/toll/index.html";
const START: &str = "<script id=\"archive\" type=\"text/plain\">\n";
const END: &str = "\n</script>";
fn main() {
    let mut blocks = vec![];
    for (name, rows) in [
        ("returns", 102),
        ("twins", 56),
        ("motion", 4608),
        ("light", 896),
        ("windows", 456),
        ("standby", 32),
        ("orbit", 1280),
        ("histories", 280),
        ("leak", 420),
        ("answers", 216),
        ("readout", 2688),
        ("shift", 1188),
        ("questions", 256),
        ("alarm", 858),
    ] {
        let csv = fs::read_to_string(format!("docs/toll/{name}.csv")).unwrap();
        assert!(csv
            .bytes()
            .all(|x| x.is_ascii_alphanumeric() || b",+-_.\n".contains(&x)));
        let mut it = csv.lines();
        assert_eq!(it.clone().count(), rows + 1);
        let head = it.next().unwrap();
        let mut take = vec![head];
        for row in it {
            let x: Vec<_> = row.split(',').collect();
            assert!(x.len() == head.split(',').count() && x.iter().all(|v| !v.is_empty()));
            if match name {
                "returns" => x[0] == "2048",
                "motion" => {
                    matches!(x[0], "all" | "before" | "after" | "dump")
                        && x[1].parse::<f64>().unwrap() <= 6.
                }
                "twins" | "light" => true,
                "windows" => x[0] == "1.25",
                "standby" => matches!(x[1], "together" | "opposed"),
                "orbit" => matches!(x[0], "++" | "-+"),
                "histories" => x[0] == "2048" && x[1] == "0.5" && x[2] == "0.4375",
                "leak" => x[0] == "2048",
                "answers" => x[0] == "2048",
                "readout" => true,
                "shift" => true,
                "questions" => x[0] == "2048",
                "alarm" => x[0] == "1024",
                _ => unreachable!(),
            } {
                take.push(row);
            }
        }
        assert!(take.len() > 1);
        blocks.push(format!("@{name}\n{}", take.join("\n")));
    }
    let source = fs::read_to_string(ROOM).unwrap();
    let (head, body) = source.split_once(START).unwrap();
    let (_, tail) = body.split_once(END).unwrap();
    assert!(!tail.contains(START));
    let built = format!("{head}{START}{}{END}{tail}", blocks.join("\n"));
    let args: Vec<_> = env::args().skip(1).collect();
    if args == ["--write"] {
        fs::write(ROOM, &built).unwrap();
    } else {
        assert!(args.is_empty(), "toll_room [--write]");
        assert!(built == source, "stale Toll replay");
    }
    println!(
        "Toll · {} embedded extracts match the checked tables",
        blocks.len()
    );
}
