#![forbid(unsafe_code)]
//! Recreate the non-executable data island from the published tables.
//! Preserve scientific notation. Shorten ordinary display values to
//! eight decimal places. No threshold is decided using a chart pixel.
use std::{collections::BTreeMap, fmt::Write, fs};
const PAGE: &str = "docs/murmur/index.html";
const START: &str = "<script type=\"text/plain\" id=\"measurements\">\n";
const END: &str = "</script>";
fn embed() -> String {
    let mut data = String::new();
    let mut total = 0;
    for (name,keys) in [
        ("episodes","case seed time hand tip"),
        ("double","tick hand p_b tip p_tip other_hand other_b other_tip other_p k_minus k_plus other_minus other_plus difference work"),
        ("precision","test rate err_18 work_18 fine mid coarse sign minus plus other_minus other_plus"),
        ("sequence","ensemble loaded_prefix hit_minus hit_plus"),
        ("chances","ensemble time h_tail l_tail both"),
        ("matches","ensemble history_end"),
        ("course","case tick hand p_b tip p_tip road a b c sections"),
        ("history","case energy export h_first h_quiet h_return l_first l_quiet l_return h_peak l_peak"),
        ("focus","case tick spring value a b c roads gain cosine left_force right_force"),
        ("sites","case tick site position energy power hand load"),
        ("phases","source mask energy current h_peak l_peak hit_minus hit_plus k_minus k_plus"),
        ("survey","ensemble level sensor n now any again l8 l32 l64 l128"),
        ("bounds","level initial expected press_bound"),
        ("screen","ensemble n moved both conditioned clear"),
        ("copies","case seed time hand tip free q_minus q_plus k_minus k_plus contact remaining internal"),
        ("flight","case tick hand tip q_minus q_plus k_minus k_plus contact internal"),
        ("output","case source units depth_a depth_c hit_minus hit_plus k_minus k_plus peak"),
        ("strokes","case seed hit_minus hit_plus clear_minus clear_plus k_minus k_plus"),
        ("cost","source rate period policy start paid replaced denied idle"),
        ("reset","source rate period age action price escaped k_minus k_plus"),
        ("lift","origin control phase old_hand old_repeat hand tip"),
    ]{
        let csv=fs::read_to_string(format!("docs/murmur/{name}.csv")).unwrap();
        assert!(csv.bytes().all(|b|b.is_ascii_alphanumeric()||b",_+.-\n".contains(&b)));
        let mut lines=csv.lines();
        let fields:BTreeMap<_,_>=lines.next().unwrap().split(',').enumerate().map(|(i,key)|(key,i)).collect();
        let pick:Vec<_>=keys.split(' ').map(|k|fields[k]).collect();
        let mut n=0;
        writeln!(data,"@{name}\n{}",keys.replace(' ',",")).unwrap();
        for line in lines {
            let v:Vec<_>=line.split(',').collect();
            assert_eq!(fields.len(),v.len());
            let s=|k:&str| v[fields[k]];
            let num=|k:&str| s(k).parse::<f64>().unwrap();
            let tick=||s("tick").parse::<usize>().unwrap();
            let keep=match name{
                "double"=>tick()<=1024,
                "episodes"=> (s("case")=="written"||s("case").ends_with("_longest")) && num("time")<=24.,
                "chances"=>num("time")==10.,
                "course"=>tick()<=2048 || tick()%32==0,
                "history"=>s("rate")=="32" && s("swapped")=="false",
                "focus"=>[0,128,256,320,432,528,616,904,1024].contains(&tick()) || (tick()==908 && s("case")=="blank" && s("spring")=="load"),
                "survey"=>num("energy")<20. && s("sensor")=="load",
                "bounds"=>s("rate")=="32" && s("swapped")=="false" && num("energy")<20. && s("sensor")=="load" && num("dt")==0.25,
                "flight"=>s("case").starts_with("intact_"),
                "output"=>matches!(s("case"),"all"|"right"|"bare"|"depth0"|"depth2304") || s("case").starts_with("intact_") || s("case").starts_with("cut_"),
                _=>true,
            };
            if !keep {continue;}
            for (j,&k) in pick.iter().enumerate() {
                if j>0 {data.push(',');}
                let x=v[k];
                if x.contains('.') && !x.contains('e') {
                    let short=format!("{:.8}",x.parse::<f64>().unwrap());
                    let trimmed=short.trim_end_matches('0').trim_end_matches('.');
                    data.push_str(if trimmed=="-0" {"0"} else {trimmed});
                }else{data.push_str(x);}
            }
            data.push('\n');n+=1;
        }
        assert!(n>0,"empty {name}");
        total+=n;
    }
    println!(
        "Murmur · {total} displayed records from {} tables",
        data.matches('@').count()
    );
    data
}
fn main() {
    let page = fs::read_to_string(PAGE).unwrap();
    let (head, tail) = page.split_once(START).expect("data opening");
    let (old, foot) = tail.split_once(END).expect("data closing");
    let data = embed();
    match std::env::args().skip(1).collect::<Vec<_>>().as_slice() {
        [] => assert!(old == data, "outdated embedded data"),
        [f] if f == "--write" => {
            fs::write(PAGE, format!("{head}{START}{data}{END}{foot}")).unwrap()
        }
        _ => panic!("murmur_room [--write]"),
    }
}
