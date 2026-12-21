use super::*;

fn setups() -> [(&'static str, Plan); 4] {
    let line = Plan::plain(false, false);
    [
        ("ring", Plan::plain(true, true)),
        ("open", Plan::plain(false, true)),
        ("same", line),
        ("reverse", Plan { right: -1, ..line }),
    ]
}

pub fn atlas() {
    println!("case,t,offset,right,left,through");
    for (name, p) in setups() {
        let mut s = p.sheet();
        for t in 0..=52 {
            for (i, &m) in s.field.iter().enumerate() {
                let idx = i as isize - (p.length() / 2) as isize;
                // The line has 321 samples. Clip only the published view.
                if idx.abs() <= 48 {
                    println!(
                        "{name},{t},{idx},{},{},{}",
                        m.right,
                        m.left,
                        s.air.transmission(m)
                    );
                } else {
                    assert_eq!(s.air.transmission(m), 0.);
                }
            }
            s.tick(|i| p.light(t, i));
        }
    }
}

// A bound on |v| at *every* future sample without additional light.
// Each travelling component undergoes only translation and convex mixing.
fn limits(s: &Sheet) -> (f64, f64) {
    s.field.iter().fold((0., 0.), |(a, b), m| {
        (a.max(m.right.abs()), b.max(m.left.abs()))
    })
}

pub fn cuts() {
    println!("case,edit,t,old,old_energy,stored,removed,max_cell_change,right,left,initial,birth,blackout,distance,sites,pieces,pulses,sum,peak,heat,escaped,final,error");
    for (name, p) in setups() {
        let mut base = p.sheet();
        let mut early = Record::new(p.length());
        for t in 0..20 {
            early.observe(&base, View::inspect(&base), t, p.lag);
            base.tick(|i| p.light(t, i));
        }
        assert!(early.birth.is_none() && early.dark > 0);
        let before = base.energy();
        let old_energy = base
            .field
            .iter()
            .zip(&early.old)
            .filter(|(_, o)| **o)
            .map(|(m, _)| m.energy())
            .sum::<f64>();
        for edit in [
            "none",
            "remove_old",
            "keep_old",
            "empty",
            "flip_all",
            "flip_left",
            "fold",
            "alternate",
            "exchange",
        ] {
            let mut s = base.clone();
            for (i, m) in s.field.iter_mut().enumerate() {
                match edit {
                    "remove_old" if early.old[i] => *m = Motion::default(),
                    "keep_old" if !early.old[i] => *m = Motion::default(),
                    "empty" => *m = Motion::default(),
                    "flip_all" => *m = m.reversed(),
                    "flip_left" => m.left = -m.left,
                    "fold" => {
                        m.right = m.right.abs();
                        m.left = m.left.abs();
                    }
                    "alternate" if i % 2 == 0 => *m = m.reversed(),
                    "exchange" => *m = m.reflected(),

                    _ => (),
                }
            }
            let mut observer = Record::new(p.length());
            observer.old.clone_from(&early.old);
            observer.dark = early.dark;
            let mut account = Account::default();
            let mut sum = 0.;
            let mut peak = 0f64;
            let mut pulses = 0;
            let mut lit = false;
            let loss = before - s.energy();
            let delta = s
                .field
                .iter()
                .zip(&base.field)
                .map(|(a, b)| (a.energy() - b.energy()).abs())
                .fold(0., f64::max);
            let (r, l) = limits(&s);
            let first = View::inspect(&s).open;
            for t in 20..=52 {
                let v = View::inspect(&s);
                observer.observe(&s, v, t, p.lag);
                pulses += usize::from(!lit && v.open > 0);
                lit = v.open > 0;
                sum += v.total;
                peak = peak.max(v.total);
                if t < 52 {
                    account.dark(&mut s);
                }
            }
            let b = observer.birth.unwrap_or_default();
            let bill = account.bill;
            println!("{name},{edit},20,{},{old_energy},{before},{loss},{delta},{r},{l},{first},{},{},{},{},{},{pulses},{sum},{peak},{},{},{},{}",
                observer.old.iter().filter(|v|**v).count(),b.contact,b.gap,b.distance,b.size,b.pieces,
                bill.heat,bill.escaped,s.energy(),account.peak);
        }
    }
}

// Later episodes can return to the old site. Preserve them individually.
#[derive(Default)]
struct Episode {
    start: usize,
    gap: usize,
    distance: usize,
    sum: f64,
    peak: f64,
    pieces: usize,
}

fn later(name: &str, p: Plan, detail: bool) {
    let mut s = p.sheet();
    let n = p.length();
    let mut old = Record::new(n);
    let mut a = Account::default();
    let mut current = None;
    let mut closed = 0;
    let mut episodes = 0;
    let mut stop = 0;
    let mut bound = 0.;
    let mut last = 0;
    let mut last_bound = 0.;
    let mut distance = n;
    let mut min_speed = f64::INFINITY;
    let mut max_single = 0f64;
    let end = if p.ring { 512 } else { 200 };
    for t in 0..=end {
        let v = View::inspect(&s);
        old.observe(&s, v, t, p.lag);
        if t > p.lag {
            let (r, l) = limits(&s);
            last_bound = r + l;
            if stop == 0 && last_bound <= s.air.yield_speed {
                stop = t;
                bound = last_bound;
            }
            if stop > 0 {
                assert_eq!(v.open, 0);
            }
            if old.birth.is_none() {
                min_speed = min_speed.min(v.peak);
            }
            if t == 20 {
                max_single = r.max(l);
            }
            if v.open == 0 {
                if let Some(e) = current.take() {
                    let e: Episode = e;
                    episodes += 1;
                    if detail {
                        println!(
                            "{name},{},{episodes},{},{},{},{},{},{},{},{},{}",
                            p.air.spread,
                            e.start,
                            t - 1,
                            e.gap,
                            e.distance,
                            distance,
                            e.pieces,
                            e.sum,
                            e.peak,
                            v.energy
                        );
                    }
                    last = t - 1;
                    distance = n;
                }
                closed += 1;
            } else if let Some(b) = old.birth.as_ref() {
                let e = current.get_or_insert_with(|| Episode {
                    start: t,
                    gap: closed,
                    distance: n,
                    ..Episode::default()
                });
                let mut d = n;
                for (i, &m) in s.field.iter().enumerate() {
                    if s.air.transmission(m) > 0. {
                        for (j, _) in old.old.iter().enumerate().filter(|(_, x)| **x) {
                            d = d.min(bench::distance(i, j, n, s.edge));
                        }
                    }
                }
                if t == e.start {
                    e.distance = d;
                }
                if t == b.contact {
                    assert_eq!(d, b.distance);
                }
                distance = distance.min(d);
                e.sum += v.total;
                e.peak = e.peak.max(v.total);
                e.pieces = e.pieces.max(v.pieces);
                closed = 0;
            } else {
                closed = 0;
            }
        }
        if t < end {
            a.step(&mut s, |i| p.light(t, i));
        }
    }
    if !detail {
        let b = old.birth.unwrap_or_default();
        println!("{name},{},{end},{},{},{},{min_speed},{max_single},{episodes},{last},{},{stop},{bound},{last_bound},{},{},{},{},{},{},{}",
               p.air.spread,b.contact,b.gap,b.distance,u8::from(current.is_some()),a.bill.input,a.bill.transmitted,a.bill.returned,a.bill.heat,a.bill.escaped,s.energy(),a.peak);
    }
}
fn lifetime(detail: bool) {
    for (name, p) in setups() {
        for spread in [0., 0.03125, 0.0625, 0.125, 0.1875, 0.25, 0.375, 0.5] {
            later(
                name,
                Plan {
                    air: Medium { spread, ..p.air },
                    ..p
                },
                detail,
            );
        }
    }
}
pub fn returns() {
    println!(
        "case,spread,episode,start,last,gap,first_distance,min_distance,pieces,sum,peak,remaining"
    );
    lifetime(true)
}
pub fn bound() {
    println!("case,spread,horizon,birth,blackout,distance,min_peak,strongest20,complete,last,censored,certain,limit,end_limit,dose,passed,reflected,heat,escaped,stored,error");
    lifetime(false)
}
