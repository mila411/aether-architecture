#![forbid(unsafe_code)]
//! Refresh or check the offline room. Keep short round-trip decimal
//! spellings and read only the recorded experiments used by the page.
use std::{env, fs};
const OUT: &str = "docs/trestle/index.html";
const BEGIN: &str = "<script id=\"archive\" type=\"text/plain\">\n";
#[rustfmt::skip]
const TABLES:&[(&str,usize,usize,&str)]=&[
    ("hidden",8506,1804,"case t x y gap incident"),
    ("traces",11131,2735,"case t Bx By Bp Cx Cy send incident terminal received"),
    ("prefix",134,50,"end b_end first final low energy"),
    ("scale",6148,6148,"charge k t hand other_hand scale other_scale gap other_gap"),
    ("loop",4845,3615,"case t Cx Cy from_C to_B sent to_C"),
    ("friction",369,369,"q drag case third first gap"),
    ("previous",705,42,"case feet C first B"),
    ("roads",1328,1328,"row case n past speed device B_blank B C g_first g_blank g"),
    ("boost",21,3,"choice u"),
];
fn main() {
    let mut data = String::new();
    let mut rows = 0;
    for &(stem, count, keep, selection) in TABLES {
        let input = fs::read_to_string(format!("docs/trestle/{stem}.csv")).unwrap();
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
            let tick = || token("t").parse::<usize>().unwrap();
            if !match stem {
                "hidden" => {
                    ["level_cut", "level_only", "level_omit", "tilt_cut"].contains(&token("case"))
                        && (2700..=3150).contains(&tick())
                }
                "traces" => {
                    (token("case") == "cut" && (640..=968).contains(&tick()))
                        || (["cut", "flip", "omit", "only", "split", "attached"]
                            .contains(&token("case"))
                            && (2700..=3100).contains(&tick()))
                }
                "prefix" => token("q") == "4",
                "scale" => true,
                "loop" => {
                    (2700..=2990).contains(&tick())
                        || (4750..=4900).contains(&tick())
                        || (6800..=7080).contains(&tick())
                }
                "friction" => true,
                "previous" => {
                    token("name") == "pair"
                        && token("q") == "4"
                        && (token("feet") == "fixed" || token("shared") == "1")
                }
                "roads" => true,
                "boost" => token("q") == "4",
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
        [] => assert!(src == built, "Trestle data changed"),
        _ => panic!("trestle_room [--write]"),
    }
    println!("Trestle · {rows} rows from {} tables", TABLES.len())
}
