#![forbid(unsafe_code)]
//! Embed only observed quantities. Keep the HTML around the island intact.
//! Run from the root. The output goes to stdout, never to the input file.
use std::fs;

fn table(name: &str, columns: &str, rows: usize) -> String {
    let csv = fs::read_to_string(format!("docs/undertone/{name}.csv")).unwrap();
    let mut lines = csv.lines();
    let header: Vec<_> = lines.next().unwrap().split(',').collect();
    let selected: Vec<_> = columns
        .split_whitespace()
        .map(|k| header.iter().position(|&h| h == k).unwrap())
        .collect();
    let mut parts = vec![format!("[\"{}\"]", columns.replace(' ', "\",\""))];
    for line in lines {
        let row: Vec<_> = line.split(',').collect();
        assert_eq!(header.len(), row.len());
        let cells = selected
            .iter()
            .map(|&i| {
                let s = row[i];
                assert!(s
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || b"_+.-".contains(&c)));
                if s.is_empty() {
                    "null".to_owned()
                } else if let Ok(v) = s.parse::<f64>() {
                    assert!(v.is_finite());
                    s.to_owned()
                } else {
                    format!("\"{s}\"")
                }
            })
            .collect::<Vec<_>>();
        parts.push(format!("[{}]", cells.join(",")));
    }
    assert_eq!(parts.len(), rows + 1, "{name}");
    format!("\"{name}\":[{}]", parts.join(",\n"))
}

fn main() {
    let source = fs::read_to_string("docs/undertone/index.html").unwrap();
    let marker = "<script id=\"records\" type=\"application/json\">";
    let (head, rest) = source.split_once(marker).unwrap();
    let (_, tail) = rest.split_once("</script>").unwrap();
    let data = [
        table("orbit", "end p0 p1 p2 leader", 4096),
        table("turns", "case gap end leader", 413),
        table("perturb", "epsilon case gap end leader", 1250),
        table(
            "single",
            "gap transmission delay initial previous fraction",
            360,
        ),
        table("lineage", "gap stage previous fraction", 112),
        table("bands", "diffusion gap generation exact", 1008),
        table("local", "diffusion gap generation exact", 504),
        table("modes", "case sites bin estimate replay_error", 9),
        table("profiles", "case site basis", 138),
        table(
            "distances",
            "generation level instrument error_bound unique",
            528,
        ),
    ]
    .join(",\n");
    let built = format!("{head}{marker}\n{{{data}}}\n</script>{tail}");
    match std::env::args().nth(1).as_deref() {
        Some("--check") => assert!(
            source == built,
            "rebuild the Undertone room from the CSV files"
        ),
        None => print!("{built}"),
        _ => panic!("usage: undertone_room [--check]"),
    }
}
