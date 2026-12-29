#![forbid(unsafe_code)]
//! Refresh or check the offline room. Keep short round-trip decimal
//! spellings and read only the recorded experiments used by the page.
use std::{env, fs};
const OUT: &str = "docs/reprise/index.html";
const BEGIN: &str = "<script id=\"archive\" type=\"text/plain\">\n";
#[rustfmt::skip]
const TABLES:&[(&str,usize,usize,&str)]=&[
    ("trace",4988,1186,"past k light guide R T x v x_R v_R x_T v_T y u strain heat axial"),
    ("cross",20,20,"observer recipient operation axial y u stored at delivered x1967 x1973 x2020 R2020"),
    ("contacts",19309,214,"device past at event speed work"),
    ("runs",3768,3320,"case n device past at speed received seat first_pass back work_back signs misses held y strain"),
    ("windows",942,830,"case n device next paid oriented quiet until read last first matched pair four held marks returns misses"),
    ("residue",664,336,"mass drag past speed signs misses held y strain margin recall retained resolved"),
    ("changes",3720,930,"parameter value seat first_pass return misses signs held pair four"),
];
fn main() {
    let mut data = String::new();
    let mut rows = 0;
    for &(stem, count, keep, selection) in TABLES {
        let input = fs::read_to_string(format!("docs/reprise/{stem}.csv")).unwrap();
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
            let primary = || token("steps") == "1" && token("edge") == "start";
            if !match stem {
                "trace" => {
                    token("device") == "recall"
                        && matches!(token("past"), "once" | "late")
                        && token("k").parse::<usize>().unwrap() <= 2032
                }
                "contacts" => primary() && token("case") == "base" && token("n") == "64",
                "runs" | "windows" => primary(),
                "residue" => primary() && token("n") == "64",
                "changes" => token("past") == "once",
                "cross" => true,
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
                        x.to_string()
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
        [] => assert!(src == built, "Reprise data changed"),
        _ => panic!("reprise_room [--write]"),
    }
    println!("Reprise · {rows} rows from {} tables", TABLES.len())
}
