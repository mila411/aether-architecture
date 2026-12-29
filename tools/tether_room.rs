#![forbid(unsafe_code)]
//! Refresh or check the offline room. Keep short round-trip decimal
//! spellings and read only the recorded experiments used by the page.
use std::{env, fs};
const OUT: &str = "docs/tether/index.html";
const BEGIN: &str = "<script id=\"archive\" type=\"text/plain\">\n";
#[rustfmt::skip]
const TABLES:&[(&str,usize,usize,&str)]=&[
    ("waves",16134,16134,"device past tick launch left right return"),
    ("trace",5448,5448,"device past k guide R T x v x_R v_R x_T v_T drum y u far line"),
    ("rest",104,104,"device past cut copy clear x first_change"),
    ("runs",5540,4980,"case n device past strike speed near far seat both wake clear x stayed"),
    ("windows",1385,1245,"case n device next oriented correct stayed isolated quiet read last four"),
    ("mix",2479,2479,"split tick intact one two base flip1 flip2 scale1 scale2"),
    ("branches",2232,16,"split copy first x high low"),
    ("exchange",1740,1740,"offset q edge past source copy tick first x high low changed"),
    ("phase",1084,1084,"pass mass k g q edge bare_tick late_tick host bare late bare_high late_high energy changed first x high pointer recipient line at_pointer at_recipient at_line"),
];
fn main() {
    let mut data = String::new();
    let mut rows = 0;
    for &(stem, count, keep, selection) in TABLES {
        let input = fs::read_to_string(format!("docs/tether/{stem}.csv")).unwrap();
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
            let primary = || token("q") == "4" && token("edge") == "start";
            if !match stem {
                "runs" | "windows" => primary(),
                "branches" => token("pass") == "selected",
                "waves" | "trace" | "rest" | "exchange" | "mix" | "phase" => true,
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
        [] => assert!(src == built, "Tether data changed"),
        _ => panic!("tether_room [--write]"),
    }
    println!("Tether · {rows} rows from {} tables", TABLES.len())
}
