#![forbid(unsafe_code)]
//! Refresh or check the offline room. Keep short round-trip decimal
//! spellings and read only the recorded experiments used by the page.
use std::{env, fs};
const OUT: &str = "docs/witness/index.html";
const BEGIN: &str = "<script id=\"archive\" type=\"text/plain\">\n";
#[rustfmt::skip]
const TABLES:&[(&str,usize,usize,&str)]=&[
    ("guide",1162,1162,"k past guide x v R T x_R v_R x_T v_T heat axial"),
    ("throws",2272,16,"past device release energy hit offset stop impact_heat margin"),
    ("sharing",129,129,"scale live once late bare"),
    ("standards",83,83,"case n qualified free solo parked slide reverse"),
    ("carriage",996,664,"case n device past roof margin stop"),
    ("words",1456,1088,"case n past pressure sequence"),
    ("cross",272,4,"body light first_R end_R"),
];
fn main() {
    let mut data = String::new();
    let mut rows = 0;
    for &(stem, count, keep, selection) in TABLES {
        let input = fs::read_to_string(format!("docs/witness/{stem}.csv")).unwrap();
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
            let main = || token("case") == "base" && token("n") == "64";
            if !match stem {
                "throws" => main() && matches!(token("device"), "solo" | "twin" | "halves" | "off"),
                "carriage" => matches!(token("device"), "slide" | "parked"),
                "words" => {
                    token("case") != "narrow"
                        && token("edge") == "start"
                        && token("substeps") == "1"
                }
                "cross" => main(),
                _ => true,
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
        [] => assert!(src == built, "Witness data changed"),
        _ => panic!("witness_room [--write]"),
    }
    println!("Witness · {rows} rows from {} tables", TABLES.len())
}
