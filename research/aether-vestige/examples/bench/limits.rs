//! Match a stroke with its own episode. The table of alternatives is
//! solely for the bench. Each physical load needs only the current pulse.
use super::{
    twins::{self, Test},
    *,
};
use aether_vestige::{
    glass::Glass,
    junction::{self as port, DRAW, PRICE},
    launch::Launch,
};

const SECOND: f64 = 9. / 65536.;

#[derive(Default)]
struct End {
    peak: f64,
    next: f64,
    at: Option<usize>,
    port: i8,
    episode: Option<usize>,
    completed: Option<usize>,
    direction: i8,
    // Current episode
    entry: Option<usize>,
    arc: f64,
    turn: Option<usize>,
    sign: i8,
    // One fixed price for the specific trial
    actions: Vec<(usize, i8)>,
}
impl End {
    fn see(&mut self, t: usize, g: Glass, h: Meeting, price: f64) {
        if g.material.law.energy(h.after) <= g.material.law.stiffness {
            self.entry = None;
            self.arc = 0.;
            self.turn = None;
            self.sign = 0;
        } else {
            self.entry.get_or_insert(t);
            self.arc += h.arc / TAU;
            if self.arc.abs() >= 1. && self.turn.is_none() {
                self.turn = Some(t);
                self.sign = self.arc.signum() as i8;
            }
        }
        let work = h.paid * g.scale;
        if work > self.peak {
            self.next = self.peak;
            self.peak = work;
            self.at = Some(t);
            self.port = h.crest;
            self.episode = self.entry;
            self.completed = None;
            self.direction = 0;
        } else {
            self.next = self.next.max(work);
        }
        if self.entry.is_some() && self.episode == self.entry {
            self.completed = self.turn;
            self.direction = self.sign;
        }
        if work >= price {
            self.actions.push((t, h.crest));
        }
    }
}

struct Trial {
    g: Glass,
    price: f64,
    lab: Test,
    arms: [End; 2],
    unresolved: Option<usize>,
}
impl Trial {
    fn new(g: Glass, price: f64) -> Self {
        Self {
            g,
            price,
            lab: Test::new(g),
            arms: Default::default(),
            unresolved: None,
        }
    }
    fn visit(&mut self, t: usize, f: [Option<Flash>; 4]) {
        if self.unresolved.is_some() {
            return;
        }
        let Some(hits) = self.lab.try_visit(t, f) else {
            self.unresolved = Some(t);
            return;
        };
        for (arm, hit) in self.arms.iter_mut().zip(hits) {
            arm.see(t, self.g, hit, self.price);
        }
    }
    fn interval(&self) -> (f64, f64, bool, bool) {
        let [l, r] = &self.arms;
        let lo = l.next.max(r.next);
        let hi = l.peak.min(r.peak);
        let colors = self.lab.signs();
        let common = self.lab.shared;
        let possible = self.unresolved.is_none()
            && self.lab.prepared()
            && lo < hi
            && self
                .arms
                .iter()
                .zip(colors)
                .all(|(q, d)| q.port == d && q.at >= common);
        let completed = possible
            && self
                .arms
                .iter()
                .all(|q| q.completed.is_some() && q.direction == q.port);
        (lo, hi, possible, completed)
    }
    fn report(&self) -> String {
        let [l, r] = &self.arms;
        let (lo, hi, possible, completed) = self.interval();
        let many = lo.max(l.peak.max(r.peak) / 2.);
        let common = self.lab.shared;
        let before = completed && self.arms.iter().all(|q| q.completed < q.at);
        let by = completed && self.arms.iter().all(|q| q.completed <= q.at);
        let fixed = possible && self.price > lo && self.price <= hi;
        let script = |q: &End| {
            if q.actions.is_empty() {
                "-".to_string()
            } else {
                q.actions
                    .iter()
                    .map(|(t, p)| format!("{p}@{t}"))
                    .collect::<Vec<_>>()
                    .join("|")
            }
        };
        format!("{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
            self.g.scale,self.g.material.load,self.price,index(common),index(self.lab.mismatch),u8::from(self.lab.prepared()),
            index(l.at),l.port,index(l.completed),l.direction,l.peak,index(r.at),r.port,index(r.completed),r.direction,r.peak,
            lo,hi,many,u8::from(possible),u8::from(completed),u8::from(by),u8::from(before),u8::from(completed&&many<hi),
            u8::from(fixed),u8::from(fixed&&completed),script(l),script(r),self.lab.error)
    }
}
const DETAILS:&str="scale,draw,price,common,unequal,prepared,left_at,left_port,left_turn,left_dir,left_peak,right_at,right_port,right_turn,right_dir,right_peak,low,high,burst_low,possible,both,by,before,burst_both,fixed,fixed_both,left,right,error";

pub fn limits(table: &str) {
    if table == "location" {
        return location();
    }
    if matches!(table, "hold" | "rebuild") {
        return hold(table);
    }
    if table == "refine" {
        return refine();
    }
    if table == "routes_mesh" {
        return routes_mesh();
    }
    if matches!(table, "mesh" | "changes" | "soft") {
        return vary(table);
    }
    let scan = table == "frontier";
    let mut w = twins::stack(mat(1. / 16.), Launch::twist(), WIDTH);
    let mut trials = vec![];
    if scan {
        for units in (3200..=4800).step_by(50) {
            for j in 1..=64 {
                trials.push(Trial::new(
                    Glass {
                        scale: 1. / f64::from(units),
                        ..port::material(f64::from(j) / 64.)
                    },
                    PRICE,
                ));
            }
        }
    } else {
        for (draw, price) in [(DRAW, PRICE), (17. / 32., SECOND), (1. / 8., PRICE)] {
            trials.push(Trial::new(port::material(draw), price));
        }
    }
    println!("slots,{DETAILS}");
    let n = if scan { END } else { 512 };
    for t in 0..n {
        let feed = port::advance(&mut w);
        for v in &mut trials {
            v.visit(t, feed.pulses);
        }
        if t + 1 == n
            || !scan && [47, 71, 97, 111, 112, 113, 114, 115, 116, 117, 127, 255].contains(&t)
        {
            for v in &trials {
                assert!(v.unresolved.is_none());
                println!("{},{}", t + 1, v.report());
            }
        }
    }
}

fn vary(table: &str) {
    println!("case,value,width,source_steps,receiver_steps,slots,unresolved,inputs,initial,final,unused,exits,balance,{DETAILS}");
    let mut rows = vec![];
    match table {
        "mesh" => {
            for sub in [1, 2, 4, 8, 16, 32, 64] {
                rows.push(("mesh", f64::from(sub)));
            }
        }
        "changes" => {
            for name in ["all", "here", "donor", "arm", "time", "stiffness", "load"] {
                for e in [-0.01, -0.001, -0.0001, 0.0001, 0.001, 0.01] {
                    rows.push((name, e));
                }
            }
            for width in [20, 21, 22, 23, 24, 25, 26, 27, 28] {
                rows.push(("width", f64::from(width)));
            }
        }
        "soft" => rows.push(("receiver", 0.)),
        _ => unreachable!(),
    }
    for (case, x) in rows {
        let mut m = mat(1. / 16.);
        let mut width = WIDTH;
        let mut rotor = start();
        match case {
            "mesh" => m.law.subdivisions = x as u32,
            "width" => width = x as usize,
            "time" => m.law.flight = 1. + x,
            "stiffness" => m.law.stiffness = 1. + x,
            "load" => m.load *= 1. + x,
            "all" => rotor.p += x,
            _ => {}
        }
        let mut w = twins::stack(m, Launch::Motion(rotor), width);
        let changed = match case {
            "donor" => Some(DEPTH - WIDTH),
            "arm" => Some(3),
            "here" => Some(0),
            _ => None,
        };
        if let Some(y) = changed {
            let i = w.bonds.index(y, 0);
            let mut value = w.motion()[i];
            value.p += x;
            w.replace(i, value);
        }
        let mut variants = vec![];
        for (draw, price, mass) in [
            (DRAW, PRICE, 4096.),
            (17. / 32., SECOND, 4096.),
            (0.5, PRICE, 4050.),
            (1. / 8., PRICE, 4096.),
        ] {
            let mut g = Glass {
                scale: 1. / mass,
                ..port::material(draw)
            };
            g.material.law.flight = m.law.flight;
            let mut add =
                |name: &'static str, x: f64, g| variants.push((name, x, Trial::new(g, price)));
            match table {
                "mesh" => {
                    add("source", x, g);
                    g.material.law.subdivisions = m.law.subdivisions;
                    add("both", x, g);
                    if x == 4. {
                        for n in [1, 2, 4, 8, 16, 32, 64] {
                            g.material.law.subdivisions = n;
                            add("receiver", f64::from(n), g);
                        }
                    }
                }
                "soft" => {
                    for e in [-0.1, -0.01, -0.001, -0.0001, 0., 0.0001, 0.001, 0.01, 0.1] {
                        let mut v = g;
                        v.scale *= 1. + e;
                        add("mass", e, v);
                        let mut v = g;
                        v.material.load = (draw * (1. + e)).min(1.);
                        add("draw", e, v);
                        let mut v = g;
                        v.material.law.stiffness *= 1. + e;
                        add("barrier", e, v);
                        let mut v = g;
                        v.imbalance = e;
                        add("split", e, v);
                    }
                    add(
                        "opposed",
                        1.,
                        Glass {
                            reverse_second: true,
                            ..g
                        },
                    );
                    add("single", 1., Glass { imbalance: 1., ..g });
                }
                _ => add(case, x, g),
            }
        }
        let initial = w.energy();
        let mut unused = 0.;
        let mut exits = 0.;
        let mut balance = 0.0f64;
        let mut pulses = 0;
        for t in 0..END {
            let feed = port::advance(&mut w);
            unused += feed.unused;
            for f in feed.pulses.iter().flatten() {
                exits += f.work;
                pulses += 1;
            }
            balance = balance.max((initial - unused - exits - w.energy()).abs());
            for (_, _, v) in &mut variants {
                v.visit(t, feed.pulses);
            }
        }
        assert!(balance < 2e-10);
        let last = w.energy();
        for (name, v, trial) in variants {
            println!("{name},{v},{width},{},{},{END},{},{pulses},{initial},{last},{unused},{exits},{balance},{}",m.law.subdivisions,trial.g.material.law.subdivisions,index(trial.unresolved),trial.report());
        }
    }
}

fn refine() {
    let mut results = vec![vec![]; 33 * 64];
    for n in [8, 16, 32] {
        let mut m = mat(1. / 16.);
        m.law.subdivisions = n;
        let mut w = twins::stack(m, Launch::twist(), WIDTH);
        let mut trials = vec![];
        for units in (3200..=4800).step_by(50) {
            for j in 1..=64 {
                let mut g = Glass {
                    scale: 1. / f64::from(units),
                    ..port::material(f64::from(j) / 64.)
                };
                g.material.law.subdivisions = n;
                trials.push(Trial::new(g, PRICE));
            }
        }
        for t in 0..END {
            let feed = port::advance(&mut w);
            for v in &mut trials {
                v.visit(t, feed.pulses);
            }
        }
        for (row, v) in results.iter_mut().zip(trials) {
            let (lo, hi, a, b) = v.interval();
            row.push((lo, hi, a, b, index(v.unresolved)));
        }
    }
    println!("inverse_scale,j,low8,high8,possible8,both8,fail8,low16,high16,possible16,both16,fail16,low32,high32,possible32,both32,fail32,low,high,common,both,margin");
    for (k, row) in results.iter().enumerate() {
        print!("{},{}", 3200 + k / 64 * 50, 1 + k % 64);
        let (mut lo, mut hi) = (0.0f64, f64::INFINITY);
        let (mut pass, mut both) = (true, true);
        for &(x, y, p, b, u) in row {
            print!(",{x},{y},{},{},{u}", u8::from(p), u8::from(b));
            lo = lo.max(x);
            hi = hi.min(y);
            pass &= p;
            both &= b;
        }
        println!(
            ",{lo},{hi},{},{},{}",
            u8::from(pass && lo < hi),
            u8::from(both && lo < hi),
            hi - lo
        );
    }
}

fn routes_mesh() {
    println!("sub,slots,local,lit,first_ring,first_advance,turn,stop,renewal,first,second,third,peak,work");
    for sub in [1, 2, 4, 8, 12, 16, 24, 32, 48, 64, 96] {
        let mut m = mat(1. / 64.);
        m.law.subdivisions = sub;
        let mut direct = ring(m);
        let mut absent = direct.clone();
        let mut other = World::uniform(Bonds::stack(Wiring::Advance), m, start());
        let mut drop = other.clone();
        let (mut early, mut late, mut change) = (None, None, None);
        let mut hits = vec![];
        for t in 0..100 {
            let r = direct.rays()[0];
            if !light(r, absent.rays()[0]) {
                early.get_or_insert(t);
            }
            if !light(other.rays()[0], drop.rays()[0]) {
                late.get_or_insert(t);
            }
            direct.inspect(false, |i, c| {
                if i == 0 {
                    hits.push(c)
                }
            });
            other.inspect(false, |i, c| {
                if i == 0 {
                    let p = hits[t];
                    if !light(p.rays, c.rays)
                        || !same(p.after, c.after)
                        || !light(p.out, c.out)
                        || p.flash() != c.flash()
                    {
                        change.get_or_insert(t);
                    }
                }
            });
            absent.drift();
            drop.drift();
            if t == 0 {
                absent.collect(0);
                drop.collect(0);
            }
        }
        let mut pulses = hits
            .iter()
            .enumerate()
            .skip(WIDTH)
            .filter(|(_, c)| c.paid > 0.)
            .map(|(i, _)| i);
        let end = episodes(m.law, &hits)[0].end;
        println!(
            "{sub},100,{},{},{},{},{},{},{},{},{},{},{},{}",
            index(change),
            hits.iter().filter(|c| c.rays != Light::DARK).count(),
            index(early),
            index(late),
            turn(m.law, &hits[..WIDTH], 0),
            index(end),
            turn(m.law, &hits[..VIEW], WIDTH),
            index(pulses.next()),
            index(pulses.next()),
            index(pulses.next()),
            peak(m.law, &hits[WIDTH..VIEW]),
            total(&hits[WIDTH..VIEW])
        );
    }
}

fn hold(table: &str) {
    let traces = table == "rebuild";
    if traces {
        println!("t,u,v,z,left_in,right_in,left_q,right_q,left_rate,right_rate,left_e,right_e,left_paid,right_paid,left_act,right_act,left_arc,right_arc");
    } else {
        println!("sub,source,rate,slots,unresolved,supply,unused,final,output,stored,absorbed,balance,{DETAILS}");
    }
    let cases = if traces {
        vec![(24, -2.)]
    } else {
        vec![
            (4, -2.),
            (8, -2.),
            (12, -2.),
            (16, -2.),
            (24, -2.),
            (32, -2.),
            (48, -2.),
            (64, -2.),
            (96, -2.),
            (24, -1.999),
            (24, -2.001),
        ]
    };
    for (n, p) in cases {
        let mut m = mat(1. / 16.);
        m.law.subdivisions = n;
        let mut w = twins::stack(m, Launch::Motion(Rotor { p, ..start() }), WIDTH);
        let g = port::second(n);
        let mut v = Trial::new(g, port::SECOND_PRICE);
        let mut unused = 0.;
        let mut balance = 0.0f64;
        let supply = w.energy();
        let label = if p != -2. {
            "shift"
        } else if [8, 16, 32].contains(&n) {
            "design"
        } else {
            "check"
        };
        for t in 0..160 {
            let feed = port::advance(&mut w);
            let Some(hits) = v.lab.try_visit(t, feed.pulses) else {
                panic!("unresolved check at {t}")
            };
            for (arm, hit) in v.arms.iter_mut().zip(hits) {
                arm.see(t, g, hit, v.price);
            }
            unused += feed.unused;
            let last = w.energy();
            balance = balance.max((last + unused + v.lab.supplied - supply).abs());
            assert!(balance < 2e-10);
            if traces {
                let [a, b] = hits;
                let [u, y, z, _] = feed.pulses.map(port::amplitude);
                let work = |h: Meeting| h.paid * g.scale;
                let action = |h: Meeting| {
                    port::strike(h.flash().map(|f| Flash { work: work(h), ..f }), v.price)
                };
                println!(
                    "{t},{u},{y},{z},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
                    a.rays.a,
                    b.rays.a,
                    a.after.q,
                    b.after.q,
                    a.after.p,
                    b.after.p,
                    g.material.law.energy(a.after),
                    g.material.law.energy(b.after),
                    work(a),
                    work(b),
                    action(a),
                    action(b),
                    a.arc / TAU,
                    b.arc / TAU
                );
            } else if [47, 97, 111, 112, 113, 114, 115, 116, 117, 127, 159].contains(&t) {
                println!(
                    "{n},{label},{p},{},-1,{supply},{unused},{last},{},{},{},{balance},{}",
                    t + 1,
                    v.lab.paid(),
                    v.lab.pending,
                    v.lab.lost,
                    v.report()
                );
            }
        }
    }
}

struct Intervention {
    cut: usize,
    control: &'static str,
    trial: Trial,
    before: Rotor,
    flying: f64,
    removed: f64,
    balance: f64,
}

/// Parallel counterfactuals receive the same live feed. The contacts are
/// below threshold throughout every cut, so no imposed phase change adds
/// to any episode. A pulse on the last bond is never exchanged.
fn location() {
    let mut m = mat(1. / 16.);
    m.law.subdivisions = 24;
    let mut w = twins::stack(m, Launch::twist(), WIDTH);
    let g = port::second(24);
    let mut cases = vec![];
    for cut in 3..=38 {
        for label in ["intact", "exchange", "phase", "rate", "clear"] {
            cases.push(Intervention {
                cut,
                control: label,
                trial: Trial::new(g, port::SECOND_PRICE),
                before: Rotor::default(),
                flying: 0.,
                removed: 0.,
                balance: 0.,
            });
        }
    }
    let mut unused = 0.;
    let initial = w.energy();
    println!("after,control,q,p,flying,removed,slots,supply,final,unused,absorbed,output,stored,balance,{DETAILS}");
    for t in 0..END {
        let feed = port::advance(&mut w);
        unused += feed.unused;
        let energy = w.energy();
        let mut reference = None;
        for c in &mut cases {
            let v = &mut c.trial;
            let hits = v.lab.visit(t, feed.pulses);
            let beams = hits.map(|h| h.rays);
            assert_eq!(beams, *reference.get_or_insert(beams));
            for (arm, h) in v.arms.iter_mut().zip(hits) {
                arm.see(t, g, h, v.price);
            }
            if t == c.cut {
                let [a, b] = hits.map(|h| h.after);
                assert!(a == invert(b) && g.material.law.energy(a) < g.material.law.stiffness);
                c.before = a;
                let pending = v.lab.pending;
                c.flying = pending - 2. * g.scale * g.material.law.energy(a);
                c.removed = v.lab.disturb(c.control);
                assert!((v.lab.pending + c.removed - pending).abs() < 1e-14);
            }
            c.balance = c.balance.max(
                (energy + unused + v.lab.lost + v.lab.paid() + v.lab.pending + c.removed - initial)
                    .abs(),
            );
            assert!(c.balance < 2e-10);
        }
    }
    let final_energy = w.energy();
    for Intervention {
        cut,
        control: label,
        trial: v,
        before: a,
        flying,
        removed,
        balance,
    } in cases
    {
        println!("{cut},{label},{},{},{flying},{removed},{END},{initial},{final_energy},{unused},{},{},{},{balance},{}",
          a.q,a.p,v.lab.lost,v.lab.paid(),v.lab.pending,v.report());
    }
}
