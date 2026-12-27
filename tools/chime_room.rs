#![forbid(unsafe_code)]
//! Refresh the offline Chime instruments from checked records. No
//! JavaScript simulation and no network access are needed to open them.
use std::{env, fs};
const INDEX: &str = "docs/chime/index.html";
const START: &str = "<script id=\"archive\" type=\"text/plain\">\n";
const END: &str = "\n</script>";
fn main() {
    let mut tables = Vec::new();
    for &(name, n) in &[
        ("audit", 155),
        ("motion", 1280),
        ("posts", 150),
        ("visible", 120),
        ("ebb", 50),
        ("perturb", 285),
        ("replay", 25),
        ("materials", 800),
        ("dark", 192),
        ("afterglow", 1536),
        ("jobs", 504),
        ("flow", 3840),
        ("scan", 1080),
        ("catch", 24),
    ] {
        let csv = fs::read_to_string(format!("docs/chime/{name}.csv")).unwrap();
        let mut lines = csv.lines();
        let width = lines.next().unwrap().split(',').count();
        assert_eq!(lines.clone().count(), n);
        assert!(csv
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b",+-_. \n".contains(&b)));
        for row in lines {
            assert_eq!(row.split(',').count(), width);
            assert!(row.split(',').all(|x| !x.is_empty()))
        }
        let mut rows = csv.lines();
        let mut keep = vec![rows.next().unwrap()];
        for line in rows {
            let x = line.split(',').collect::<Vec<_>>();
            let selected = match name {
                "audit" => x[0] == "2048" && x[1] == "tuned",
                "motion" => x[1].parse::<f64>().unwrap() >= 11.,
                "posts" => x[0] == "2048",
                "visible" => x[0] == "2048",
                "perturb" => x[0] == "2048",
                "replay" => x[0] == "2048",
                "materials" => x[0] == "512",
                "dark" => x[0] == "2048" && x[1] == "flip",
                "afterglow" => (2.0..=6.).contains(&x[2].parse::<f64>().unwrap()),
                "jobs" => x[0] == "2048",
                "flow" => {
                    matches!(x[0], "flip" | "ring" | "cascade")
                        && matches!(x[1], "dump" | "back")
                        && x[3].parse::<f64>().unwrap() <= 8.
                }
                "scan" => x[0] == "1024",
                "ebb" | "catch" => true,
                _ => unreachable!(),
            };
            if selected {
                keep.push(line);
            }
        }
        assert!(keep.len() > 1);
        tables.push(format!("@{name}\n{}", keep.join("\n")));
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
        assert!(args.is_empty(), "chime_room [--write]");
        assert!(
            next == html,
            "stale Chime records, check the tables and use --write"
        );
        println!("Chime · 14 embedded tables agree");
    }
}
