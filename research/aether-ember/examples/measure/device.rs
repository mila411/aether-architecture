use aether_ember::{
    bench::{Trial, SCENES},
    transport::UNIT,
};

fn header() {
    println!("case,start,duration,end,spent_a,spent_b,woke,last,lit_count,spells,peak,spent_witness,used,bright,dark,glow,final_glow,after_input,after_glow,after_work,changes,initial,exports,stored,error");
}
fn score(label: &str, s: Trial, end: u64) {
    let o = s.run(end * UNIT, |_| {}).unwrap();
    assert!(o.error < 1e-7);
    let [a, b] = o.spent;
    println!("{label},{},{},{end},{a},{b},{},{},{},{},{:.12e},{},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{},{:.12e},{:.12e},{:.12e},{:.5e}",
        s.start,s.duration,o.first,o.last,o.lit,o.spells,o.peak,o.depleted,o.used,o.bright,o.dark,o.glow,o.late_glow,o.after_input,o.after_glow,o.after_work,o.turns,o.initial,o.escaped,o.stored,o.error);
}
pub fn cases() {
    header();
    for name in SCENES {
        score(name, Trial::scene(name).unwrap(), 16384);
    }
    for name in [
        "natural",
        "cold",
        "shutter",
        "early",
        "passive",
        "reverse",
        "local",
        "no_barrier",
        "permanent",
    ] {
        score(name, Trial::scene(name).unwrap(), 180224);
    }
}
pub fn widths() {
    header();
    for name in ["shutter", "forward", "tap", "both_taps", "outgoing", "all"] {
        for start in [256, 4096, 8192] {
            for duration in [1, 2, 4, 8, 16, 32, 64, 128, 256, 512, 1024, 2048] {
                let t = Trial {
                    start,
                    duration,
                    ..Trial::scene(name).unwrap()
                };
                score(name, t, 16384);
            }
        }
    }
}

pub fn light() {
    println!("case,end,bright,dark,glow,work,load,pair_fuel,witness_fuel,p0,p1,p2");
    for name in ["natural", "shutter", "outgoing", "both_taps", "passive"] {
        let t = Trial::scene(name).unwrap();
        let mut w = [0.; 7];
        let limit = if matches!(name, "natural" | "shutter") {
            180224
        } else {
            16384
        };
        t.run(limit*UNIT, |s|{
            let p=s.reading.ports;
            let g=s.reading.glow;
            for (e,x) in w.iter_mut().zip([s.beams.bright,s.beams.dark,g.field,p[0],p[1],p[2]]){
                *e+=x*x;
            }
            w[6]+=g.work;
            let k=s.at/UNIT;
            if k%128==0{
                let [a,b,c,d,e,f,h]=w;
                println!("{name},{k},{a:.10e},{b:.10e},{c:.10e},{h:.10e},{:.10e},{:.10e},{:.10e},{d:.10e},{e:.10e},{f:.10e}",g.load,s.active,s.reserve);
                w=[0.;7];
            }
        }).unwrap();
    }
}

pub fn charges() {
    let [a, b] = super::dial::rates();
    println!("reference,offset,charge_a,charge_b,spent_a,spent_b,gap,woke,last,peak,after_input,after_glow,after_work,turns,frequency,error");
    for base in [24, 64, 128] {
        for code in -16..=16 {
            let shift = f64::from(code) / 32.;
            let mut t = Trial::default();
            let work = base as f64;
            let input = [work * a / b + shift, work];
            for (s, f) in t.pair.sources.iter_mut().zip(input) {
                s.fuel = f;
            }
            let mut old = 0.;
            let mut times = vec![];
            let limit = (base * 1375 + 61000) * UNIT;
            let result = t
                .run(limit, |s| {
                    let x = s.reading.glow.field;
                    if old <= 0.
                        && x > 0.
                        && s.active == 0.
                        && s.reserve > 0.
                        && s.reading.glow.load >= 0.01
                    {
                        times.push((s.at / UNIT) as f64 - 1. - old / (x - old));
                    }
                    old = x;
                })
                .unwrap();
            let [l, r] = result.spent;
            assert!(result.error < 1e-7 && l > 0 && r > 0);
            let gap = l.abs_diff(r);
            let freq = if times.len() >= 100 {
                (times.len() - 1) as f64 / (times.last().unwrap() - times[0])
            } else {
                0.
            };
            println!("{base},{shift},{:.12e},{work},{l},{r},{gap},{},{},{:.12e},{:.12e},{:.12e},{:.12e},{},{freq:.12e},{:.5e}",input[0],result.first,result.last,result.peak,result.after_input,result.after_glow,result.after_work,times.len(),result.error);
        }
    }
}
