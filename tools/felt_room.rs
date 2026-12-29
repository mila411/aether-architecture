#![forbid(unsafe_code)]
//! Refresh or check the offline room. Keep short round-trip decimal
//! spellings and read only the recorded experiments used by the page.
use std::{env, fs};
const OUT: &str = "docs/felt/index.html";
const BEGIN: &str = "<script id=\"archive\" type=\"text/plain\">\n";
#[rustfmt::skip]
const TABLES:&[(&str,usize,usize,&str)]=&[
    ("traces",20072,3686,"device case tick B shoe_B C into_pad sent into_C"),
    ("retreat",2048,453,"tick x y sent C"),
    ("marks",567,378,"device case q site start leave last_motion x y holds"),
    ("release",7,7,"q peak blank flight B0 B1 to_C back dry slip numerical link"),
    ("replay",7,7,"q peak_force_ratio first last energy"),
    ("return",168,168,"q first z B fixed"),
    ("prefix",552,426,"k part B_at_k start leave C sent local"),
    ("fork",7,7,"q first_C change_C disagreements B B2 C C2"),
    ("fork_trace",1855,1098,"tick B B2 C C2 sign sign2"),
    ("pulse",942,942,"device q gap fraction B pad C blank_B first_C fixed energy"),
    ("approach",576,576,"device case_in tick field B_x C_x B_ref_x C_ref_x rB rC class_B class_C"),
    ("future",1992,194,"case n past B_x B_ref_x rB class_B"),
    ("range",1992,1992,"case n past device case_in first_C blank_B blank_C B C fixed"),
];
fn main() {
    let mut data = String::new();
    let mut rows = 0;
    for &(stem, count, keep, selection) in TABLES {
        let input = fs::read_to_string(format!("docs/felt/{stem}.csv")).unwrap();
        let mut lines = input.lines();
        let head = lines.next().unwrap().split(',').collect::<Vec<_>>();
        assert_eq!(lines.clone().count(), count);
        let idx = |name: &str| head.iter().position(|&s| s == name).unwrap();
        let columns = selection.split_whitespace().map(idx).collect::<Vec<_>>();
        data.push_str(&format!("@{stem}\n{}\n", selection.replace(' ', ",")));
        let before = rows;
        for line in lines {
            let fields = line.split(',').collect::<Vec<_>>();
            assert_eq!(fields.len(), head.len());
            let token = |name| fields[idx(name)];
            let tick = || token("tick").parse::<usize>().unwrap();
            if !match stem {
                "traces" => match token("device") {
                    "hold" | "echo" => token("case") != "tail" && (668..=1240).contains(&tick()),
                    "shed" => (2720..=3168).contains(&tick()),
                    _ => false,
                },
                "retreat" => (668..=1120).contains(&tick()),
                "marks" => token("site") != "A",
                "prefix" => token("q") == "4",
                "fork_trace" => (670..=1250).contains(&tick()) || (2700..=3300).contains(&tick()),
                "future" => {
                    token("device") == "hold" && token("case_in") == "main" && token("fixed") == "0"
                }
                "approach" | "release" | "replay" | "return" | "fork" | "pulse" | "range" => true,
                _ => unreachable!(),
            } {
                continue;
            }
            let line = columns
                .iter()
                .map(|&i| {
                    let s = fields[i];
                    assert!(s
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || "._-+".contains(c)));
                    if let Ok(x) = s.parse::<f64>() {
                        assert!(x.is_finite());
                        if x == 0. {
                            "0".to_string()
                        } else {
                            let plain = x.to_string();
                            let exp = format!("{x:e}");
                            if exp.len() < plain.len() {
                                exp
                            } else {
                                plain
                            }
                        }
                    } else {
                        s.to_string()
                    }
                })
                .collect::<Vec<_>>()
                .join(",");
            data.push_str(&line);
            data.push('\n');
            rows += 1;
        }
        assert_eq!(rows - before, keep)
    }
    let src = fs::read_to_string(OUT).unwrap();
    let (head, rest) = src.split_once(BEGIN).unwrap();
    let (_, tail) = rest.split_once("</script>").unwrap();
    assert!(tail.trim_start().starts_with("<script>") && !tail.contains(BEGIN));
    let built = format!("{head}{BEGIN}{data}</script>{tail}");
    match env::args().skip(1).collect::<Vec<_>>().as_slice() {
        [arg] if arg == "--write" => fs::write(OUT, built).unwrap(),
        [] => assert!(src == built, "Felt data changed"),
        _ => panic!("felt_room [--write]"),
    }
    println!("Felt · {rows} rows from {} tables", TABLES.len())
}
