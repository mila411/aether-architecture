use super::mark;
use aether_crease::{
    drive::{prepared, Route, Setup},
    instruments::audited,
    proof::{prove, stationary, Region, SCALE},
};
use Route::*;
const NAMES: [&str; 15] = [
    "shared", "pinned", "matched", "twins", "diverted", "locked", "elastic", "massive", "meter",
    "swap", "direct", "soft", "stiff", "positive", "negative",
];
pub fn turns() {
    println!("case,age,a,b,c,path_b,path_c,launch_b,launch_c,drag_work,spring,kinetic,outbound,inbound,stores,source,escaped");
    for name in NAMES {
        let r = Setup::named(name).unwrap().run(256).unwrap();
        for j in 0..=192 {
            let t = j as f64 / 8.;
            let y = r.at(t).unwrap();
            let [a, b, c] = y.turns;
            let [d, e] = y.delay;
            println!("{name},{t:.3},{a:.9},{b:.9},{c:.9},{d:.9},{e:.9},{},{},{:.9},{:.9},{:.9},{:.9},{:.9},{:.9},{:.9},{:.9}",
                mark(y.launch[0]),mark(y.launch[1]),y.heat,y.spring,y.kinetic,y.outbound,y.inbound,y.stores,y.prepared_left,y.escaped)
        }
    }
}
pub fn ends() {
    println!("case,steps,a,b,c,pass_a,pass_b,pass_c,path_b,path_c,drag_work,spring,kinetic,remainder,error");
    for name in NAMES {
        let s = Setup::named(name).unwrap();
        for n in [32, 64, 128, 256, 512] {
            let r = s.run(n).unwrap();
            let y = r.end();
            let [a, b, c] = y.turns;
            let [d, e] = y.delay;
            let [x, z, w] = [0, 1, 2].map(|j| mark(r.crossing(j).unwrap()));
            let err = (0..=512)
                .map(|i| (r.at(i as f64 / 8.).unwrap().total() - prepared()).abs())
                .fold(0., f64::max);
            println!("{name},{n},{a:.12},{b:.12},{c:.12},{x},{z},{w},{d:.9},{e:.9},{:.9},{:.3e},{:.3e},{:.3e},{err:.3e}",
                y.heat,y.spring,y.kinetic,y.remaining())
        }
    }
}
pub fn wall() {
    println!("case,launch,wall,arrival,speed,incident,primary,signal,taken");
    for name in ["shared", "elastic", "massive", "meter"] {
        let r = Setup::named(name).unwrap().run(256).unwrap();
        for j in 0..=320 {
            let u = j as f64 / 16.;
            let b = r.wall_record(u, 0.5).unwrap();
            println!(
                "{name},{u:.4},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10}",
                b.contact, b.arrival, b.speed, b.input, b.power, b.witness, b.recovered
            )
        }
    }
}
pub fn corners() {
    println!("route,delay,drag,storage,share,overlap,a,b,c");
    for r in [Shared, Twins, Pinned, Matched] {
        for i in 0..32 {
            let bit = |j: u32| ((i >> j) & 1) as f64;
            let s = Setup {
                route: r,
                delay: 4. + 0.005 * bit(0),
                drag: 0.1495 + 0.001 * bit(1),
                storage: [0., 0.749 + 0.002 * bit(2)],
                share: 0.409 + 0.002 * bit(3),
                overlap: 0.899 + 0.002 * bit(4),
                ..Setup::default()
            };
            let [a, b, c] = s.run(64).unwrap().end().turns;
            println!(
                "{},{:.3},{:.4},{:.3},{:.3},{:.3},{a:.10},{b:.10},{c:.10}",
                r.label(),
                s.delay,
                s.drag,
                s.storage[1],
                s.share,
                s.overlap
            )
        }
    }
}
pub fn bounds() {
    println!(
        "region,case,steps,scale,early_lo,early_hi,a_lo,a_hi,b_lo,b_hi,c_lo,c_hi,bare_lo,bare_hi"
    );
    for area in [
        Region::Nominal,
        Region::Box,
        Region::Meter,
        Region::Positive,
        Region::Negative,
        Region::Neutral,
    ] {
        for r in [Shared, Twins, Pinned, Matched] {
            for n in [64, 128, 256, 512] {
                let c = prove(area, r, n).unwrap();
                print!("{area:?},{},{n},{SCALE}", r.label());
                for t in [
                    c.a_at_four,
                    c.travel[0],
                    c.travel[1],
                    c.travel[2],
                    c.no_return,
                ] {
                    print!(",{},{}", t.low, t.high);
                }
                println!()
            }
        }
    }
}
pub fn projection() {
    println!("route,projection,a,b,c,path_b,path_c,drag_work");
    for route in [Shared, Twins, Pinned, Matched, Diverted] {
        for j in -20..=20 {
            let p = j as f64 / 20.;
            let s = Setup {
                route,
                overlap: p,
                ..Setup::named("positive").unwrap()
            };
            let y = s.run(64).unwrap().end();
            let [a, b, c] = y.turns;
            println!(
                "{},{p:.2},{a:.10},{b:.10},{c:.10},{:.10},{:.10},{:.10}",
                route.label(),
                y.delay[0],
                y.delay[1],
                y.heat
            )
        }
    }
}
pub fn map() {
    println!("drag,storage,b,c,path,drag_work");
    for i in 0..=30 {
        for j in 0..=30 {
            let drag = (4 + i) as f64 / 100.;
            let beta = j as f64 / 30.;
            let s = Setup {
                drag,
                storage: [0., beta],
                ..Setup::default()
            };
            let y = s.run(32).unwrap().end();
            println!(
                "{drag:.2},{beta:.9},{:.9},{:.9},{:.9},{:.9}",
                y.turns[1], y.turns[2], y.delay[0], y.heat
            )
        }
    }
}

/// An energy-matched common line. Each possible common delay is
/// constrained separately by Stationary::exclusion, beyond these samples.
pub fn constant() {
    let fixed = stationary();
    let (short, long) = fixed.exclusion();
    println!("delay,b,c,loss,scale,b_lo,b_hi,c_lo,c_hi,short_c_hi,long_b_lo");
    for quarters in 1..=64 {
        let delay = quarters as f64 / 4.;
        let [b, c] = fixed.at_quarters(quarters).unwrap();
        let y = Setup {
            delay,
            ..Setup::on(Matched)
        }
        .run(64)
        .unwrap()
        .end();
        println!(
            "{delay:.2},{:.10},{:.10},{:.10},{SCALE},{},{},{},{},{},{}",
            y.turns[1], y.turns[2], y.heat, b.low, b.high, c.low, c.high, short.high, long.low
        )
    }
}

pub fn response() {
    println!("parameter,value,steps,b,c,path,peak_path,drag_work,taken,remainder");
    for k in ["mass", "spring", "added", "matched"] {
        for i in 0..=32 {
            let mut s = Setup::default();
            let (v, tap) = match k {
                "mass" => {
                    s.mass = i as f64 / 32.;
                    (s.mass, 0.)
                }
                "spring" => {
                    s.spring = i as f64 / 400.;
                    (s.spring, 0.)
                }
                "added" => {
                    let extra = i as f64 / 160.;
                    s.drag += extra;
                    (extra, extra / s.drag)
                }
                _ => {
                    let f = i as f64 / 32.;
                    (f, f)
                }
            };
            let n = if k == "mass" { 256 } else { 64 };
            let r = s.run(n).unwrap();
            let y = r.end();
            let peak = (0..=512)
                .map(|q| r.at(q as f64 / 8.).unwrap().delay[0])
                .fold(0., f64::max);
            println!(
                "{k},{v:.8},{n},{:.10},{:.10},{:.9},{peak:.9},{:.9},{:.9},{:.3e}",
                y.turns[1],
                y.turns[2],
                y.delay[0],
                y.heat,
                y.heat * tap,
                y.remaining()
            )
        }
    }
}
pub fn delivery(native: bool) {
    use aether_ebb::{Standby, Stroke};
    println!("region,route,channel,a,b,c,physical,received,reply");
    for (name, area) in [
        ("nominal", Region::Nominal),
        ("box", Region::Box),
        ("meter", Region::Meter),
        ("positive", Region::Positive),
        ("negative", Region::Negative),
        ("neutral", Region::Neutral),
    ] {
        for route in Route::ALL {
            let [a, b, c] = audited(route, area).unwrap();
            let total = (a + b + c) as usize;
            let raw = "W\n".repeat(total);
            if native {
                assert_eq!(
                    raw,
                    super::execute("crease", &["work", route.label(), name], "")
                )
            }
            for (case, count) in [
                ("faithful", total),
                ("repeat", 2 * total),
                ("drop", total.saturating_sub(1)),
            ] {
                let mut peer = Standby::default();
                let answer: String = (0..count)
                    .map(|_| format!("{}\n", peer.receive(Stroke::Work)))
                    .collect();
                let sent = "W\n".repeat(count);
                if native {
                    assert_eq!(super::execute("ebb", &["standby", "never"], &sent), answer)
                }
                let project = |s: &str| {
                    if s.is_empty() {
                        String::from("none")
                    } else {
                        s.trim().replace('\n', " ")
                    }
                };
                println!(
                    "{name},{},{case},{a},{b},{c},{},{},{}",
                    route.label(),
                    project(&raw),
                    project(&sent),
                    project(&answer)
                )
            }
        }
    }
}

/// Each pair of columns at the two prefix cuts can certify order without
/// exposing the cut or traversal times to the receiver.
pub fn race() {
    let r = aether_crease::proof::race().unwrap();
    println!("metric,b_lo,b_hi,c_lo,c_hi,scale");
    for (label, [b, c]) in [
        ("moving", r.moving),
        ("delay", r.delays),
        ("left", r.left),
        ("right", r.right),
        ("at_10.5", r.moving_prefix),
        ("at_11.3125", r.fixed_prefix),
    ] {
        println!("{label},{},{},{},{},{SCALE}", b.low, b.high, c.low, c.high);
    }
}

fn fitted(
    steps: u32,
    target: f64,
    mut lo: f64,
    mut hi: f64,
    i: usize,
) -> (f64, aether_crease::drive::Run) {
    let line = |delay| {
        Setup {
            delay,
            ..Setup::on(Matched)
        }
        .run(steps)
        .unwrap()
    };
    assert!(line(lo).end().turns[i] < target && line(hi).end().turns[i] > target);
    for _ in 0..36 {
        let mid = (lo + hi) / 2.;
        if line(mid).end().turns[i] < target {
            lo = mid
        } else {
            hi = mid
        }
    }
    let delay = (lo + hi) / 2.;
    (delay, line(delay))
}

/// A numerical representative of the exact pair. Delays are fitted
/// outside both trials. Each run has a fixed, independent preparation.
pub fn replica() {
    println!("steps,mark,delay_b,delay_c,moving_b,moving_c,fixed_b,fixed_c,pass_b,pass_c,static_b,static_c");
    for n in [32, 64, 128] {
        let moving = Setup::default().run(n).unwrap();
        let [_, b, c] = moving.end().turns;
        let (db, bline) = fitted(n, b, 3.23, 3.30, 1);
        let (dc, cline) = fitted(n, c, 7.19, 7.27, 2);
        let fixed_b = bline.end().turns[1];
        let fixed_c = cline.end().turns[2];
        for i in 1..=105 {
            let q = i as f64 / 100.;
            let pass = |r: &aether_crease::drive::Run, j| mark(r.passage(j, q).unwrap());
            println!("{n},{q:.2},{db:.12},{dc:.12},{b:.12},{c:.12},{fixed_b:.12},{fixed_c:.12},{},{},{},{}",pass(&moving,1),pass(&moving,2),pass(&bline,1),pass(&cline,2));
        }
    }
}
