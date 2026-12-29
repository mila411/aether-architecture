#![forbid(unsafe_code)]
//! A static measurement reader. The page contains no second physics solver.
use std::{env, fs};
const FILE: &str = "docs/drum/index.html";
const START: &str = "<script id=\"archive\" type=\"text/plain\">\n";
const END: &str = "</script>";

const SELECTION: &[(&str, usize, &str)] = &[
    ("bands", 9090, "case t_end x front back pressure work"),
    ("witness", 28, "case n prefix work x1 x2 first_work last_light w1 w2"),
    ("survey", 459, "gap shift first second gap_hat shift_hat count w1 w2"),
    ("order", 95, "gap left right contrast coarse order fine"),
    ("return", 36, "length gap left right contrast order"),
    ("matched", 16, "case cells light price recoil front"),
    ("marks", 63, "case mark begin end centre work"),
    ("standby", 10, "flight policy left decision price extra marks first second gap_hat shift_hat display work"),
    ("retry", 124, "flight mark begin end centre cost"),
    ("alias", 48, "case n gap short flight local_prefix work_prefix second_end same_two delta_state price_a price_b"),
    ("probe", 216, "position start dose price free loaded difference equal_movie same_bin count same_pair second work"),
    ("antipodes", 414, "case bend dose k"),
    ("precision", 12, "bend dose loss k p"),
    ("quartic", 12, "profile quartic"),
    ("correction", 12, "bend scaled profile backward"),
    ("shapes", 36, "case bend dose k"),
];

fn main() {
    let mut blocks = Vec::new();
    let mut total = 0;
    for &(name, size, keys) in SELECTION {
        let source = fs::read_to_string(format!("docs/drum/{name}.csv")).unwrap();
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
                "antipodes" => n("n") == 256. && n("gap") == 8. && v("case") != "matched",
                "precision" | "quartic" | "shapes" | "correction" => n("n") == 256.,
                "witness" => n("n") == 32.,
                "survey" | "probe" | "matched" | "alias" => n("n") == 64.,
                "order" => n("bias") == 0.,
                "marks" => {
                    matches!(
                        v("case"),
                        "delay" | "reverse" | "moved" | "edge" | "edge_next" | "miss"
                    ) && n("mark") <= 3.
                }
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
        [] => assert!(source == built, "stale Drum replay"),
        _ => panic!("drum_room [--write]"),
    }
    println!("Drum · {total} rows from {} checked tables", blocks.len());
}
