#![forbid(unsafe_code)]
//! Recreate the non-executable data island from the published tables.
//! Preserve scientific notation. Shorten ordinary display values to
//! twelve decimal places. No threshold is decided using a chart pixel.
use std::{collections::BTreeMap, fmt::Write, fs};
const PAGE: &str = "docs/cradle/index.html";
const START: &str = "<script type=\"text/plain\" id=\"measurements\">\n";
const END: &str = "</script>";
fn embed() -> String {
    let mut data = String::new();
    let mut total = 0;
    for (name,keys) in [
        ("edge","case tick f f_v net"),
        ("refinement","case rate swap peak first at_peak"),
        ("path","case tick hand hand_v probe probe_v out back net u_work v_work u_kin v_kin"),
        ("accounts","material case tick net u_work v_work"),
        ("blind","tick seen b1 bv1 x1 xv1 b2 bv2 x2 xv2 w1 w2 gap"),
        ("cadence","design rate swap stride count w1 w2 observed between round_gaps"),
        ("partners","stride dose n flip clear effect_clear"),
        ("intervals","case rate order quantum ticks active truth raw stable raw_flips stable_flips silent forced unknown identified lower upper either_low either_high"),
        ("population","case start end n mean prediction se effect se_effect kinetic positive negative raised lowered helps_but_pays hinders_but_gains"),
        ("distribution","case start end bin count"),
        ("selectivity","rig case n net kinetic positive spring half extra lost"),
        ("returns","rig case f_gap hand_gap"),
        ("follower","case tick f f_v u v energy net forward reverse port control relative"),
        ("excursions","case n initial hit repeated last gone extra missing paid returned stopped close"),
        ("waiting","case tick cumulative"),
        ("mixtures","law case n net effect seen noticed mark hit extra lost"),
        ("mixing","law cold case tick hand probe f f_v port net"),
        ("joints","rig law cold case peak hand f_gap net"),
    ]{
        let csv=fs::read_to_string(format!("docs/cradle/{name}.csv")).unwrap();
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
                "edge"=>s("seed")=="159" && (tick()%8==0||(696..=760).contains(&tick())),
                "refinement"=>s("seed")=="159",
                "path"=>matches!(s("case"),"blank"|"like"|"exchange"|"opposite"|"cold"|"left"|"buried"|"late"|"rest"),
                "accounts"=>s("rate")=="32" && s("swap")=="false" && matches!(s("material"),"standard"|"mismatch")
                        && matches!(s("case"),"blank"|"exchange"),
                "cadence"=>s("design")=="sample" && num("stride")>=32.,
                "population"|"distribution"=>s("material")=="standard",
                "selectivity"=>s("chosen")=="true",
                "returns"=>num("tick")==128.*num("rate"),
                "follower"=>matches!(s("case"),"like"|"blank"|"difference"|"both"|"buried"),
                "joints"=>s("rig")=="base" && tick()==4096,
                "mixtures"=>tick()==4096,
                _=>true,
            };
            if !keep {continue;}
            for (j,&k) in pick.iter().enumerate() {
                if j>0 {data.push(',');}
                let x=v[k];
                if x.contains('.') && !x.contains('e') {
                    let short=format!("{:.12}",x.parse::<f64>().unwrap());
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
        "Cradle · {total} displayed records from {} tables",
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
        _ => panic!("cradle_room [--write]"),
    }
}
