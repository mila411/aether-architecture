#![forbid(unsafe_code)]
//! Recreate the non-executable data island from the published tables.
//! Preserve scientific notation. Shorten ordinary display values to
//! up to eight decimal places. No threshold is decided using a chart pixel.
use std::{collections::BTreeMap, fmt::Write, fs};
const PAGE: &str = "docs/purl/index.html";
const START: &str = "<script type=\"text/plain\" id=\"measurements\">\n";
const END: &str = "</script>";
fn embed() -> String {
    let mut data = String::new();
    let mut total = 0;
    for (name, keys) in [
        ("local","role tick j n value side force power"),
        ("warm","seed result first gap second i j f1 f2"),
        ("still","seed result f1 f2"),
        ("unheard","n rate k old_a old_b well_a well_b place side equal z force"),
        ("distance","n rate arm radius separated same energy third early old_last birth confirm last"),
        ("motion","seed arm tick places s into part target well side z reserve force source_force"),
        ("release","seed rate arm fork i j into external emitted any at span span_j next next_j"),
        ("windows","case role tick j k place side force"),
        ("narrow","design rate first second b first_a second_step first_b impulse_a impulse_b dense whole clean_a clean_b"),
        ("neighbourhood","seed divisor rate dense whole"),
        ("reserved","design seed bits dense whole result"),
        ("lives","seed rate first_b at_b prior_b life"),
    ] {
        let csv = fs::read_to_string(format!("docs/purl/{name}.csv")).unwrap();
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
                "warm"|"still"=>s("result")=="repeat",
                "local"=>s("case")=="triple",
                "unheard"|"distance"=>s("n")!="128",
                "release"=>s("rate")=="512"&&matches!(s("seed"),"18"|"69"|"80"),
                "windows"=>matches!(s("role"),"return"|"first"),
                "reserved"=>s("bits")!="0"&&s("rate")=="64",
                "lives"=>matches!(s("rate"),"128"|"512"),
                _=>true
            };
            if !keep {
                continue;
            }
            for (j, &k) in pick.iter().enumerate() {
                if j > 0 {
                    data.push(',');
                }
                let x = v[k];
                if name!="local" && x.contains('.') && !x.contains('e') {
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
        "Purl · {total} displayed records from {} tables",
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
        _ => panic!("purl_room [--write]"),
    }
}
