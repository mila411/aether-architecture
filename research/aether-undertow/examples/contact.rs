//! One packet can return from the load. Follow both directions of transfer.
use aether_undertow::{
    Channel, Current,
    Launch::{self, *},
    Mouth, Profile,
};

pub struct Trial {
    pub name: &'static str,
    pub wave: Launch,
    pub contact: Mouth,
    pub price: f64,
}

pub fn cases() -> Vec<Trial> {
    let single = 1. / 6.;
    [
        ("one", P, 2., None, single, 1. / 40.),
        ("quiet", Q, 2., None, single, 1. / 40.),
        ("miss", P, 2., None, 0.17, 1. / 40.),
        ("repeat", P, 2., None, 1. / 16., 1. / 32.),
        ("clock", P, 2., Some(0.4), 1. / 16., 1. / 32.),
        ("cheap", P, 2., Some(0.4), 1. / 16., 1. / 64.),
        ("many", P, 2., None, 0.02, 1. / 64.),
        ("node", P, 0., Some(0.1), 1. / 16., 1. / 32.),
        ("a", A, 4.5, None, 0.18, 1. / 16.),
        ("b", B, 4.5, None, 0.18, 1. / 16.),
        ("a_tick", A, 4.5, Some(0.4), 0.18, 1. / 16.),
        ("b_tick", B, 4.5, Some(0.4), 0.18, 1. / 16.),
        ("single_tick", S, 0., Some(0.55), 0.125, 1. / 16.),
        ("double_peak", D, 0., Some(0.55), 0.125, 1. / 16.),
        ("reversed", P, 6., None, single, 1. / 40.),
    ]
    .into_iter()
    .map(|(name, wave, x, tick, work, price)| Trial {
        name,
        wave,
        contact: Mouth { x, tick, work },
        price,
    })
    .collect()
}

pub fn flows() {
    println!("case,index,channel,from,to,incoming,back,net,price,paid");
    for c in cases() {
        let run = c.contact.run(&c.wave.profile()).unwrap();
        for (i, e) in run.transfers.iter().enumerate() {
            println!(
                "{},{i},{},{:.14},{:.14},{:.14},{:.14},{:.14},{},{}",
                c.name,
                e.window.channel.letter(),
                e.window.from,
                e.window.to,
                e.into,
                e.back,
                e.net(),
                c.price,
                u8::from(e.net() >= c.price)
            )
        }
    }
}

pub fn show(s: &str) -> &str {
    if s.is_empty() {
        "-"
    } else {
        s
    }
}

pub fn contact() {
    println!("case,launch,x,tick,threshold,price,episodes,wire,clear,clock,load,total,residual");
    for c in cases() {
        let p = c.wave.profile();
        let m = c.contact;
        let r = m.run(&p).unwrap();
        let signal = r.wire(c.price).unwrap();
        println!(
            "{},{:?},{},{},{},{},{},{},{:.14},{:.14},{:.14},{:.14},{:.6e}",
            c.name,
            c.wave,
            m.x,
            m.tick.unwrap_or(0.),
            m.work,
            c.price,
            r.transfers.len(),
            show(&signal),
            r.clear,
            r.clock,
            r.load,
            r.energy(),
            r.energy() - p.energy()
        )
    }
}

pub fn coherent() {
    println!("case,slices,from,to,routed,incident,coherent,other,discrepancy");
    for c in cases()
        .into_iter()
        .filter(|c| matches!(c.name, "one" | "repeat" | "b" | "reversed"))
    {
        let p = c.wave.profile();
        let first = c.contact.run(&p).unwrap().transfers[0];
        for n in [1, 2, 4, 8, 16, 32, 64, 128] {
            let w = first.window;
            let (a, b) = Current::pulse(&p, c.contact.x, w.from, w.to, n).unwrap();
            println!(
                "{},{n},{:.12},{:.12},{:.15},{a:.15},{b:.15},{:.15},{:.8e}",
                c.name,
                w.from,
                w.to,
                first.into,
                a - b,
                (first.into - a).abs()
            )
        }
    }
}

// Independent check on the phase-speed partition. Fly each ray from its
// actual launch position and test the aggregate at the very instant it
// reaches the mouth. No roots, intervals or partition lines enter.
fn trace(w: &Profile, m: Mouth, n: usize) -> [f64; 3] {
    let length = w.length();
    let end = w.knots().iter().map(|v| v.abs()).sum::<f64>()
        / (4. * m.work.min(m.tick.unwrap_or(m.work)));
    let mut r = [0.; 3];
    for i in 0..n {
        let y = (i as f64 + 0.5) * length / n as f64;
        let e = (w.at(m.x + y).powi(2) + w.at(m.x - y).powi(2)) * length / (4. * (n * n) as f64);
        for j in 0..n {
            let v = (j as f64 + 0.5) / n as f64;
            let mut t = y / v;
            let mut color = 0;
            while t <= end {
                let u = w.light(m.x, t);
                if u < -m.work {
                    color = match color {
                        0 => 2,
                        2 => 0,
                        c => c,
                    }
                } else if m.tick.is_some_and(|g| u > g) {
                    color = match color {
                        0 => 1,
                        1 => 0,
                        c => c,
                    }
                }
                t += length / v;
            }
            r[color] += e;
        }
    }
    r
}

pub fn geometry() {
    println!("case,steps,points,clear,clock,load,max_error");
    for c in cases()
        .into_iter()
        .filter(|c| matches!(c.name, "one" | "repeat" | "clock" | "b_tick" | "many"))
    {
        let p = c.wave.profile();
        let r = c.contact.run(&p).unwrap();
        for n in [16, 32, 64, 128, 256, 512] {
            let [a, b, d] = trace(&p, c.contact, n);
            let err = (a - r.clear)
                .abs()
                .max((b - r.clock).abs())
                .max((d - r.load).abs());
            println!(
                "{},{n},{},{a:.12},{b:.12},{d:.12},{err:.10e}",
                c.name,
                2 * n * n
            );
        }
    }
}

pub fn clock() {
    println!("tick,work,clock,first,second_in,second_back,second_net,price,wire");
    let p = P.profile();
    for i in 0..=60 {
        let g = i as f64 / 100.;
        let m = Mouth {
            x: 2.,
            tick: if i < 2 { None } else { Some(g) },
            work: 1. / 16.,
        };
        if i == 1 {
            continue;
        }
        let r = m.run(&p).unwrap();
        let ws = r
            .transfers
            .iter()
            .filter(|e| e.window.channel == Channel::Load)
            .collect::<Vec<_>>();
        assert_eq!(ws.len(), 2);
        for price in [1. / 64., 1. / 32., 1. / 24.] {
            println!(
                "{g},{},{:.14},{:.14},{:.14},{:.14},{:.14},{price},{}",
                m.work,
                r.clock,
                ws[0].net(),
                ws[1].into,
                ws[1].back,
                ws[1].net(),
                show(&r.wire(price).unwrap())
            )
        }
    }
}

pub fn surface() {
    println!("launch,x,threshold,opens,first,last,load,paid");
    for (l, g) in [(A, 0.18), (B, 0.18), (P, 1. / 6.), (Q, 1. / 6.)] {
        let p = l.profile();
        for i in 0..=160 {
            let x = p.length() * i as f64 / 160.;
            let m = Mouth {
                x,
                work: g,
                tick: None,
            };
            let r = m.run(&p).unwrap();
            let first = r
                .transfers
                .first()
                .map(|w| format!("{:.12}", w.window.from));
            let last = r.transfers.last().map(|w| format!("{:.12}", w.window.to));
            println!(
                "{l:?},{x},{g},{},{},{},{:.14},{}",
                r.transfers.len(),
                first.as_deref().unwrap_or("none"),
                last.as_deref().unwrap_or("none"),
                r.load,
                r.wire(1. / 40.).unwrap().len()
            );
        }
    }
}
