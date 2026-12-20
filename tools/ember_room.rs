#![forbid(unsafe_code)]
//! Rebuild the offline room from numeric readings. No new samples
//! between windows. Keep the surrounding HTML byte for byte.
use std::fs;

fn table(name: &str, cols: &str, len: usize, keep: impl Fn(&[&str]) -> bool) -> String {
    let text = fs::read_to_string(format!("docs/ember/{name}.csv")).unwrap();
    let mut lines = text.lines();
    let head = lines.next().unwrap().split(',').collect::<Vec<_>>();
    let index = cols
        .split_whitespace()
        .map(|s| head.iter().position(|&h| h == s).unwrap())
        .collect::<Vec<_>>();
    let mut rows = vec![format!("[\"{}\"]", cols.replace(' ', "\",\""))];
    let mut count = 0;
    for line in lines {
        count += 1;
        let row = line.split(',').collect::<Vec<_>>();
        assert_eq!(head.len(), row.len());
        if !keep(&row) {
            continue;
        }
        let fields = index
            .iter()
            .map(|&j| {
                let f = row[j];
                assert!(f
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || b"_+.-".contains(&c)));
                if f.is_empty() {
                    return "null".to_owned();
                }
                if let Ok(v) = f.parse::<f64>() {
                    assert!(v.is_finite());
                    return f.to_owned();
                }
                if f == "true" || f == "false" {
                    return f.to_owned();
                }
                format!("\"{f}\"")
            })
            .collect::<Vec<_>>();
        rows.push(format!("[{}]", fields.join(",")));
    }
    assert_eq!(count, len, "{name}");
    format!("\"{name}\":[{}]", rows.join(",\n"))
}
fn main() {
    let source = fs::read_to_string("docs/ember/index.html").unwrap();
    let marker = "<script id=\"records\" type=\"application/json\">";
    let (before, suffix) = source.split_once(marker).unwrap();
    let (_, after) = suffix.split_once("</script>").unwrap();
    let all = |_: &[&str]| true;
    let service="case time primary backup_turn backup_glow turn_spends glow_spends contacts death_prefix healthy_prefix quiet load";
    let late = "case time contacts incident_differences equal_suffix reserve load glow_spends";
    let data = [
        table(
            "feedback",
            "case end bright dark glow load pair_fuel witness_fuel",
            2816,
            all,
        ),
        table(
            "circuit",
            "case first_a first_b spent_a spent_b woke last after_input after_glow after_work",
            59,
            |r| matches!(r[0], "base" | "cut"),
        ),
        table(
            "onset",
            "case floor arrival_a arrival_b visible_a visible_b",
            85,
            |r| r[0] == "base",
        ),
        table("trajectory", "case end low high", 512, all),
        table(
            "controls",
            "case frequency_a frequency_b excursion credit",
            18,
            all,
        ),
        table("triples", "case first last last_port below", 9, all),
        table("joint_triples", "case first last last_port below", 7, all),
        table("stays", "case width changes returns longest", 69, |r| {
            r[1] == "fed"
        }),
        table(
            "joint_stays",
            "case width changes returns longest",
            63,
            |r| r[1] == "fed",
        ),
        table("dial", "case index after position prediction", 255, |r| {
            r[0] != "tied" && r[1].parse::<u32>().unwrap() >= 12
        }),
        table("closed", service, 56, all),
        table("services", service, 56, all),
        table("second", late, 14, all),
        table("late", late, 14, all),
    ]
    .join(",\n");
    let built = format!("{before}{marker}\n{{{data}}}\n</script>{after}");
    match std::env::args().nth(1).as_deref() {
        Some("--check") => assert!(source == built, "rebuild the Ember room from its tables"),
        None => print!("{built}"),
        _ => panic!("usage: ember_room [--check]"),
    }
}
