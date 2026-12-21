#![forbid(unsafe_code)]
//! Only project measured rows. The browser has no constitutive equations.
use std::fs;

fn table(name: &str, columns: &str, count: usize, keep: impl Fn(&[&str]) -> bool) -> String {
    let text = fs::read_to_string(format!("docs/spindrift/{name}.csv")).unwrap();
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
    let page = fs::read_to_string("docs/spindrift/index.html").unwrap();
    let mark = "<script type=\"application/json\" id=\"measurements\">";
    let (before, tail) = page.split_once(mark).unwrap();
    let (_, after) = tail.split_once("</script>").unwrap();

    let data = [
        table("tracks", "case n t i loose right left motion heat offer paid deposit jobs",17184,
         |r|!matches!(r[0],"pair"|"substitute"|"late")),
        table("witness","case t jobs control_jobs heat_diff light_diff motion_diff state_equal active_equal loose_diff flight_diff",810,|_|true),
        table("meetings","case t offer here_hit here_gain",1782,|r|r[1].parse::<usize>().unwrap()<=24),
        table("processes","case split t n left right spawn joined inward spill paid jobs here offer hit received middle_same loose flying",1075,
          |r| !matches!(r[0],"seam"|"skew"|"loop"|"lag")),
        table("focus","case m sine paid early landed prior gain removed formula offer paid_here incremental_paid",840,|_|true),
        table("separation","case mask lag want hit paid jobs contacts pairs",22528,
          |r|matches!(r[0],"clear"|"lean"|"full"|"mist")),
        table("reread","case wait amp offset old_a old_b heat_gap wave_gap light_gap paid_gap a b first_site offer_a offer_b prior_a prior_b",825,|r|r[3]=="0"),
        table("horizon","n shapes views first second simulated",16,|_|true),
        table("remains","n pattern total last last_hit readouts doses peak_pile",5090,|r|r[0]=="14"&&matches!(r[1],"843"|"231"))
    ]
    .join(",\n");
    let updated = format!("{before}{mark}\n{{{data}}}\n</script>{after}");
    match std::env::args().nth(1).as_deref() {
        Some("--check") => assert!(page == updated, "regenerate the Spindrift page"),
        None => print!("{updated}"),
        _ => panic!("usage: spindrift_room [--check]"),
    }
}
