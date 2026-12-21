#![forbid(unsafe_code)]
//! Only project measured rows. The browser has no constitutive equations.
use std::fs;

fn table(name: &str, columns: &str, count: usize, keep: impl Fn(&[&str]) -> bool) -> String {
    let text = fs::read_to_string(format!("docs/vane/{name}.csv")).unwrap();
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
                            .all(|c| c.is_ascii_alphanumeric() || b"_+.-".contains(&c))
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
    let page = fs::read_to_string("docs/vane/index.html").unwrap();
    let mark = "<script type=\"application/json\" id=\"measurements\">";
    let (before, tail) = page.split_once(mark).unwrap();
    let (_, after) = tail.split_once("</script>").unwrap();

    let data = [
        table("alone","gain lag first second q1 gap1 travel out2 gap2 later",864,|r|r[1]=="8"),
        table("lean","gain seed contact share_b qb qc",4680,|r|r[3].parse::<usize>().unwrap()<=2048),
        table("drift","dwell past order b c energy4 p4",330,|r|r[7]=="1"),
        table("orbit","relation control read x gap home away field_error",1760,|r|matches!(r[1],"rest"|"matched"|"mirror")),
        table("paired","length gain lag relation forward backward remote near_travel far_travel",576,|r|r[3]=="8"),
        table("processes","swap retry fresh termination worker cut prep_b prep_c initial_b initial_c retry_b retry_c fresh_b fresh_c late_b late_c client comparisons unequal",72,|_|true),
    ]
    .join(",\n");
    let updated = format!("{before}{mark}\n{{{data}}}\n</script>{after}");
    match std::env::args().nth(1).as_deref() {
        Some("--check") => assert!(page == updated, "regenerate the Vane page"),
        None => print!("{updated}"),
        _ => panic!("usage: vane_room [--check]"),
    }
}
