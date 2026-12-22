#![forbid(unsafe_code)]
//! Only project measured rows. The browser has no constitutive equations.
use std::fs;

fn table(name: &str, columns: &str, count: usize, keep: impl Fn(&[&str]) -> bool) -> String {
    let text = fs::read_to_string(format!("docs/span/{name}.csv")).unwrap();
    let mut lines = text.lines();
    let keys = lines.next().unwrap().split(',').collect::<Vec<_>>();
    let select = columns
        .split_whitespace()
        .map(|k| keys.iter().position(|&x| x == k).unwrap())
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
                let x = row[i];
                if x.is_empty() {
                    return "null".to_owned();
                }
                assert!(
                    !x.is_empty()
                        && x.bytes()
                            .all(|c| c.is_ascii_alphanumeric() || b"_+.-!|=~/?".contains(&c))
                );
                {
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
    let page = fs::read_to_string("docs/span/index.html").unwrap();
    let mark = "<script type=\"application/json\" id=\"measurements\">";
    let (before, tail) = page.split_once(mark).unwrap();
    let (_, after) = tail.split_once("</script>").unwrap();

    let data = [
        table("reciprocal","sub beta mode old_d old_w d w truth decision_a decision_b foot_a foot_b book_a book_b work",28,|_|true),
        table("scene","id turn step clear r_n r_left r_right r_peak a_n a_left a_right a_peak b_n b_left b_right b_peak gate_a gate_b input decision",5124,|_|true),
        table("shared","id flip event step site longest span d w read_d read_w trace now truth decision",768,|r|r[0]==r[1] && r[10]=="0" && (r[0]=="71" || r[0]=="3")),
        table("holdout","id drag event step site longest d w now trace read_d read_w close truth decision",360,|_|true),
        table("processes","mode branch turn right left to_left to_right right_reply left_reply target_right target_left",28,|_|true),
        table("twins","side sub branch d w was_d was_w truth decision",28,|r|r[1]=="1"),
        table("parts","id flip event kept trace decision peak_delta",72,|r|r[1]=="0" && r[0]=="71" && r[2]=="6"),
        table("pressure","mode offset amount old new bare corrected truth d w old_d old_w work",76,|r|r[3]=="0" && r[4]=="1"),
    ]
    .join(",\n");
    let updated = format!("{before}{mark}\n{{{data}}}\n</script>{after}");
    match std::env::args().nth(1).as_deref() {
        Some("--check") => assert!(page == updated, "regenerate the Span page"),
        None => print!("{updated}"),
        _ => panic!("usage: span_room [--check]"),
    }
}
