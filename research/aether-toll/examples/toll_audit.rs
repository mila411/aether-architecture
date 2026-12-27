#![forbid(unsafe_code)]
//! Independently integrate motion, contacts and the returning boundary.
//! Inputs and material settings are shared with the laboratory. Only the
//! comparison call below uses the main solver.
mod probes;
#[path = "probes/twins.rs"]
mod twins;
use aether_toll::{
    contact::Material,
    instrument::{alarm, cavity, prepare, repeat, Probe, WORDS, WRITE},
    lab::{run, Pulse},
    loopback::{End, Mount},
    Result,
};

#[derive(Clone, Copy, Default)]
struct Point {
    x: f64,
    v: f64,
}
impl Point {
    fn shift(self, a: Point, h: f64) -> Point {
        Point {
            x: self.x + a.x * h,
            v: self.v + a.v * h,
        }
    }
}
fn integrate(l: Material, input: f64, x: Point, h: f64) -> Point {
    let rate = |s: Point| Point {
        x: s.v,
        v: (input - l.preload - l.stiffness * s.x - (1. + l.side * l.side + l.drag) * s.v) / l.mass,
    };
    let k1 = rate(x);
    let k2 = rate(x.shift(k1, h / 2.));
    let k3 = rate(x.shift(k2, h / 2.));
    let k4 = rate(x.shift(k3, h));
    x.shift(k1, h / 6.)
        .shift(k2, h / 3.)
        .shift(k3, h / 3.)
        .shift(k4, h / 6.)
}

#[derive(Default)]
struct Report {
    times: Vec<f64>,
    die: f64,
    seat: f64,
    reflected: Vec<f64>,
    last: [f64; 2],
}
fn impact(l: Material, f: f64, mut x: Point, at: f64, dt: f64, log: &mut Report) -> Point {
    let mut done = 0.;
    for _ in 0..3 {
        let acceleration = f - l.preload - l.stiffness * x.x;
        if x.v == 0.
            && ((x.x == 0. && acceleration <= 0.) || (x.x == l.throw && acceleration >= 0.))
        {
            return x;
        }
        let h = dt - done;
        if h <= 0. {
            return x;
        }
        let end = integrate(l, f, x, h);
        let mut hi = h;
        if end.v * x.v < 0. {
            // Locate any extremum by integrating to trial times.
            let mut left = 0.;
            for _ in 0..42 {
                let mid = (left + hi) / 2.;
                if integrate(l, f, x, mid).v * x.v > 0. {
                    left = mid;
                } else {
                    hi = mid;
                }
            }
            let peak = integrate(l, f, x, hi);
            if peak.x > 0. && peak.x < l.throw {
                hi = h;
            }
        }
        let ex = integrate(l, f, x, hi);
        if ex.x > 0. && ex.x < l.throw {
            return end;
        }
        let at_die = ex.x >= l.throw;
        let beyond = |p: Point| if at_die { p.x >= l.throw } else { p.x <= 0. };
        let mut left = 0.;
        for _ in 0..45 {
            let mid = (left + hi) / 2.;
            if beyond(integrate(l, f, x, mid)) {
                hi = mid;
            } else {
                left = mid;
            }
        }
        done += hi;
        let struck = integrate(l, f, x, hi);
        let energy = 0.5 * l.mass * struck.v.powi(2);
        if at_die {
            assert!(struck.v > 0.);
            log.times.push(at + done);
            log.die += energy;
        } else {
            assert!(struck.v < 0.);
            log.seat += energy;
        }
        x = Point {
            x: if at_die { l.throw } else { 0. },
            v: 0.,
        };
    }
    panic!("unresolved impacts");
}

fn replay(m: Mount, drive: &[Pulse], until: usize, n: usize) -> Report {
    replay_from(m, drive, until, n, Point::default(), 8192)
}
fn replay_from(
    m: Mount,
    drive: &[Pulse],
    until: usize,
    n: usize,
    mut x: Point,
    rate: usize,
) -> Report {
    let l = m.law;
    let reflection = match m.end {
        End::Clamp => -1.,
        End::Load(d) => (1. - d) / (1. + d),
    };
    let delay = (2. * m.length * n as f64) as usize;
    let mut history = vec![0.; delay];
    let mut r = Report::default();
    let h = 1. / n as f64;
    let subdiv = (rate / n).max(1);
    let dh = h / subdiv as f64;
    let mut source = vec![0.; n * until];
    for p in drive {
        for v in &mut source[(p.at * n as f64) as usize..((p.at + p.duration) * n as f64) as usize]
        {
            *v += p.value;
        }
    }
    for (i, a) in source.into_iter().enumerate() {
        let c = history[i];
        let f = 2. * (a + l.side * c);
        let start = x.x;
        let skip = x.v == 0.
            && ((x.x == 0. && f <= l.preload)
                || (x.x == l.throw && f >= l.preload + l.stiffness * x.x));
        if !skip {
            for j in 0..subdiv {
                x = impact(l, f, x, i as f64 * h + j as f64 * dh, dh, &mut r);
            }
        }
        let u = (x.x - start) / h;
        r.reflected.push(u - a);
        history.push(reflection * (l.side * u - c));
    }
    r.last = [x.x, x.v];
    r
}

fn timing(x: &[f64], y: &[f64]) -> f64 {
    x.iter()
        .zip(y)
        .map(|(a, b)| (a - b).abs())
        .fold(0., f64::max)
}
fn compare(case: &str, m: Mount, drive: &[Pulse], until: usize) -> Result<()> {
    let fine = replay(m, drive, until, 8192);
    for n in [128, 256, 512, 1024, 2048, 4096] {
        let mut near = vec![];
        let t = run(m, n, until as f64, drive, |_, s| near.push(s.step.out[0]))?;
        let reference = replay(m, drive, until, n);
        let times: Vec<_> = t.strikes.iter().map(|s| s.time).collect();
        let e = timing(&times, &reference.times);
        let fine_e = timing(&times, &fine.times);
        let flux = near
            .iter()
            .zip(&reference.reflected)
            .map(|(x, y)| (x - y).powi(2))
            .sum::<f64>()
            / n as f64;
        let state = (t.body.x - reference.last[0])
            .abs()
            .max((t.body.v - reference.last[1]).abs());
        let kind = if times.len() == reference.times.len() && times.len() == fine.times.len() {
            "same"
        } else {
            "different"
        };
        println!("{case},{n},{},{},{},{kind},{e:.10e},{:.10e},{:.10e},{:.10e},{state:.10e},{fine_e:.10e},{:.10e},{:.10e}",
        times.len(),reference.times.len(),fine.times.len(),(t.book.die-reference.die).abs(),
        (t.book.seat-reference.seat).abs(),flux.sqrt(),(t.book.die-fine.die).abs(),t.book.spread);
    }
    Ok(())
}

fn weak() -> Result<()> {
    println!("history,n,prior,phase,speed,rk_speed,visible,rk_visible,blows,error,rk_edges");
    for w in WORDS {
        for n in [128, 256, 512, 1024, 2048, 4096, 8192] {
            for prior in [0, 4, 13, 32] {
                for phase in [0.375, 0.625] {
                    let mut lamps = prepare(w, WRITE)?.to_vec();
                    for j in 1..=prior {
                        lamps.push(Probe::new(0.375, 0.25, 1. / 32.).light(j));
                    }
                    let q = Probe::new(phase, 0.25, 1. / 32.);
                    lamps.push(q.light(prior + 1));
                    let cut = 4 * (prior + 1);
                    let r = replay(cavity(), &lamps, cut + 4, n);
                    let mut high = 0_f64;
                    let mut above = false;
                    let mut edges = 0;
                    for (j, &b) in r.reflected[cut * n..].iter().enumerate() {
                        let a = q.light(0).at(j as f64 / n as f64);
                        let speed = (a + b).abs();
                        high = high.max(speed);
                        let visible = speed > 1. / 1024.;
                        edges += usize::from(visible && !above);
                        above = visible;
                    }
                    let count = r.times.iter().filter(|&&x| x >= 4.).count();
                    if n <= 4096 {
                        let mut exact = 0_f64;
                        aether_toll::instrument::touch(n, w, prior, phase, |s| {
                            exact = exact.max((s.sent + s.back).abs());
                            Ok(())
                        })?;
                        println!(
                            "{w},{n},{prior},{phase},{exact:.12},{high:.12},{},{},{count},{:.6e},{edges}",
                            exact > 1. / 1024.,
                            high > 1. / 1024.,
                            (exact - high).abs()
                        );
                    } else {
                        println!(
                            "{w},{n},{prior},{phase},-,{high:.12},-,{},{count},-,{edges}",
                            high > 1. / 1024.
                        );
                    }
                }
            }
        }
    }
    Ok(())
}

fn main() -> Result<()> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    if args == ["twins"] {
        return twins::gather();
    }
    if args == ["weak"] {
        return weak();
    }
    if !args.is_empty() {
        return Err("usage: toll_audit [weak|twins]");
    }
    println!("case,n,exact,rk,fine,count,time_error,die_error,seat_error,light_error,state_error,fine_time,fine_die,spread");
    let start = Pulse::new(0., 0.25, 1.);
    for (name, end) in [
        ("repeat", repeat().end),
        ("dump", End::DUMP),
        ("reverse", End::Load(7.)),
    ] {
        compare(name, Mount { end, ..repeat() }, &[start], 16)?;
    }
    for (name, q) in [("absent", 0.), ("veto", -0.25), ("wrong", 0.25)] {
        compare(
            name,
            alarm(),
            &[Pulse::new(0., 0.25, 21. / 32.), Pulse::new(4., 0.25, q)],
            16,
        )?;
    }
    for word in WORDS {
        let [a, b] = prepare(word, WRITE)?;
        for (i, q) in probes::SELECTED.into_iter().enumerate() {
            compare(
                &format!("rule{i}_{word}"),
                cavity(),
                &[a, b, q.light(2)],
                16,
            )?;
        }
        for (i, phase) in probes::PHASES.into_iter().enumerate() {
            let p = Probe::fixed(phase);
            compare(
                &format!("twice{i}_{word}"),
                cavity(),
                &[a, b, p.light(2), p.light(3)],
                16,
            )?;
        }
    }
    let a = Probe::fixed(0.25).light(2);
    let b = Probe::fixed(21. / 32.).light(3);
    for (name, end) in [("empty_clamp", End::Clamp), ("empty_drain", End::DUMP)] {
        compare(name, Mount { end, ..cavity() }, &[a, b], 20)?;
    }
    // The two matched launches from the open experiment act through
    // their sum in the force law. Here the front flux is a single feed.
    for (name, total) in [("together", 0.4375), ("opposed", 0.1875)] {
        compare(
            name,
            Mount {
                law: Material::default(),
                length: 1.25,
                end: End::DUMP,
            },
            &[Pulse::new(1.25, 0.25, total)],
            4,
        )?;
    }
    Ok(())
}
