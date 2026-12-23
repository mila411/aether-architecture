use super::*;
use aether_vestige::{
    glass::{Glass, Receiver},
    launch::Launch,
};

const CROWD: [(&str, Launch); 2] = [
    (
        "twist",
        Launch::Motion(Rotor {
            q: std::f64::consts::FRAC_PI_2,
            p: -2.,
        }),
    ),
    ("pair", Launch::Light(Light::new(2., 2.))),
];

fn prepare(m: Material, remote: Launch, local: Launch) -> World {
    let mut w = World::dark(Bonds::stack(Wiring::Advance), m);
    remote.column(&mut w);
    local.at(&mut w, 0);
    w
}
struct Joint {
    a: Vec<Meeting>,
    b: Vec<Meeting>,
    glass: Vec<Meeting>,
    start: f64,
    remaining: f64,
    other_work: f64,
    absorbed: f64,
    removed: f64,
    delivered: f64,
    scattered: f64,
    stored: f64,
    error: f64,
}
fn trial(m: Material, remote: Launch, local: Launch, g: Glass, cut: &str, slots: usize) -> Joint {
    let mut w = prepare(m, remote, local);
    let mut rx = Receiver::cold(g);
    let mut z = Joint {
        a: vec![],
        b: vec![],
        glass: vec![],
        start: w.energy(),
        remaining: 0.,
        other_work: 0.,
        absorbed: 0.,
        removed: 0.,
        delivered: 0.,
        scattered: 0.,
        stored: 0.,
        error: 0.,
    };
    let peer = w.bonds.index(DEPTH - WIDTH / 2, WIDTH / 2);
    for t in 0..slots {
        let mut feed = None;
        w.inspect(false, |i, h| {
            if i == peer {
                z.b.push(h);
            }
            if i == 0 {
                z.a.push(h);
                feed = h.flash();
            } else {
                z.other_work += h.paid;
            }
        });
        // Only the counterfactual bench has dates or named places.
        match cut {
            "intact" | "cold" | "dark" | "dim" => {}
            "local" => {
                if t == 23 {
                    z.removed -= w.replace(0, Rotor::default())
                }
            }
            "peer" => {
                if t == 22 {
                    z.removed -= w.replace(peer, Rotor::default())
                }
            }
            "dim_before" => {
                if t == 23 {
                    z.removed += rx.clear_motion()
                }
            }
            "out" => z.removed += w.collect(0),
            "old" => {
                if t < WIDTH {
                    z.absorbed += feed.take().map_or(0., |f| f.work);
                }
            }
            "new" => {
                if t >= WIDTH {
                    z.absorbed += feed.take().map_or(0., |f| f.work);
                }
            }
            v => {
                if t == v.parse::<usize>().expect("one blocked slot") {
                    z.absorbed += feed.take().map_or(0., |f| f.work);
                }
            }
        }
        let result = rx.step(feed);
        if cut == "dim" && t == 23 {
            z.removed += rx.clear_motion();
        }
        z.glass.push(result.hit);
        z.delivered += result.flash.map_or(0., |f| f.work);
        z.scattered += result.lost_light;
        z.stored = rx.energy();
        z.remaining = w.energy();
        z.error = z.error.max(
            (z.start
                - z.remaining
                - z.stored
                - z.removed
                - z.other_work
                - z.scattered
                - z.delivered
                - z.absorbed)
                .abs(),
        );
    }
    assert!(z.error < 2e-10);
    z
}

fn control(
    key: &str,
    m: Material,
    g: Glass,
    sign: i32,
    cut: &str,
    r: &Joint,
    reference: &[Meeting],
) {
    let load = m.load;
    let a = &r.a;
    let b = &r.glass;
    // Do not include the launch packet in a comparison of arrivals.
    let diff = first(&a[1..], &reference[1..], |x, y| light(x.rays, y.rays));
    let first_in = if diff < 0 { -1 } else { diff + 1 };
    let end = index(episodes(m.law, a).first().and_then(|r| r.end));
    let port = |v: &[Meeting]| v.iter().find(|h| h.paid > 0.).map_or(0, |c| c.crest);
    let past = port(&a[..WIDTH]);
    let late = port(&a[WIDTH..]);
    let effect = port(b);
    println!("{key},{load},{sign},{cut},{past},{late},{effect},{first_in},{},{end},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
        turn(m.law,&a[..WIDTH],0),turn(m.law,&r.b[..WIDTH],0),turn(m.law,&a[..VIEW],WIDTH),
        ready(a,WIDTH),peak(m.law,&a[WIDTH..]),total(&a[..WIDTH]),total(&a[WIDTH..]),
        peak(g.material.law,&b[..WIDTH]),peak(g.material.law,&b[WIDTH..]),ready(b,0),turn(g.material.law,b,0),
        b.iter().filter(|v|v.paid>0.).count(),r.delivered,r.start,r.remaining,r.other_work,r.absorbed,r.removed,r.scattered,r.stored,r.error);
}

pub fn joined(table: &str) {
    match table{
        "pair"=>return pair(),
        "controls"=>println!("seed,load,local,cut,past_port,late_port,glass_port,first_in,initial,stop,peer,renewal,first_late,peak,early_work,late_work,glass_early,glass_late,glass_first,glass_turn,glass_count,delivered,start,final,other,bypassed,removed,scattered,stored,error"),
        "window"=>println!("seed,load,local,slots,origin_turn,origin_first,origin_count,origin_work,glass_turn,glass_first,glass_count,glass_work"),
        "coupled"=>println!("seed,load,local,t,a,b,q,p,energy,crest,paid,x,y,glass_q,glass_p,glass_energy,glass_crest,delivered"),
        _=>unreachable!()
    }
    let g = Glass::default();
    for (key, seed) in CROWD {
        for load in [1. / 16., 1. / 64.] {
            if table == "coupled" && load != 1. / 16. {
                continue;
            }
            let m = mat(load);
            let reference = trial(m, seed, seed, g, "intact", END);
            for (sign, local) in [(1, seed), (-1, seed.reflected())] {
                let r = trial(m, seed, local, g, "intact", END);
                assert_eq!(
                    first(&r.a[1..98], &reference.a[1..98], |x, y| light(
                        x.rays, y.rays
                    )),
                    -1
                );
                match table {
                    "controls" => {
                        let mut variants: Vec<String> = [
                            "intact",
                            "local",
                            "peer",
                            "out",
                            "dim_before",
                            "dim",
                            "old",
                            "new",
                            "cold",
                            "dark",
                        ]
                        .iter()
                        .map(|s| s.to_string())
                        .collect();
                        variants.extend(
                            r.a[..VIEW]
                                .iter()
                                .enumerate()
                                .filter(|(_, h)| h.paid > 0.)
                                .map(|(t, _)| t.to_string()),
                        );
                        for cut in variants {
                            let lamp = if cut == "dark" { Launch::Dark } else { seed };
                            let here = if cut == "cold" { Launch::Dark } else { local };
                            let x = trial(m, lamp, here, g, &cut, VIEW);
                            control(key, m, g, sign, &cut, &x, &reference.a[..VIEW]);
                        }
                    }
                    "window" => {
                        for n in [VIEW, 56, 72, 98, END] {
                            let a = &r.a[..n];
                            let b = &r.glass[..n];
                            println!(
                                "{key},{load},{sign},{n},{},{},{},{},{},{},{},{}",
                                turn(m.law, a, WIDTH),
                                ready(a, WIDTH),
                                a[WIDTH..].iter().filter(|h| h.paid > 0.).count(),
                                total(&a[WIDTH..]),
                                turn(g.material.law, b, 0),
                                ready(b, 0),
                                b.iter().filter(|h| h.paid > 0.).count(),
                                g.scale * total(b)
                            );
                        }
                    }
                    "coupled" => {
                        for (t, (a, b)) in r.a.iter().zip(&r.glass).enumerate() {
                            println!(
                                "{key},{load},{sign},{t},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
                                a.rays.a,
                                a.rays.b,
                                a.after.q,
                                a.after.p,
                                m.law.energy(a.after),
                                a.crest,
                                a.paid,
                                b.rays.a,
                                b.rays.b,
                                b.after.q,
                                b.after.p,
                                g.material.law.energy(b.after),
                                b.crest,
                                g.scale * b.paid
                            );
                        }
                    }
                    _ => unreachable!(),
                }
            }
        }
    }
}

/// Test reversal of the entire preparation separately from reversal of
/// either history. Late columns refer to the observer, glass to the load.
fn pair() {
    let g = Glass::default();
    println!("seed,load,donor,local,init,stop,peer,renewal,first,second,first_port,first_work,total,glass_first,glass_port,glass_turn,glass_work,near_equal,opposite_inputs,error");
    for (key, lamp) in CROWD {
        for load in [1. / 16., 1. / 64.] {
            let m = mat(load);
            for (d, donor) in [(1, lamp), (-1, lamp.reflected())] {
                let base = trial(m, donor, donor, g, "intact", VIEW);
                let opposite = trial(m, donor.reflected(), donor.reflected(), g, "intact", VIEW);
                for (s, local) in [(1, lamp), (-1, lamp.reflected())] {
                    let x = trial(m, donor, local, g, "intact", VIEW);
                    let a = &x.a;
                    let p = &x.glass;
                    let mut late = a
                        .iter()
                        .enumerate()
                        .skip(WIDTH)
                        .filter(|(_, c)| c.paid > 0.);
                    let first_pay = late.next();
                    let second = late.next();
                    let near_equal = first(&a[1..], &base.a[1..], |x, y| light(x.rays, y.rays)) < 0;
                    let opposite_inputs = a[WIDTH..]
                        .iter()
                        .zip(&opposite.a[WIDTH..])
                        .all(|(x, y)| x.rays.a == -y.rays.a && x.rays.b == -y.rays.b);
                    println!(
                        "{key},{load},{d},{s},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
                        turn(m.law, &a[..WIDTH], 0),
                        index(episodes(m.law, a)[0].end),
                        turn(m.law, &x.b[..WIDTH], 0),
                        turn(m.law, a, WIDTH),
                        index(first_pay.map(|(t, _)| t)),
                        index(second.map(|(t, _)| t)),
                        first_pay.map_or(0, |(_, c)| c.crest),
                        first_pay.map_or(0., |(_, c)| c.paid),
                        total(&a[WIDTH..]),
                        ready(p, 0),
                        p.iter().find(|h| h.paid > 0.).map_or(0, |c| c.crest),
                        turn(g.material.law, p, 0),
                        x.delivered,
                        u8::from(near_equal),
                        u8::from(opposite_inputs),
                        x.error
                    );
                }
            }
        }
    }
}
