#![forbid(unsafe_code)]
//! Refresh the small read-only views used by the standalone observatory.
use std::{env, fs};

fn table(
    file: &str,
    count: usize,
    columns: &str,
    size: usize,
    keep: impl Fn(&[&str]) -> bool,
) -> String {
    let csv = fs::read_to_string(format!("docs/ebb/{file}.csv")).unwrap();
    let mut lines = csv.lines();
    let names = lines.next().unwrap().split(',').collect::<Vec<_>>();
    let ids = columns
        .split_whitespace()
        .map(|v| names.iter().position(|&x| x == v).unwrap())
        .collect::<Vec<_>>();
    let mut output = vec![format!("[\"{}\"]", columns.replace(' ', "\",\""))];
    assert_eq!(lines.clone().count(), count, "{file}");
    for line in lines {
        let row = line.split(',').collect::<Vec<_>>();
        assert_eq!(row.len(), names.len());
        if !keep(&row) {
            continue;
        }
        let cells = ids
            .iter()
            .map(|&i| {
                let value = row[i];
                assert!(
                    !value.is_empty()
                        && value
                            .bytes()
                            .all(|c| c.is_ascii_alphanumeric() || b".+-_".contains(&c))
                );
                if let Ok(v) = value.parse::<f64>() {
                    assert!(v.is_finite());
                    v.to_string()
                } else {
                    format!("\"{value}\"")
                }
            })
            .collect::<Vec<_>>();
        output.push(format!("[{}]", cells.join(",")));
    }
    assert_eq!(output.len(), size + 1, "{file}");
    format!("\"{file}\":[{}]", output.join(","))
}

fn main() {
    let views = [
        table(
            "forks",
            113,
            "exponent merger first_tick last_tick first_work",
            52,
            |r| r[0] != "-1" && r[2] != "1" && r[1].parse::<usize>().unwrap() <= 51,
        ),
        table("gauge", 56, "exponent work fixed_price", 51, |r| {
            (1..=51).contains(&r[0].parse::<usize>().unwrap())
        }),
        table(
            "slip",
            816,
            "exponent leak pooled highest first",
            357,
            |r| matches!(r[1], "0" | "0.01" | "0.05" | "0.1" | "0.2" | "0.287" | "1"),
        ),
        table(
            "processes",
            40,
            "preparation rule input actions copies originals duplicates",
            4,
            |r| matches!(r[0], "tie" | "late") && matches!(r[1], "4" | "never"),
        ),
        table(
            "scales",
            208,
            "profile levels first last changes shocks work",
            208,
            |_| true,
        ),
        table("tails", 76, "profile stress first last work", 4, |r| {
            r[1] == "0.03125"
        }),
        table("strokes", 12, "price count first last spent", 12, |_| true),
        table("phase", 65, "shift turns energy on off work", 65, |_| true),
        table("memory", 100, "age sign energy on off work", 100, |_| true),
        table("order", 84, "parts work first_fold ticks jobs", 11, |r| {
            r[0] == "equal" && r[2] == "1"
        }),
        table("window", 450, "exponent x forward", 150, |r| {
            r[1].starts_with('-')
        }),
        table(
            "union",
            18,
            "time energy_a energy_b shocks_a shocks_b forward",
            16,
            |r| r[0].parse::<f64>().unwrap() <= 10.,
        ),
        table("stamps", 40, "first", 1, |r| {
            r[0] == "b" && r[1] == "5.75" && r[2] == "0.0625"
        }),
        table("receipts", 8, "live late from_start from_cut", 1, |r| {
            r[0] == "b" && r[1] == "0.0625"
        }),
        table("visits", 7, "time shocks energy rate", 7, |_| true),
        table("shapes", 44, "last cases", 44, |_| true),
    ];
    let page = "docs/ebb/index.html";
    let html = fs::read_to_string(page).unwrap();
    let open = "<script id=\"evidence\" type=\"application/json\">";
    let (before, tail) = html.split_once(open).unwrap();
    let (_, after) = tail.split_once("</script>").unwrap();
    assert!(!after.contains(open));
    let target = format!(
        "{before}{open}\n{{{}}}\n</script>{after}",
        views.join(",\n")
    );
    match env::args().nth(1).as_deref() {
        Some("--check") => assert!(target == html, "ebb room is stale"),
        Some("--write") => fs::write(page, target).unwrap(),
        _ => panic!("provide --check or --write"),
    }
    println!("Ebb room matches {} projections.", views.len());
}
