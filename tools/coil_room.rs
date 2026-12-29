#![forbid(unsafe_code)]
//! A static measurement reader. The page contains no second physics solver.
use std::{env, fs};
const FILE: &str = "docs/coil/index.html";
const START: &str = "<script id=\"archive\" type=\"text/plain\">\n";
const END: &str = "</script>";

const SELECTION:&[(&str,usize,&str)]=&[
    ("sections", 1061, "case tick light faces bends arms span_light motion steering work escape width closed visits in_a in_b pressed"),
    ("field", 1061, "case tick x0 x1 x2 x3 x4 x5 x6 x7 x8 x9 x10 x11 x12 x13 x14 x15 x16 x17 x18 x19 x20 x21 x22 x23 x24 x25 x26 x27 x28 x29 x30 x31 x32 x33 x34 x35 x36 x37 x38 x39 x40 x41 x42 x43 x44 x45 x46 x47 x48 x49 x50 x51 x52 x53 x54 x55 x56 x57 x58 x59 x60 x61 x62 x63 x64 x65 x66 x67 x68 x69 x70 x71 x72 x73 x74 x75 x76 x77 x78 x79 x80 x81 x82 x83 x84 x85 x86 x87 x88 x89 x90 x91 x92 x93 x94 x95 x96 x97 x98 x99 x100 x101 x102 x103 x104 x105 x106 x107 x108 x109 x110 x111 x112 x113 x114 x115 x116 x117 x118 x119 x120 x121 x122 x123 x124 x125 x126 x127"),
    ("pixels", 226, "case tick site impulse work"),
    ("clients", 30, "case cut load visits closed work escaped planes octets prefix identical exhausted wake dial"),
    ("gauge", 754, "study path n offset flight closed sign_a sign_b work_a work_b x_a x_b estimate error closest_cell"),
    ("registration", 150, "path n offset_cells first_loss returned skin guide span"),
    ("frontier", 8, "n energy cross"),
    ("decay", 1728, "n drag number tick work"),
    ("cycles", 5, "n drag closed over_1e_6 over_1e_12 over_1e_16 round ended unmoved_in_cycle"),
    ("brackets", 14, "n path mark low high"),
    ("aperture", 261, "scan clearance visits first second closed left mirror complete_same work_a work_b"),
    ("certificates", 9, "n drag time infinite quiet future"),
    ("taps", 395, "n path tap first second w_a w_b escaped"),
];

fn main() {
    let mut blocks = Vec::new();
    let mut total = 0;
    for &(name, size, keys) in SELECTION {
        let source = fs::read_to_string(format!("docs/coil/{name}.csv")).unwrap();
        let mut lines = source.lines();
        let head: Vec<_> = lines.next().unwrap().split(',').collect();
        let index = |s: &str| head.iter().position(|&k| k == s).unwrap();
        let selected: Vec<_> = keys.split_whitespace().map(index).collect();
        let mut out = vec![format!("@{name}"), keys.replace(' ', ",")];
        assert_eq!(lines.clone().count(), size);
        for line in lines {
            let cells: Vec<_> = line.split(',').collect();
            assert_eq!(cells.len(), head.len());
            let v = |s: &str| cells[index(s)];
            let n = |s: &str| v(s).parse::<f64>().unwrap();
            let keep = match name {
                "gauge" => v("study") == "offset" && n("n") == 64. && v("path") == "Free",
                "registration" => n("n") == 64.,
                "taps" => v("path") == "Free" && n("n") == 64.,
                "aperture" => v("scan") == "gap",
                "decay" => n("n") == 32.,
                "frontier" => n("energy") == 1. / 16384.,
                _ => true,
            };
            if keep {
                assert!(!line.contains(['<', '>', '&', '@']));
                // Shortest round-trip spelling. Zero cells are cheap here.
                let values = selected
                    .iter()
                    .map(|&i| {
                        let s = cells[i];
                        if let Ok(x) = s.parse::<f64>() {
                            assert!(x.is_finite());
                            x.to_string()
                        } else {
                            s.to_owned()
                        }
                    })
                    .collect::<Vec<_>>();
                out.push(values.join(","));
                total += 1;
            }
        }
        assert!(out.len() > 2);
        blocks.push(out.join("\n"));
    }
    let source = fs::read_to_string(FILE).unwrap();
    let (head, tail) = source.split_once(START).unwrap();
    let (_, tail) = tail.split_once(END).unwrap();
    assert!(!tail.contains(START) && tail.trim_start().starts_with("<script>"));
    let data = blocks.join("\n");
    let built = format!("{head}{START}{data}\n{END}{tail}");
    match env::args().skip(1).collect::<Vec<_>>().as_slice() {
        [flag] if flag == "--write" => fs::write(FILE, built).unwrap(),
        [] => assert!(source == built, "stale Coil replay"),
        _ => panic!("coil_room [--write]"),
    }
    println!("Coil · {total} rows from {} checked tables", blocks.len());
}
