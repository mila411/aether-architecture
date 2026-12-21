#![forbid(unsafe_code)]
//! Only project measured rows. The browser has no constitutive equations.
use std::fs;

fn table(name: &str, columns: &str, count: usize, keep: impl Fn(&[&str]) -> bool) -> String {
    let text = fs::read_to_string(format!("docs/vigil/{name}.csv")).unwrap();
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
    let page = fs::read_to_string("docs/vigil/index.html").unwrap();
    let mark = "<script type=\"application/json\" id=\"measurements\">";
    let (before, tail) = page.split_once(mark).unwrap();
    let (_, after) = tail.split_once("</script>").unwrap();

    let data = [
        table(
            "aperture",
            "case gap t b alive self_return foreign mouth reference load act spare prompt",
            3456,
            |r| {
                matches!(
                    r[0],
                    "absent"
                        | "dead"
                        | "replacement"
                        | "eclipse"
                        | "resume"
                        | "held"
                        | "relic"
                        | "overlap"
                )
            },
        ),
        table(
            "processes",
            "case gap bytes optical_equal same_as_absent relic_prefix actions exits",
            64,
            |r| r[0] == "even",
        ),
        table(
            "orders",
            "law gap case verdict first last positive negative episodes plus minus",
            3395,
            |r| matches!(r[2], "hv" | "vh"),
        ),
        table("edges", "case t axis pressure margin arm", 1600, |r| {
            r[1].parse::<usize>().unwrap() <= 320
        }),
        table(
            "orbit",
            "pace case source local u v area plus minus load",
            3584,
            |r| r[3].parse::<usize>().unwrap() <= 112,
        ),
        table(
            "dialogue",
            "score variant side n arrived arm routed",
            10220,
            |r| r[3].parse::<usize>().unwrap() <= 112,
        ),
    ]
    .join(",\n");
    let updated = format!("{before}{mark}\n{{{data}}}\n</script>{after}");
    match std::env::args().nth(1).as_deref() {
        Some("--check") => assert!(page == updated, "regenerate the Vigil page"),
        None => print!("{updated}"),
        _ => panic!("usage: vigil_room [--check]"),
    }
}
