#![forbid(unsafe_code)]
//! Embed measured rows in the offline observatory without any JavaScript solver.
use std::{env, fs};
const FILE: &str = "docs/bellows/index.html";
const START: &str = "<script id=\"archive\" type=\"text/plain\">\n";
const END: &str = "</script>";
fn main() {
    let mut blocks = Vec::new();
    let mut total = 0;
    for (name,size,keys) in [
        ("after",8,"depth n release tap_l tap_r amplitude first_work work_at_cut left right"),
        ("breath",3078,"gap depth t q power work"),
        ("order",582,"kind gap interval first_rate overlap delta left right bin24"),
        ("bias",56,"gap half_speed drift skew left right bin36"),
        ("press",390,"gap zeta depth work release_work peak"),
        ("trio",108,"rear lead n peak joint_time work s h d"),
        ("serial",4,"loaded path s h d work"),
        ("engage",24,"depth_units n touch release on_1 off_1 on_2 off_2 engagements deliveries begin_1 end_1 begin_2 end_2 work_1 work_2 total"),
        ("circuit",80,"span force cut contacts deliveries"),
        ("intervals",84,"span force begin"),
        ("horizon",40,"span force cut contacts deliveries second_start excluded"),
        ("path",288,"zeta depth path n quiet extra quiet_bound extra_bound"),
        ("standby",10,"gap zeta depth path tag decision first extra"),
    ] {
        let source=fs::read_to_string(format!("docs/bellows/{name}.csv")).unwrap();
        let mut lines=source.lines();
        let head:Vec<_>=lines.next().unwrap().split(',').collect();
        let key=|s:&str|head.iter().position(|&k|k==s).unwrap();
        let chosen:Vec<_>=keys.split_whitespace().map(key).collect();
        let mut out=vec![keys.replace(' ',",")];
        assert_eq!(lines.clone().count(),size);
        for line in lines {
            let cells:Vec<_>=line.split(',').collect();
            assert_eq!(cells.len(),head.len());
            let n=|s:&str|cells[key(s)].parse::<f64>().unwrap();
            let keep=match name {
                "after"=>n("n")==1024.,
                "breath"=>n("gap")==1.5 && n("t")<=0.00078,
                "bias"=>n("gap").abs()==0.5 && n("skew")==0. && n("drift")==0.,
                "press"=>n("depth")==0.95e-6,
                "trio"=>n("n")==8192. && n("lead")==0.,
                "serial"=>cells[key("loaded")]=="true",
                "engage"=>n("n")==16384.,
                "circuit"|"intervals"=>cells[key("start")]=="launch" && cells[key("port")]=="closed"
                    && n("n")==16384. && (name=="circuit" || n("part")==2.),
                "horizon"=>cells[key("start")]=="launch",
                "path"=>n("zeta")==0. && n("n")==512.,
                _=>true,
            };
            if keep {
                assert!(!line.contains(['<','>','&']));
                out.push(chosen.iter().map(|&i|cells[i]).collect::<Vec<_>>().join(","));
                total+=1;
            }
        }
        assert!(out.len()>1);
        blocks.push(format!("@{name}\n{}",out.join("\n")));
    }
    let source = fs::read_to_string(FILE).unwrap();
    let (head, tail) = source.split_once(START).unwrap();
    let (_, tail) = tail.split_once(END).unwrap();
    assert!(!tail.contains(START) && tail.trim_start().starts_with("<script>"));
    let data = blocks.join("\n");
    let built = format!("{head}{START}{data}\n{END}{tail}");
    match env::args().skip(1).collect::<Vec<_>>().as_slice() {
        [flag] if flag == "--write" => fs::write(FILE, built).unwrap(),
        [] => assert!(source == built, "stale Bellows replay"),
        _ => panic!("bellows_room [--write]"),
    }
    println!(
        "Bellows · {total} rows from {} checked tables",
        blocks.len()
    );
}
