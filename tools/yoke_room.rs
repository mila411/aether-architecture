#![forbid(unsafe_code)]
//! Refresh the offline Yoke instruments from checked records. No
//! JavaScript simulation and no network access are needed to open them.
use std::{env, fs};
const INDEX: &str = "docs/yoke/index.html";
const START: &str = "<script id=\"archive\" type=\"text/plain\">\n";
const END: &str = "\n</script>";
fn main() {
    let mut tables = Vec::new();
    for &(name, n) in &[
        ("trials", 102),
        ("isolation", 96),
        ("hands", 204),
        ("fronts", 56),
        ("film", 1152),
        ("medium", 42),
        ("prefix", 18),
        ("processes", 128),
        ("teeth", 132),
        ("optics", 72),
        ("motion", 2048),
        ("orders", 64),
        ("arms", 264),
        ("lags", 132),
        ("costs", 102),
    ] {
        let csv = fs::read_to_string(format!("docs/yoke/{name}.csv")).unwrap();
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
                "trials" => x[1] == "2048" || x[0] == "edge",
                "hands" | "costs" | "fronts" | "isolation" => x[1] == "2048",
                "prefix" => x[0] == "2048",
                "film" => x[3].parse::<f64>().unwrap() >= 6.,
                "optics" => {
                    x[0] == "fit" && x[2] == "256" && x[4] == "1" && x[1] == x[3] && x[5] == "true"
                }
                "orders" => x[1] == "1024",
                "arms" => x[2] == "2048",
                "lags" => x[1] == "2048",
                "medium" => x[0] == "edge",
                "processes" => x[2] == "right",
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
        assert!(args.is_empty(), "yoke_room [--write]");
        assert!(
            next == html,
            "stale Yoke records, check the tables and use --write"
        );
        println!("Yoke · 15 embedded tables agree");
    }
}
