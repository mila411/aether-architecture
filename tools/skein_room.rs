#![forbid(unsafe_code)]
//! Rebuild only the numeric part of the offline observatory.
use std::{env, fs};
const PAGE: &str = "docs/skein/index.html";
const BEGIN: &str = "<script id=\"archive\" type=\"text/plain\">\n";
#[rustfmt::skip]
const DATA:&[(&str,usize,usize,&str)]=&[
    ("carpet",21024,21024,"id n road group heat strain energy"),
    ("answer",16384,2048,"id n force limit slip"),
    ("press",848,4,"id c reader peak slip dry"),
    ("again",168,98,"id q a c reader scene pre_path pre_local peak slip dry"),
    ("reach",1272,100,"id mesh c keep speed heat near peak_offset first_offset"),
    ("profiles",8448,768,"id section heat"),
    ("fall",1135,5,"id law alone hand_first offset_first hand_last_exit offset_last_exit blank_bound"),
    ("fall_trace",6156,2565,"id n pa b pb pc charge path_heat mech"),
    ("sight",108,2,"id q prefix extra start dy dv de drive_gap travel_effect clean_gap first_split"),
    ("hands",1152,1152,"id n y0 y1 v0 v1 e0 e1 drive0 drive1 clean fixed"),
    ("hold",57,22,"id arms soft denom time grant broken hand_exit offset_exit bound centre ends y32"),
    ("shape",63,10,"id q law roughness peak_hand stretch"),
    ("ripple",14848,14848,"id n ab"),
    ("margin",288,144,"id q c reader permille probe pre_peak threshold"),
];

fn keep<'a>(stem: &str, get: impl Fn(&str) -> &'a str) -> bool {
    let number = |k: &str| get(k).parse::<usize>().unwrap();
    match stem {
        "fall" | "fall_trace" => matches!(number("id"), 558 | 585 | 612 | 639 | 666),
        "profiles" => matches!(number("id"), 606 | 612) && number("road") == 0,
        "press" => matches!(number("id"), 257 | 266 | 293 | 302),
        "answer" => number("n") <= 512,
        "again" => (get("a") == "-1" && get("c") != "0") || (get("a") == "0" && get("c") == "0"),
        "sight" => matches!(number("id"), 20 | 47),
        "reach" => {
            get("law") == "warm"
                && get("prior_time") == "64"
                && get("a") == "-1"
                && matches!(
                    get("keep"),
                    "Whole" | "PathHeat" | "Level" | "Flat" | "Mixed"
                )
                && matches!(get("speed"), "5.56250" | "5.62500")
        }
        "shape" => matches!(get("law"), "flex" | "lag") && get("c") == "1",
        "hold" => get("q") == "2",
        "margin" => (980..=1020).contains(&number("permille")),
        _ => true,
    }
}

fn main() {
    let mut data = String::new();
    let mut n = 0;
    for &(stem, total, selected, keys) in DATA {
        let raw = fs::read_to_string(format!("docs/skein/{stem}.csv")).unwrap();
        assert!(raw
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_-,+.\n".contains(&b)));
        let mut rows = raw.lines();
        let header = rows.next().unwrap().split(',').collect::<Vec<_>>();
        assert_eq!(rows.clone().count(), total);
        let find = |name: &str| header.iter().position(|&s| s == name).unwrap();
        let indices = keys.split_whitespace().map(find).collect::<Vec<_>>();
        data.push_str(&format!("@{stem}\n{}\n", keys.replace(' ', ",")));
        let before = n;
        for line in rows {
            let fields = line.split(',').collect::<Vec<_>>();
            assert_eq!(fields.len(), header.len());
            if !keep(stem, |k| fields[find(k)]) {
                continue;
            }
            for (i, &j) in indices.iter().enumerate() {
                if i > 0 {
                    data.push(',')
                }
                data.push_str(fields[j]);
            }
            data.push('\n');
            n += 1;
        }
        assert_eq!(n - before, selected, "{stem}");
    }
    let page = fs::read_to_string(PAGE).unwrap();
    assert_eq!(page.matches(BEGIN).count(), 1);
    let (head, tail) = page.split_once(BEGIN).unwrap();
    let (existing, foot) = tail.split_once("</script>").unwrap();
    match env::args().skip(1).collect::<Vec<_>>().as_slice() {
        [] => assert!(
            data == existing,
            "records changed, check the tables before refreshing the archive"
        ),
        [v] if v == "--write" => {
            fs::write(PAGE, format!("{head}{BEGIN}{data}</script>{foot}")).unwrap()
        }
        _ => panic!("skein_room [--write]"),
    }
    println!("Skein room · {} records across {} tables", n, DATA.len());
}
