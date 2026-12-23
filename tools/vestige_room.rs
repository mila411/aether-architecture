#![forbid(unsafe_code)]
//! Project measured columns into a single offline page. No solver or
//! third-party code in the browser. Always run at the repository root.
use std::fs;

fn table(key: &str, cols: &str, expected: usize, accept: impl Fn(&[&str]) -> bool) -> String {
    let csv = fs::read_to_string(format!("docs/vestige/{key}.csv")).unwrap();
    let mut lines = csv.lines();
    let header = lines.next().unwrap().split(',').collect::<Vec<_>>();
    let chosen = cols
        .split_whitespace()
        .map(|name| header.iter().position(|&v| v == name).unwrap())
        .collect::<Vec<_>>();
    let mut data = vec![format!("[\"{}\"]", cols.replace(' ', "\",\""))];
    assert_eq!(lines.clone().count(), expected);
    for line in lines {
        let row = line.split(',').collect::<Vec<_>>();
        assert_eq!(row.len(), header.len());
        if !accept(&row) {
            continue;
        }
        let cells = chosen
            .iter()
            .map(|&i| {
                let x = row[i];
                assert!(
                    !x.is_empty()
                        && x.bytes()
                            .all(|c| c.is_ascii_alphanumeric() || b"@|._+-".contains(&c))
                );
                if let Ok(v) = x.parse::<f64>() {
                    assert!(v.is_finite());
                    return x.to_owned();
                }
                format!("\"{x}\"")
            })
            .collect::<Vec<_>>();
        data.push(format!("[{}]", cells.join(",")));
    }
    format!("\"{key}\":[{}]", data.join(",\n"))
}
fn main() {
    let html = fs::read_to_string("docs/vestige/index.html").unwrap();
    let tag = "<script type=\"application/json\" id=\"records\">";
    let (a, body) = html.split_once(tag).unwrap();
    let (_, b) = body.split_once("</script>").unwrap();
    let data=[
        table("intervene","route cut t a b energy work code",896,|_|true),
        table("rebuild","t left_in right_in left_q right_q left_rate right_rate left_e right_e left_paid right_paid left_act right_act",160,|_|true),
        table("frontier","scale draw possible both by fixed_both left_at right_at left_turn right_turn low high",2112,|_|true),
        table("splice","donor target hops across renewal code44 first_in turn at44 accepted far_in far_turn far44 far_accepted all_in all_turn all44 all_accepted",2401,|_|true),
        table("location","after control q p flying left right",180,|_|true),
        table("hold","sub source rate slots unequal left right fixed_both",121,|x|x[3]=="112"||x[3]=="128"),
        table("processes","route donor local t code reading",24,|x|x[1]=="1"),
    ].join(",\n");
    let new = format!("{a}{tag}{{{data}}}</script>{b}");
    match std::env::args().nth(1).as_deref() {
        Some("--check") => {
            assert!(html == new, "rebuild the room");
            println!("Seven table projections match the room.");
        }
        None => print!("{new}"),
        _ => panic!("usage: vestige_room [--check]"),
    }
}
