#![forbid(unsafe_code)]
//! Project the selected records verbatim. The browser has no constitutive equations.
use std::fs;

fn table(name: &str, columns: &str, count: usize, keep: impl Fn(&[&str]) -> bool) -> String {
    let text = fs::read_to_string(format!("docs/knock/{name}.csv")).unwrap();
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
                            .all(|c| c.is_ascii_alphanumeric() || b"_+.-!|=~/? ".contains(&c))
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
    let page = fs::read_to_string("docs/knock/index.html").unwrap();
    let mark = "<script type=\"application/json\" id=\"measurements\">";
    let (before, tail) = page.split_once(mark).unwrap();
    let (_, after) = tail.split_once("</script>").unwrap();

    let relay="cut born0 turned0 lost0 direction0 born1 turned1 lost1 direction1 born2 turned2 lost2 direction2 removed0 removed1 dumped";
    let specimen = |r: &[&str]| r[0] == "2.5" && r[1] == "0.125" && r[3] == "1";
    let data=[
        table("surface","t site q p energy out_a out_b deposit",3072,|_|true),
        table("renewal","source other t energy other_energy in_a in_b out_a out_b flying source_cost other_cost",1152,|_|true),
        table("again","source other first_in first_out first_up entry turn end peak slots removed_a removed_b",162,|r|r[0]=="2"&&r[1]=="4"),
        table("silence","change mode gain t sent_a sent_b got_a got_b sa sb ra rb energy turn end",260,|_|true),
        table("twins","world mode slot e offer_a offer_b got_a got_b code_a code_b",288,|r|r[2].parse::<usize>().unwrap()<6),
        table("processes","world mode rule decision verdict judgement start birth turn death added both neither",40,|_|true),
        table("census","gain samples label a b other records mixed pairs ambiguous dark_a dark_b dark_other unseen unclear right wrong",56,|_|true),
        table("letters","case n sign cost last origin paid deposit leak turned lost radiate decision read delivered",192,|_|true),
        table("handoff",relay,990,specimen),
        table("sever",relay,777,specimen),
    ]
    .join(",\n");
    let updated = format!("{before}{mark}\n{{{data}}}\n</script>{after}");
    match std::env::args().skip(1).collect::<Vec<_>>().as_slice() {
        [flag] if flag == "--check" => assert!(page == updated, "regenerate the Knock page"),
        [] => print!("{updated}"),
        _ => panic!("usage: knock_room [--check]"),
    }
}
