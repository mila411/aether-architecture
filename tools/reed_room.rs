#![forbid(unsafe_code)]
//! Refresh the offline Reed instruments from checked records. No
//! JavaScript simulation and no network access are needed to open them.
use std::{env, fs};
const INDEX: &str = "docs/reed/index.html";
const START: &str = "<script id=\"archive\" type=\"text/plain\">\n";
const END: &str = "\n</script>";
fn main() {
    let mut tables = Vec::new();
    for &(name, n) in &[
        ("trials", 92),
        ("ends", 184),
        ("film", 2313),
        ("path", 2289),
        ("transfer", 80),
        ("medium", 70),
        ("copies", 16),
        ("heat", 180),
        ("probe", 18),
        ("pressure", 240),
        ("optics", 600),
        ("screen", 220),
        ("openings", 1625),
        ("processes", 144),
    ] {
        let csv = fs::read_to_string(format!("docs/reed/{name}.csv")).unwrap();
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
        let mut rows = csv.lines();
        let mut keep = vec![rows.next().unwrap()];
        for line in rows {
            let x = line.split(',').collect::<Vec<_>>();
            let selected = match name {
                "trials" | "ends" => x[1] == "1024",
                "copies" => x[1] == "2048",
                "optics" | "pressure" => x[1] == "2048" && x[2] == "8192",
                "film" => {
                    matches!(
                        x[0],
                        "loop" | "empty" | "separate" | "quiet" | "short" | "enough"
                    ) && x[1].parse::<f64>().unwrap() >= 6.
                }
                "path" => {
                    matches!(x[0], "released" | "held")
                        && (7.5..=11.).contains(&x[2].parse::<f64>().unwrap())
                }
                "screen" => x[2] == "65" && x[3] == "256" && x[4] == "720",
                "medium" => x[0] == "edge",
                _ => true,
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
        assert!(args.is_empty(), "reed_room [--write]");
        assert!(
            next == html,
            "stale Reed records, check the tables and use --write"
        );
        println!("Reed · 14 embedded tables agree");
    }
}
