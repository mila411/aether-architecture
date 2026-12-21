#![forbid(unsafe_code)]
//! Only project measured rows. The browser has no constitutive equations.
use std::fs;

fn table(name: &str, columns: &str, count: usize, keep: impl Fn(&[&str]) -> bool) -> String {
    let text = fs::read_to_string(format!("docs/kindling/{name}.csv")).unwrap();
    let mut lines = text.lines();
    let keys = lines.next().unwrap().split(',').collect::<Vec<_>>();
    let select = columns
        .split_whitespace()
        .map(|k| {
            if k == "row_number" {
                usize::MAX
            } else {
                keys.iter().position(|&x| x == k).unwrap()
            }
        })
        .collect::<Vec<_>>();
    let mut output = vec![format!("[\"{}\"]", columns.replace(' ', "\",\""))];
    let mut n = 0;
    for line in lines {
        let row = line.split(',').collect::<Vec<_>>();
        assert_eq!(keys.len(), row.len());
        n += 1;
        if !keep(&row) {
            continue;
        }
        let values = select
            .iter()
            .map(|&i| {
                if i == usize::MAX {
                    return n.to_string();
                }
                let x = row[i];
                assert!(
                    !x.is_empty()
                        && x.bytes()
                            .all(|c| c.is_ascii_alphanumeric() || b"_+.-".contains(&c))
                );
                if !matches!(keys[i], "state" | "mask") {
                    if x == "true" || x == "false" {
                        return x.to_owned();
                    }
                    if let Ok(v) = x.parse::<f64>() {
                        assert!(v.is_finite());
                        return x.to_owned();
                    }
                }
                format!("\"{x}\"")
            })
            .collect::<Vec<_>>()
            .join(",");
        output.push(format!("[{values}]"));
    }
    assert_eq!(n, count);
    format!("\"{name}\":[{}]", output.join(",\n"))
}

fn main() {
    let page = fs::read_to_string("docs/kindling/index.html").unwrap();
    let mark = "<script type=\"application/json\" id=\"measurements\">";
    let (before, tail) = page.split_once(mark).unwrap();
    let (_, after) = tail.split_once("</script>").unwrap();
    let all = |_: &[&str]| true;
    let wave = |r: &[&str]| matches!(r[0], "relay" | "first" | "balanced" | "loss");
    let data = [
        table("crossings","setting at key state tap0 tap1 tap2 charge0 charge1 charge2 ordinal0 ordinal1 ordinal2 duplicate",2048, |r|r[7].parse::<usize>().unwrap()<=24),
        table("halfway","row_number fork first2 peak dark_peak flat_peak",720,|r|r[11].contains('1') && !r[19].is_empty() && !r[19].contains('1')),
        table(
            "profile",
            "case contact bond temperature work tap",
            3264,
            all,
        ),
        table("paths", "case block line tap work heat", 3840, |r| {
            wave(r) && r[1].parse::<u32>().unwrap() <= 32
        }),
        table("waveform", "case line field", 22528, wave),
        table("turns", "case line bond turns", 792, |r| {
            wave(r) && r[3] == "true" && r[8].parse::<f64>().unwrap() == 1e-4
        }),
        table(
            "isolate",
            "case contact mode pre_work pre_motion thermal received radiated",
            780,
            |r| matches!(r[0], "relay" | "next"),
        ),
        table(
            "breaks",
            "case from first_charge received charged first last peak tap flat_tap",
            432,
            |r| matches!(r[0], "one" | "both"),
        ),
        table("seams", "mask tap estimate runs stiffer total", 924, all),
        table(
            "reuse",
            "round mask runs tap answer cold limited inferred",
            192,
            |r| r[0] == "0",
        ),
        table(
            "services",
            "case at key state ordinal0 ordinal1 ordinal2 fresh cached conflict duplicate",
            736,
            all,
        ),
        table(
            "survey",
            "path return load line grants radiated first last",
            4320,
            |r| r[2] == "0.5" && r[3] == "0.005" && r[4] == "1",
        ),
    ]
    .join(",\n");
    let updated = format!("{before}{mark}\n{{{data}}}\n</script>{after}");
    match std::env::args().nth(1).as_deref() {
        Some("--check") => assert!(page == updated, "regenerate the Kindling page"),
        None => print!("{updated}"),
        _ => panic!("usage: kindling_room [--check]"),
    }
}
