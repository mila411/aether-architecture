#![forbid(unsafe_code)]
//! Rebuild the data island in the standalone room. The checked-in HTML
//! outside the island is the template. No latent simulation in the page.
use std::fs;
use std::path::Path;

fn select(name: &str, fields: &str, rows: usize, keep: impl Fn(&[&str]) -> bool) -> String {
    let csv = fs::read_to_string(format!("docs/refrain/{name}.csv")).unwrap();
    let mut lines = csv.lines();
    let header: Vec<_> = lines.next().unwrap().split(',').collect();
    let keys: Vec<_> = fields.split_whitespace().collect();
    let cols: Vec<_> = keys
        .iter()
        .map(|k| header.iter().position(|h| h == k).unwrap())
        .collect();
    let mut out = format!("\"{name}\":[{keys:?}");
    let mut count = 0;
    for line in lines {
        let cells: Vec<_> = line.split(',').collect();
        assert_eq!(cells.len(), header.len());
        if !keep(&cells) {
            continue;
        }
        let data: Vec<_> = cols.iter().map(|&i| cells[i]).collect();
        // The archive alphabet is deliberately narrower than JSON strings.
        assert!(data.iter().all(|s| s
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"+.-_".contains(&c))));
        out.push_str(",\n[\"");
        out.push_str(&data.join("\",\""));
        out.push_str("\"]");
        count += 1;
    }
    assert_eq!(count, rows, "{name}");
    out.push(']');
    out
}

fn main() {
    let template = fs::read_to_string(Path::new("docs/refrain/index.html")).unwrap();
    let start = "<script id=\"records\" type=\"application/json\">";
    let (head, rest) = template.split_once(start).unwrap();
    let (_, tail) = rest.split_once("</script>").unwrap();
    let data = [
        select(
            "arrivals",
            "detune background contact opposed aligned",
            64,
            |r| r[2].parse::<usize>().unwrap() < 16,
        ),
        select(
            "phase",
            "detune background example operation max_power_difference opposed aligned seen",
            24,
            |_| true,
        ),
        select(
            "budget",
            "generation first second selected fresh reverse first_wrong missed extra record",
            44,
            |_| true,
        ),
        select("words", "bench example word wanted seen", 2560, |_| true),
        select(
            "lineage",
            "generation example single opposed aligned faint",
            128,
            |_| true,
        ),
        select(
            "intervals",
            "generation first second delay peak at_peak cosine common_exact",
            68,
            |r| {
                matches!(r[0], "0" | "32")
                    && r[3] == "1"
                    && (r[2].is_empty() || r[1].parse::<usize>().unwrap() <= r[2].parse().unwrap())
            },
        ),
    ]
    .join(",\n");
    let output = format!("{head}{start}\n{{{data}}}\n</script>{tail}");
    match std::env::args().nth(1).as_deref() {
        None => print!("{output}"),
        Some("--check") => {
            if output != template {
                eprintln!("The embedded Refrain records differ from the archive");
                std::process::exit(1);
            }
        }
        _ => panic!("usage: refrain_room [--check]"),
    }
}
