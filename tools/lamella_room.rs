#![forbid(unsafe_code)]
//! Refresh or check the offline room. Keep short round-trip decimal
//! spellings and read only the recorded experiments used by the page.
use std::{env, fs};
const OUT: &str = "docs/lamella/index.html";
const BEGIN: &str = "<script id=\"archive\" type=\"text/plain\">\n";
#[rustfmt::skip]
const TABLES:&[(&str,usize,usize,&str)]=&[
    ("live",2381,2381,"case q tick c0_x c1_x c0_fs c1_fs c0_ps c1_ps y e"),
    ("fixed",2381,2381,"case q tick c0_x c1_x"),
    ("series",3525,3525,"case q tick live0 live1 fixed0 fixed1 y set"),
    ("trials",686,686,"id q shear z length mu limit live1_back fixed1_back live1_later fixed1_later live1_first live1_loss live1_x wave front paid receipt reaction slip reserve end_set early_set peak_set work read fresh prevent induce"),
    ("events",686,686,"id case past mode first_set f_peak d_band"),
    ("after",54,54,"id q live0_x live1_x fixed0_x fixed1_x end_set"),
    ("changes",54,54,"id case duration first_set flips last_write"),
    ("bounds",108,108,"id load dx0 dx1 ds retained held"),
    ("mirror",140,140,"case q kind until inputs difference state first cost hands gap a0_sign a1_sign a0_back a1_back b0_sign b1_sign b0_back b1_back a_peak b_peak"),
    ("shear",356,356,"q until shear fixed1_later live1_later live1_first live1_loss fixed1_back live1_back prevent induce"),
];
fn main() {
    let mut data = String::new();
    let mut rows = 0;
    for &(stem, count, keep, selection) in TABLES {
        let input = fs::read_to_string(format!("docs/lamella/{stem}.csv")).unwrap();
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
        [] => assert!(src == built, "Lamella data changed"),
        _ => panic!("lamella_room [--write]"),
    }
    println!("Lamella · {rows} rows from {} tables", TABLES.len())
}
