#![forbid(unsafe_code)]
//! Refresh the small read-only views used by the standalone observatory.
use std::{env, fs};

fn table(
    file: &str,
    count: usize,
    columns: &str,
    size: usize,
    keep: impl Fn(&[&str]) -> bool,
) -> String {
    let csv = fs::read_to_string(format!("docs/landfall/{file}.csv")).unwrap();
    let mut lines = csv.lines();
    let names = lines.next().unwrap().split(',').collect::<Vec<_>>();
    let ids = columns
        .split_whitespace()
        .map(|v| names.iter().position(|&x| x == v).unwrap())
        .collect::<Vec<_>>();
    let mut output = vec![format!("[\"{}\"]", columns.replace(' ', "\",\""))];
    assert_eq!(lines.clone().count(), count, "{file}");
    for line in lines {
        let row = line.split(',').collect::<Vec<_>>();
        assert_eq!(row.len(), names.len());
        if !keep(&row) {
            continue;
        }
        let cells = ids
            .iter()
            .map(|&i| {
                let value = row[i];
                assert!(
                    !value.is_empty()
                        && value
                            .bytes()
                            .all(|c| c.is_ascii_alphanumeric() || b".+-_".contains(&c))
                );
                if let Ok(v) = value.parse::<f64>() {
                    assert!(v.is_finite());
                    v.to_string()
                } else {
                    format!("\"{value}\"")
                }
            })
            .collect::<Vec<_>>();
        output.push(format!("[{}]", cells.join(",")));
    }
    assert_eq!(output.len(), size + 1, "{file}");
    format!("\"{file}\":[{}]", output.join(","))
}

fn main() {
    let views=[
        table("tide",148,"case route step a b c d out_a out_b out_c out_d positive negative turns source work remaining moving cumulative home",28,|r|r[1]=="0"||r[2]=="9"),
        table("renewals",8,"case test seeds turns signs home",8,|_|true),
        table("vanishing",54,"exponent fee turns moving first second third fourth fifth ideal_faint weight two_acts next_acts after_acts home",54,|_|true),
        table("dark",220,"test seed step contact moving positive negative turns reported paid remaining home",40,|r|r[1]=="2130"),
        table("trace",768,"seed units step a b c d exact positive negative turns reported paid energy moving alias_equal",144,
            |r|r[2].parse::<u8>().unwrap()<=6),
        table("processes",30,"past units step a b c d out_a out_b out_c out_d settle decline work",24,
            |r|matches!(r[0],"born"|"apart")),
        table("crossings",672,"route question pair cut a_from b_from c_from probe a b c environment exact stroke body rotation acts bodies",336,
            |r|matches!(r[3],"none"|"turning"|"one_side"|"all"|"remote"|"question"|"near_three"|"far")),
        table("prices",65,"units folded_turn first_change gas_turn gas_report gas_exact collector_acts closed_certificate",65,|_|true),
        table("report",2145,"units probe a exact act body read rotation",65,|r|r[2]=="1"),
        table("company",20,"seed step case a b c d held acts turns remaining",20,|_|true),
        table("breaks",88,"case step port input speed light stroke cumulative",36,|r|matches!(r[0],"absent"|"void"|"prepared")),
        table("chances",8,"initial cumulative active_uniform fixed_uniform",2,|r|r[1]=="4"),
        table("loads",72,"case probe seeds silent repeat_runs positive",4,|r|r[2]=="0" && matches!((r[0],r[3]),("four","1")|("one_zero","1")|("seven","-1")|("eight","-1"))),
        table("five",1875,"case probability changes route",4,|r|r[11]=="1"&&r[3]=="1"),
    ];
    let page = "docs/landfall/index.html";
    let html = fs::read_to_string(page).unwrap();
    let open = "<script id=\"evidence\" type=\"application/json\">";
    let (before, tail) = html.split_once(open).unwrap();
    let (_, after) = tail.split_once("</script>").unwrap();
    assert!(!after.contains(open));
    let target = format!(
        "{before}{open}\n{{{}}}\n</script>{after}",
        views.join(",\n")
    );
    match env::args().nth(1).as_deref() {
        Some("--check") => assert!(target == html, "landfall room is stale"),
        Some("--write") => fs::write(page, target).unwrap(),
        _ => panic!("provide --check or --write"),
    }
    println!("Landfall room matches {} projections.", views.len());
}
