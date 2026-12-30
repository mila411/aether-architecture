#![forbid(unsafe_code)]
//! Rebuild only the numeric part of the offline observatory.
use std::{env, fs};
const PAGE: &str = "docs/temper/index.html";
const BEGIN: &str = "<script id=\"archive\" type=\"text/plain\">\n";
#[rustfmt::skip]
const DATA:&[(&str,usize,usize,&str)]=&[
    ("release",6317,1197,"q held step ap by bp ae ab cb emitted emitted_p emitted_flow work flow_a ta tb"),
    ("frames",15439,2658,"name held step ap by bp"),
    ("focus",196,98,"name q held b_first b_loss b_back b_opposite b_p_back b_peak b_work verdict a_slide"),
    ("warmth",420,420,"q load flight prior mode first sign first_p max abs_p work export_m export_h"),
    ("reserve",2172,98,"q la lc held time head entries y p y_centre p_centre p_radius limit_y proof"),
    ("balance",2916,2916,"design q a c prior time head first entries p_entries peak peak_p y p heat work limit p_radius"),
    ("paths",770,770,"feedback tick y_local y_remote v_local v_remote e_local e_remote skin_local skin_remote drive_local drive_remote"),
    ("mirror",98,98,"name q until unequal_strands unequal_receiver unequal_heat unequal_work"),
    ("scale",567,567,"q level match_case cut a_loss b_first b_loss b_back p_first p_loss p_back"),
    ("horizon",21,21,"q prior shared unequal_b back p_back short_limit long_limit"),
    ("beyond",24,24,"a c prior time p entries p_entries p_radius"),
    ("cuts",1161,150,"name q cut first_change b_back h_back b_p_back h_p_back b_peak h_peak verdict"),
];

fn keep<'a>(stem: &str, get: impl Fn(&str) -> &'a str) -> bool {
    let number = |k: &str| get(k).parse::<usize>().unwrap();
    let case = || {
        matches!(
            get("name"),
            "quiet" | "stop" | "veto" | "narrow" | "yield" | "hard" | "cross"
        )
    };
    match stem {
        "release" => {
            let t = number("step");
            t <= 36864
                && (t.is_multiple_of(64)
                    || !t.is_multiple_of(16)
                    || matches!(t, 21402 | 21611 | 22566 | 25498 | 25707))
        }
        "frames" => {
            let t = number("step");
            case() && (t.is_multiple_of(128) || !t.is_multiple_of(32))
        }
        "focus" => case(),
        "cuts" => {
            get("name") != "veto"
                && (256 * number("q")..=352 * number("q")).contains(&number("cut"))
        }
        "reserve" => {
            number("head") == 1
                && number("la") == number("lc")
                && matches!(number("la"), 192 | 256 | 320 | 384)
                && (number("q") == 16 || number("time") == 2048)
        }
        _ => true,
    }
}
fn main() {
    let mut data = String::new();
    let mut n = 0;
    for &(stem, total, selected, keys) in DATA {
        let raw = fs::read_to_string(format!("docs/temper/{stem}.csv")).unwrap();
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
        _ => panic!("temper_room [--write]"),
    }
    println!("Temper room · {} records across {} tables", n, DATA.len());
}
