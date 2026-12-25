#![forbid(unsafe_code)]
//! The room carries selected records from the same 28-table archive. Run
//! check_undertow before this projection, in particular before --write.
use std::{env, fs};

const ROOM: &str = "docs/undertow/index.html";
const START: &str = "<script id=\"archive\" type=\"text/plain\">\n";
const END: &str = "\n</script>";

fn table(name: &str, columns: &str, all: usize, selected: usize) -> String {
    let raw = fs::read_to_string(format!("docs/undertow/{name}.csv")).unwrap();
    let mut rows = raw.lines();
    let keys = rows.next().unwrap().split(',').collect::<Vec<_>>();
    let chosen = if columns.is_empty() {
        keys.clone()
    } else {
        columns.split_whitespace().collect()
    };
    let ids = chosen
        .iter()
        .map(|k| keys.iter().position(|z| z == k).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(rows.clone().count(), all, "{name}");
    let mut out = vec![format!("@{name}"), chosen.join(",")];
    for row in rows {
        let cells = row.split(',').collect::<Vec<_>>();
        assert_eq!(cells.len(), keys.len());
        let keep = match name {
            "field" => {
                cells[1].parse::<f64>().unwrap()
                    <= match cells[0] {
                        "A" | "B" => 10.,
                        "P" | "Q" => 8.,
                        "S" | "D" => 16.,
                        _ => unreachable!(),
                    }
            }
            "finite" => cells[0] == "P" && cells[3] == "shift",
            "locations" => cells[1] != "0",
            "clock" => cells[7] == "0.03125",
            "coherent" => cells[1] == "128",
            "aliases" => cells[1] == "32" && cells[3] == "2",
            "curves" => cells[0] == "A",
            _ => true,
        };
        if !keep {
            continue;
        }
        let r = ids
            .iter()
            .map(|&i| {
                let s = cells[i];
                assert!(
                    !s.is_empty()
                        && s.bytes()
                            .all(|b| b.is_ascii_alphanumeric() || b"/_.+-".contains(&b))
                );
                if let Ok(v) = s.parse::<f64>() {
                    assert!(v.is_finite());
                    v.to_string()
                } else {
                    s.to_owned()
                }
            })
            .collect::<Vec<_>>();
        out.push(r.join(","));
    }
    assert_eq!(out.len(), selected + 2, "{name}");
    out.join("\n")
}

fn main() {
    let views = [
        table("launches", "", 6, 6),
        table(
            "exchange",
            "case ratio age light local local_rate standing stream_gap",
            645,
            645,
        ),
        table("field", "", 1094, 550),
        table(
            "passages",
            "launch sheet flight light internal flux",
            24,
            24,
        ),
        table("finite", "directions age exact_peak comb_peak", 234, 13),
        table(
            "weight",
            "age uniform_energy central_energy tilt_energy",
            129,
            129,
        ),
        table("spread", "width turn power", 903, 903),
        table("curves", "turn age optical hidden flux", 390, 65),
        table("contact", "", 15, 15),
        table("flows", "", 23, 23),
        table("coherent", "case routed coherent", 32, 4),
        table("clock", "tick first second_net price wire", 180, 60),
        table("wires", "case view rule wire replies", 54, 54),
        table("separation", "", 54, 54),
        table(
            "twins",
            "age s_at_port d_at_port clear_gap clock_gap",
            129,
            129,
        ),
        table("locations", "sign age x radius", 910, 780),
        table(
            "rotors",
            "law sign age optical rotors maximum peak",
            650,
            650,
        ),
        table(
            "aliases",
            "directions free_peak free_difference positive_peak light_gap",
            30,
            8,
        ),
    ];
    let page = fs::read_to_string(ROOM).unwrap();
    assert_eq!(page.matches(START).count(), 1);
    let (before, tail) = page.split_once(START).unwrap();
    let (current, after) = tail.split_once(END).unwrap();
    let new = views.join("\n");
    match &env::args().skip(1).collect::<Vec<_>>()[..] {
        [s] if s == "--write" => {
            fs::write(ROOM, format!("{before}{START}{new}{END}{after}")).unwrap()
        }
        [s] if s == "--check" => {
            if current != new {
                let n = current
                    .lines()
                    .zip(new.lines())
                    .take_while(|(a, b)| a == b)
                    .count();
                panic!("room differs after {n} matching lines")
            }
        }
        _ => panic!("use --check or --write"),
    }
    println!(
        "Undertow — {} verified projections, {} bytes",
        views.len(),
        new.len()
    );
}
