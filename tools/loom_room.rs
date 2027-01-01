#![forbid(unsafe_code)]
//! Recreate the non-executable data island from the published tables.
//! Preserve scientific notation. Shorten ordinary display values to
//! up to eight decimal places. No threshold is decided using a chart pixel.
use std::{collections::BTreeMap, fmt::Write, fs};
const PAGE: &str = "docs/loom/index.html";
const START: &str = "<script type=\"text/plain\" id=\"measurements\">\n";
const END: &str = "</script>";
fn embed() -> String {
    let mut data = String::new();
    let mut total = 0;
    for (name, keys) in [
        (
            "orbits",
            "seed copy t map old_z new_z old_energy new_energy",
        ),
        (
            "passage",
            "seed t map_a map_b z_a z_b to_z_a to_z_b near_new difference",
        ),
        ("pressure", "seed arm step z v a b disc reserve side work"),
        ("flight", "temp copy t map from_z to_z b0 b1 to_energy"),
        ("receivers", "seed copy off longest gain work"),
        ("partners", "seed old site quiet one site_one a_one b_one"),
        (
            "blind",
            "seed temp start copy first i a second j b gap gain result pair",
        ),
        ("reserved", "temp result paid"),
    ] {
        let csv = fs::read_to_string(format!("docs/loom/{name}.csv")).unwrap();
        assert!(csv
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b",_+.-\n".contains(&b)));
        let mut lines = csv.lines();
        let fields: BTreeMap<_, _> = lines
            .next()
            .unwrap()
            .split(',')
            .enumerate()
            .map(|(i, key)| (key, i))
            .collect();
        let pick: Vec<_> = keys.split(' ').map(|k| fields[k]).collect();
        let mut n = 0;
        writeln!(data, "@{name}\n{}", keys.replace(' ', ",")).unwrap();
        for line in lines {
            let v: Vec<_> = line.split(',').collect();
            assert_eq!(fields.len(), v.len());
            let s = |k: &str| v[fields[k]];
            let keep = match name {
                "orbits" => true,
                "passage" | "partners" => s("seed") == "1624",
                "pressure" => {
                    matches!(s("seed"), "1846" | "1624" | "1589" | "674")
                        && matches!(s("arm"), "free" | "off")
                }
                "receivers" => s("rate") == "64",
                "blind" => {
                    s("copy") == "0"
                        || (s("start") == "local" && matches!(s("pair"), "repeat" | "reverse"))
                }
                "reserved" => s("launch") == "both",
                _ => true,
            };
            if !keep {
                continue;
            }
            for (j, &k) in pick.iter().enumerate() {
                if j > 0 {
                    data.push(',');
                }
                let x = v[k];
                if x.contains('.')
                    && !x.contains('e')
                    && !matches!(x, "0.0000152587890625" | "0.000244140625")
                {
                    let short = format!("{:.8}", x.parse::<f64>().unwrap());
                    let trimmed = short.trim_end_matches('0').trim_end_matches('.');
                    data.push_str(if trimmed == "-0" { "0" } else { trimmed });
                } else {
                    data.push_str(x);
                }
            }
            data.push('\n');
            n += 1;
        }
        assert!(n > 0, "empty {name}");
        total += n;
    }
    println!(
        "Loom · {total} displayed records from {} tables",
        data.matches('@').count()
    );
    data
}
fn main() {
    let page = fs::read_to_string(PAGE).unwrap();
    let (head, tail) = page.split_once(START).expect("data opening");
    let (old, foot) = tail.split_once(END).expect("data closing");
    let data = embed();
    match std::env::args().skip(1).collect::<Vec<_>>().as_slice() {
        [] => assert!(old == data, "outdated embedded data"),
        [f] if f == "--write" => {
            fs::write(PAGE, format!("{head}{START}{data}{END}{foot}")).unwrap()
        }
        _ => panic!("loom_room [--write]"),
    }
}
