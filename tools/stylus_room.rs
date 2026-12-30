#![forbid(unsafe_code)]
//! Refresh or check the offline room. Keep short round-trip decimal
//! spellings and read only the recorded experiments used by the page.
use std::{env, fs};
const OUT: &str = "docs/stylus/index.html";
const BEGIN: &str = "<script id=\"archive\" type=\"text/plain\">\n";
#[rustfmt::skip]
const TABLES:&[(&str,usize,usize,&str)]=&[
    ("strand",2048,2048,"t x y d other_x other_y other_d remote other_remote"),
    ("readings",5314,2072,"t name x y d core store tip foot"),
    ("work",35,3,"name before t cut_x cut_g need paid"),
    ("direction",455,65,"factor E0 heat first g_first x g d"),
    ("pairing",1092,290,"mode t x0 g0 d0 f0 x1 g1 d1 f1"),
    ("ring",235,7,"q until max_x max_dry equal fixed"),
    ("flights",13080,2320,"id mode t x g d"),
    ("lengths",384,384,"q length far low entries first loss again fixed d"),
];
fn main() {
    let mut data = String::new();
    let mut rows = 0;
    for &(stem, count, keep, selection) in TABLES {
        let input = fs::read_to_string(format!("docs/stylus/{stem}.csv")).unwrap();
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
                "strand" | "lengths" => true,
                "readings" => matches!(token("name"), "give" | "near" | "far"),
                "work" => token("q") == "4" && matches!(token("name"), "give" | "near" | "far"),
                "direction" => token("q") == "4",
                "ring" => token("mode") == "mixed" && token("id") == "3327",
                "pairing" => (6816..=6960).contains(&tick()),
                "flights" => {
                    matches!(token("id"), "99" | "78" | "2829" | "3327")
                        && (6816..=6960).contains(&tick())
                }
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
        [] => assert!(src == built, "Stylus data changed"),
        _ => panic!("stylus_room [--write]"),
    }
    println!("Stylus · {rows} rows from {} tables", TABLES.len())
}
