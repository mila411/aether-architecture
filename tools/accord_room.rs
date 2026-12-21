#![forbid(unsafe_code)]
//! Only project measured rows. The browser has no constitutive equations.
use std::fs;

fn table(name: &str, columns: &str, count: usize, keep: impl Fn(&[&str]) -> bool) -> String {
    let text = fs::read_to_string(format!("docs/accord/{name}.csv")).unwrap();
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
    let page = fs::read_to_string("docs/accord/index.html").unwrap();
    let mark = "<script type=\"application/json\" id=\"measurements\">";
    let (before, tail) = page.split_once(mark).unwrap();
    let (_, after) = tail.split_once("</script>").unwrap();

    let data = [
        table("transit","second_cells arrival1 arrival2 tail_fraction pulse_fraction",84,|r|r[0]=="cross"&&r[3]=="tone"),
        table("trace","contact q1 q2 plus minus",1168,|r|r[0].parse::<usize>().unwrap()<=320),
        table("balance","mode block gap fraction",1600,|r|r[0]=="tone" && r[1]=="2"),
        table("twins","probe contact q_d q_n dx nx sx tx load_d load_n motion_equal",2304,|r|r[0]=="paired"),
        table("asking","drive link connected first_report first_difference first_action_difference unequal actions",336,|r|r[0]=="turn" && r[3]=="0.5"),
        table("reservoir","mode past amplitude intervention first_probe late_light last_probe recovered",756,|r|r[2]=="0.9375" && r[3]=="0.00390625"),
        table("marking","kind contact epoch gap minus passed mark",5040,|_|true),
        table("reversal","kind first return post_tail registered",1440,|r|r[0]=="cross" && r[1]=="2" && r[2]=="0.25" && r[3]=="1" && r[4]=="0"),
        table("orientation","turns dwell first_rest second_rest mark1 mark2 bright1 bright2 probe1 probe2 dq1",110,|r|r[0]=="cross"),
        table("traffic","mode scale period gap block until prompt unsolicited peak_gap",4320,|r|r[0]!="straight"),
        table("processes","stream mode peer contacts actions unsupported after_exit flags_vs_exit",55,|_|true),
        table("repair","mode tap wire unsupported tail",1728,|r|r[3]=="2"&&r[4]=="8"&&r[5]=="1"&&r[6]=="8"&&r[7]=="silent"),
    ]
    .join(",\n");
    let updated = format!("{before}{mark}\n{{{data}}}\n</script>{after}");
    match std::env::args().nth(1).as_deref() {
        Some("--check") => assert!(page == updated, "regenerate the Accord page"),
        None => print!("{updated}"),
        _ => panic!("usage: accord_room [--check]"),
    }
}
