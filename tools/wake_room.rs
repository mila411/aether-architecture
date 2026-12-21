#![forbid(unsafe_code)]
//! Only project measured rows. The browser has no constitutive equations.
use std::fs;

fn table(name: &str, columns: &str, count: usize, keep: impl Fn(&[&str]) -> bool) -> String {
    let text = fs::read_to_string(format!("docs/wake/{name}.csv")).unwrap();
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
                assert!(
                    !x.is_empty()
                        && x.bytes()
                            .all(|c| c.is_ascii_alphanumeric() || b"_+.-".contains(&c))
                );
                if keys[i] != "mask" {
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
    let page = fs::read_to_string("docs/wake/index.html").unwrap();
    let mark = "<script type=\"application/json\" id=\"measurements\">";
    let (before, tail) = page.split_once(mark).unwrap();
    let (_, after) = tail.split_once("</script>").unwrap();
    let all = |_: &[&str]| true;
    let field = |r: &[&str]| {
        matches!(r[0], "live" | "linear" | "gather" | "spot" | "rise")
            && r[1].parse::<usize>().unwrap() <= 128
    };
    let data = [
        table("field","case t i x y bond_x bond_y",10152,field),
        table("paths","case t motion common contrast bonds exported",1974,field),
        table("words12","mask edges translation reflection first delayed",924,all),
        table("cascade","mask case first incident",4625,|r|r[1]=="matched" || r[1]=="alone"),
        table("jitter","turn class by40 by160 first last",72,|r|r[1]=="one"&&r[0].starts_with(['0','1'])),
        table("inherit","case history old exact new eye rx_motion future_bonds replies",672,|r|matches!(r[0],"dark"|"flat"|"striped"|"blind_notch"|"notch")),
        table("withdrawals","history case grants",384,|r|matches!(r[1],"matched_blind"|"matched_paid")),
        table("twins","history mask grants motion",960,|r|r[0]=="parity" && r[1]=="live"),
        table("joint","case gap order delay prior_first first by16 grants",4896,|r|r[2]=="early"||r[2]=="late"),
        table("processes","case mask launched flying truth inherited grants next duplicates wrong reused truth3 slot3 reply3",168,|r|r[1]=="0"),
    ]
    .join(",\n");
    let updated = format!("{before}{mark}\n{{{data}}}\n</script>{after}");
    match std::env::args().nth(1).as_deref() {
        Some("--check") => assert!(page == updated, "regenerate the Wake page"),
        None => print!("{updated}"),
        _ => panic!("usage: wake_room [--check]"),
    }
}
