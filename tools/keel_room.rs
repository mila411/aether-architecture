#![forbid(unsafe_code)]
//! Project the verified measurements into the offline reader. Do not
//! approximate events in a browser or fetch data on a file:// URL.
use std::{env, fs};
const ROOM: &str = "docs/keel/index.html";
const START: &str = "<script id=\"archive\" type=\"text/plain\">\n";
const END: &str = "</script>";
fn main() {
    let mut blocks = vec![];
    for (name,rows,columns) in [
        ("path",1047,"l time kind seat_x hammer_x die_x end_x light_x gap work"),
        ("length",1152,"route l arrival gap first first_seat second second_work reach margin critical return_energy"),
        ("power",1152,"route l arrival gap first first_seat second second_work reach margin critical return_energy"),
        ("mirrors",132,"l mass velocity arrival reflected blows mirror_v probe_back flight"),
        ("dark",28,"case n unequal blows impulse work energy drift die_v initial_v spread"),
        ("strips",508,"case n slot out_front out_side"),
        ("probe",336,"case wait sent status flight returned gain price drift after_v work"),
        ("precision",84,"case bits sent_bin received_bin tag"),
        ("release",96,"case n length_setting time seat nonzero light spread"),
        ("wave",4064,"case n length_setting slot front"),
        ("scale",176,"left right offset left_time right_time x v kinetic probe_back"),
        ("bias",144,"left right skew left_time right_time x v kinetic probe_back"),
        ("standby",5,"case sent returned tag decision prior probe copy total extra_cost"),
        ("price",56,"case sent status tag probe_work total"),
        ("pilots",144,"left right divisor sent initial_v first_back first_v second_back second_v"),
        ("crossed",6,"mode source die span gap period blows work incoming_v next"),
        ("relay",210,"series case offset shift span mass sent k status base_left base_right base_x price write_left write_right x v read_left read_right final_v left right"),
        ("orbit",77,"kind lap status time period incident next span landed blows work mechanical"),
    ]{
        let table=fs::read_to_string(format!("docs/keel/{name}.csv")).unwrap();
        assert!(table.bytes().all(|x|x.is_ascii_alphanumeric() || b" ,+-_.\n".contains(&x)));
        let mut lines=table.lines();
        let header:Vec<_>=lines.next().unwrap().split(',').collect();
        let fields:Vec<_>=columns.split_whitespace().map(|k|header.iter().position(|&v|v==k).unwrap()).collect();
        assert_eq!(lines.clone().count(),rows);
        let mut take=vec![columns.replace(' ',",")];
        for line in lines{
            let data:Vec<_>=line.split(',').collect();
            assert!(data.len()==header.len() && data.iter().all(|v|!v.is_empty()));
            let retain=match name{
                "wave"=>matches!(data[0],"toward"|"away"),
                "strips"=>matches!(data[0],"toward"|"away"|"aligned"),
                "length"|"power" =>data[1].parse::<usize>().unwrap()<=144,
                _=>true,
            };
            if retain{take.push(fields.iter().map(|&i|data[i]).collect::<Vec<_>>().join(","));}
        }
        assert!(take.len()>1);
        blocks.push(format!("@{name}\n{}",take.join("\n")));
    }
    let source = fs::read_to_string(ROOM).unwrap();
    assert!(
        source.contains(&format!("· {} extracts · Offline replay", blocks.len())),
        "stale footer"
    );
    let (head, body) = source.split_once(START).unwrap();
    let (_, tail) = body.split_once(END).unwrap();
    assert!(!tail.contains(START) && tail.trim_start().starts_with("<script>"));
    let built = format!("{head}{START}{}\n{END}{tail}", blocks.join("\n"));
    let args: Vec<_> = env::args().skip(1).collect();
    if args == ["--write"] {
        fs::write(ROOM, &built).unwrap();
    } else {
        assert!(args.is_empty(), "keel_room [--write]");
        assert!(built == source, "stale Keel replay");
    }
    println!(
        "Keel · {} embedded extracts match the checked tables",
        blocks.len()
    );
}
