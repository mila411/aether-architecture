#![forbid(unsafe_code)]
//! A static measurement reader. The page contains no second physics solver.
use std::{env, fs};
const FILE: &str = "docs/harp/index.html";
const START: &str = "<script id=\"archive\" type=\"text/plain\">\n";
const END: &str = "</script>";

#[rustfmt::skip]
const SELECTION:&[(&str,usize,&str)]=&[
    ("motion", 2487, "case section event sites held potential light"),
    ("strip", 1920, "case site x w1 w2"),
    ("phase", 288, "period branch first_work second_work at24"),
    ("well_trace", 5967, "frequency_id width_id mode tick q p energy side strip"),
    ("wells", 945, "width_id mode t first_right first_capture first_release energy side strip"),
    ("window", 1009, "f states"),
    ("rest", 5, "target gear first first_lower neighbour_lower residual"),
    ("turn", 264, "n cut mode first site initial elastic work peak_pad end_pad local_gain beam"),
    ("split", 71, "case n dose tap opening compare level"),
    ("wheels", 284, "case n branch first split primary compare k1 margin1 level k2 margin2 reference"),
    ("duet", 113, "n onset site last_kick w1 w2 both reads"),
    ("duet_site", 256, "k q p q_disconnect q_replace q_no_q q_no_p q_bare"),
    ("duet_light", 508, "n k live live_power bare bare_power once once_power late late_power"),
    ("duet_controls", 904, "n branch first release reaction spin_change trip dark peak_q peak_pad"),
];

fn main() {
    let mut blocks = Vec::new();
    let mut total = 0;
    for &(name, size, keys) in SELECTION {
        let source = fs::read_to_string(format!("docs/harp/{name}.csv")).unwrap();
        let mut lines = source.lines();
        let head: Vec<_> = lines.next().unwrap().split(',').collect();
        let index = |s: &str| head.iter().position(|&k| k == s).unwrap();
        let selected: Vec<_> = keys.split_whitespace().map(index).collect();
        let mut out = vec![format!("@{name}"), keys.replace(' ', ",")];
        assert_eq!(lines.clone().count(), size);
        for line in lines {
            let cells: Vec<_> = line.split(',').collect();
            assert_eq!(cells.len(), head.len());
            let v = |s: &str| cells[index(s)];
            let n = |s: &str| v(s).parse::<f64>().unwrap();
            let keep = match name {
                "motion" => n("section") <= 32. * 64.,
                "strip" => n("section") == 24. * 64.,
                "phase" => n("gear") == 1. && n("cut") == 16. && n("n") == 64.,
                "wells" => n("n") == 64.,
                "rest" => v("axis") == "w",
                "duet" | "duet_controls" => v("case") == "base",
                _ => true,
            };
            if keep {
                assert!(!line.contains(['<', '>', '&', '@']));
                // Shortest round-trip spelling. Zero cells are cheap here.
                let values = selected
                    .iter()
                    .map(|&i| {
                        let s = cells[i];
                        if let Ok(x) = s.parse::<f64>() {
                            assert!(x.is_finite());
                            x.to_string()
                        } else {
                            s.to_owned()
                        }
                    })
                    .collect::<Vec<_>>();
                out.push(values.join(","));
                total += 1;
            }
        }
        assert!(out.len() > 2);
        blocks.push(out.join("\n"));
    }
    let source = fs::read_to_string(FILE).unwrap();
    let (head, tail) = source.split_once(START).unwrap();
    let (_, tail) = tail.split_once(END).unwrap();
    assert!(!tail.contains(START) && tail.trim_start().starts_with("<script>"));
    let data = blocks.join("\n");
    let built = format!("{head}{START}{data}\n{END}{tail}");
    match env::args().skip(1).collect::<Vec<_>>().as_slice() {
        [flag] if flag == "--write" => fs::write(FILE, built).unwrap(),
        [] => assert!(source == built, "stale Harp replay"),
        _ => panic!("harp_room [--write]"),
    }
    println!("Harp · {total} rows from {} checked tables", blocks.len());
}
