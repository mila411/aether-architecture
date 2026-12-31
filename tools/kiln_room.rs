#![forbid(unsafe_code)]
//! Rebuild the static observatory's embedded data. Run check_kiln first
//! for fingerprints, physical checks and an independent replay.
use std::{env, fs};
const PAGE: &str = "docs/kiln/index.html";
const OPEN: &str = "<script id=\"records\" type=\"text/plain\">\n";
const CLOSE: &str = "</script>";
#[rustfmt::skip]
const COLUMNS:&[(&str,&str)]=&[
    ("gate","mode q a c sign scale cap write_peak wait_peak r0 rl r1 t0 tl t1 peak1 peakl peak2 dry1 dryl dry2 n1 nl n2 future"),
    ("reads","boundary q press a c sign phase work t0 first dry peak"),
    ("edits","q a c control motion heat added_heat removed_heat skin span bias rms first dry peak"),
    ("input","q a c source primer gap in2 out2 speed first2 dry2"),
    ("balance","q a c control share intact_dry skin backing free cross first dry"),
    ("swap","q a c control temperature first dry visible"),
    ("prior","q a c control span0 bias0 dry1 peak1 span1 rms1 t1 dry2 peak2"),
    ("delay","q a c primer delay motion heat radius span bias rms skin dry first peak"),
    ("flux","q a c retain n time motion heat ta tb tc span bias rms"),
    ("age","boundary q a c time motion heat mean span bias rms skin_a skin_b skin_c defect returned vented"),
    ("front","q cells width sign cone predicted edge first sensitive gap2 gap8 dry_a dry_o tick_a tick_o"),
    ("packet","q stream scatter time variance"),
    ("trace","a c branch n skin_a skin_b skin_c body_a body_b body_c span bias rms motion heat y v e force limit slide dry heat_a heat_c"),
    ("profiles","a c branch n arm bin temperature bias"),
];
fn data() -> (String, usize) {
    let mut count = 0;
    let mut text = String::new();
    for &(name, columns) in COLUMNS {
        let src = fs::read_to_string(format!("docs/kiln/{name}.csv")).unwrap();
        let mut lines = src.lines();
        let names: Vec<_> = lines.next().unwrap().split(',').collect();
        let fields: Vec<_> = columns
            .split_whitespace()
            .map(|s| {
                assert_eq!(names.iter().filter(|&&v| v == s).count(), 1);
                names.iter().position(|&v| v == s).unwrap()
            })
            .collect();
        text.push_str(&format!("@{name} {columns}\n"));
        let mut n = 0;
        for line in lines {
            let cells: Vec<_> = line.split(',').collect();
            assert_eq!(names.len(), cells.len());
            let get = |s: &str| cells[names.iter().position(|&x| x == s).unwrap()];
            if name == "reads"
                && (get("a") != "-1"
                    || get("c") == "0"
                    || get("sign") != "1"
                    || matches!(get("phase"), "write" | "wait"))
            {
                continue;
            }
            for (j, &i) in fields.iter().enumerate() {
                let value = cells[i];
                assert!(
                    !value.is_empty()
                        && value
                            .bytes()
                            .all(|b| b.is_ascii_alphanumeric() || b"._-+".contains(&b))
                );
                if j > 0 {
                    text.push(' ');
                }
                text.push_str(value);
            }
            text.push('\n');
            n += 1;
        }
        assert!(n > 0);
        count += n;
    }
    (text, count)
}
fn main() {
    let args = env::args().skip(1).collect::<Vec<_>>();
    assert!(
        args.is_empty() || args == ["--write"],
        "kiln_room [--write]"
    );
    let page = fs::read_to_string(PAGE).unwrap();
    assert_eq!(page.matches(OPEN).count(), 1);
    let (top, tail) = page.split_once(OPEN).unwrap();
    let (present, end) = tail.split_once(CLOSE).unwrap();
    let (next, n) = data();
    if args.is_empty() {
        assert!(present == next, "run kiln_room --write");
    } else {
        fs::write(PAGE, format!("{top}{OPEN}{next}{CLOSE}{end}")).unwrap();
    }
    println!("Kiln room · {n} records from {} tables", COLUMNS.len());
}
