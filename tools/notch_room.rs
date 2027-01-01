#![forbid(unsafe_code)]
//! Recreate the non-executable data island from the published tables.
//! Preserve scientific notation. Shorten ordinary display values to
//! seven decimal places. No threshold is decided using a chart pixel.
use std::{collections::BTreeMap, fmt::Write, fs};
const PAGE: &str = "docs/notch/index.html";
const START: &str = "<script type=\"text/plain\" id=\"measurements\">\n";
const END: &str = "</script>";
fn embed() -> String {
    let mut data = String::new();
    let mut total = 0;
    for (name, keys) in [
        ("passage", "scene load tick f x y work ink held"),
        (
            "resolution",
            "scene source rate probe inside load peak swept first first_ridge stored",
        ),
        (
            "atlas",
            "phase lever omega ridge plain_first first first_ridge captured",
        ),
        ("bath", "seed first locked swept max_work side first_ridge"),
        (
            "balance",
            "time n ready stored entered returned hit new_false",
        ),
        ("aging", "seed time side stored same continuous confined"),
        ("ceiling", "case seed ready stored energy"),
        ("paired", "case seed first ridge_tick stored"),
        (
            "witness",
            "tick f_a f_b x_a x_b work_a work_b p_a p_b local_gap",
        ),
        ("states", "site final_p_a final_p_b"),
        ("windows", "direction channel epsilon first_above"),
        ("distance", "offset whole local tip ink"),
        (
            "relay",
            "seed source tick f x z gain plain_gain ink held kinetic",
        ),
        (
            "after",
            "seed source first last_swept ridge_tick out buy strict bought extra after",
        ),
        ("loads", "case first blind purchase strict end"),
    ] {
        let csv = fs::read_to_string(format!("docs/notch/{name}.csv")).unwrap();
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
            let num = |k: &str| s(k).parse::<f64>().unwrap();
            let tick = || s("tick").parse::<usize>().unwrap();
            let keep = match name {
                "passage" => {
                    matches!(
                        s("scene"),
                        "edge" | "deep" | "born" | "late" | "dust" | "past"
                    ) && (tick() % 8 == 0 || matches!(tick(), 213 | 217 | 727))
                }
                "resolution" => s("ends") == "Turned" && s("source") == "blank",
                "atlas" => num("phase") >= 0.,
                "bath" => s("initial") == "0" && num("e0") < 0.28125,
                "aging" => s("clean_128") == "true",
                "after" => {
                    s("rate") == "32"
                        && s("probe") == "false"
                        && s("inside") == "false"
                        && matches!(
                            (s("seed"), s("source")),
                            ("8230", "like") | ("8487", "blank") | ("8635", "like")
                        )
                }
                "loads" => s("cold") == "false",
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
                if x.contains('.') && !x.contains('e') && name != "windows" {
                    let short = format!("{:.7}", x.parse::<f64>().unwrap());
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
        "Notch · {total} displayed records from {} tables",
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
        _ => panic!("notch_room [--write]"),
    }
}
