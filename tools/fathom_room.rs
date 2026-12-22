#![forbid(unsafe_code)]
//! Only project measured rows. The browser has no constitutive equations.
use std::fs;

fn table(name: &str, columns: &str, count: usize, keep: impl Fn(&[&str]) -> bool) -> String {
    let text = fs::read_to_string(format!("docs/fathom/{name}.csv")).unwrap();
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
                            .all(|c| c.is_ascii_alphanumeric() || b"_+.-!|".contains(&c))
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
    let page = fs::read_to_string("docs/fathom/index.html").unwrap();
    let mark = "<script type=\"application/json\" id=\"measurements\">";
    let (before, tail) = page.split_once(mark).unwrap();
    let (_, after) = tail.split_once("</script>").unwrap();

    let data = [
        table("profiles", "step site q energy", 51681, |r| {
            r[1].parse::<i32>().unwrap() % 4 == 0
        }),
        table("episodes", "case begin end crown x q width", 101, |r| {
            r[0] == "deep"
        }),
        table(
            "turns",
            "mode sub removed peak episodes first_x first_q",
            13,
            |r| r[1] == "1" || r[1] == "32",
        ),
        table("fit", "lane pitch u v", 18, |_| true),
        table("crossings", "lane site sign bin certified", 805, |_| true),
        table("blind", "site_a tenths lower upper", 1080, |_| true),
        table(
            "energy",
            "lane site_a tenths min_wide min_empty min_narrow fixed_bound",
            5400,
            |_| true,
        ),
        table(
            "price",
            "fraction work tenths components contains lower upper",
            480,
            |_| true,
        ),
        table("choices", "case hit pending empty wrong many", 12, |_| true),
        table("rivals", "case hit pending empty wrong many", 15, |_| true),
        table(
            "scale",
            "lane step native_energy scaled_energy worst_q worst_p unequal",
            115,
            |r| r[1] == "5280",
        ),
        table(
            "processes",
            "lane case first blank second requests replies drive paid loads",
            18,
            |_| true,
        ),
    ]
    .join(",\n");
    let updated = format!("{before}{mark}\n{{{data}}}\n</script>{after}");
    match std::env::args().nth(1).as_deref() {
        Some("--check") => assert!(page == updated, "regenerate the Fathom page"),
        None => print!("{updated}"),
        _ => panic!("usage: fathom_room [--check]"),
    }
}
