use super::date;
use aether_ebb::{
    mill,
    preparation::{pair, waves},
    Field,
};
use std::f64::consts::{PI, TAU};

/// Independent integral of the initial clipped energy in the mean frame.
pub fn clipped(u: &Field, g: f64) -> f64 {
    let c = g / 2.;
    let mean = u.momentum() / u.period();
    let primitive = |v: f64| v.signum() * (v.abs() - c).max(0.).powi(2) * (v.abs() + 2. * c) / 6.;
    u.parts()
        .iter()
        .map(|a| {
            let l = a.start - mean;
            let r = a.finish - mean;
            if l == r {
                a.width * 0.5 * (l * l - c * c).max(0.)
            } else {
                a.width * (primitive(r) - primitive(l)) / (r - l)
            }
        })
        .sum()
}

pub fn separation() {
    println!("gap,first,merge,peak,energy,clipped,on,off,work,heat");
    for d in (0..=48).map(|i| i as f64 / 8.).chain([4. / 3.]) {
        let u = pair(d).unwrap();
        let f = u.flight().unwrap();
        let t = f.duration().unwrap();
        let pair = f.next().unwrap().unwrap();
        let contact = if pair.shocks() == 1 {
            t
        } else {
            let flight = pair.flight().unwrap();
            assert_eq!(flight.next().unwrap().unwrap().shocks(), 1);
            t + flight.duration().unwrap()
        };
        let k = u.energy();
        let v = clipped(&u, 1.5);
        let y = mill(u, 1.5, |_| {}).unwrap();
        println!(
            "{d},{t},{contact},{},{k},{v},{},{},{},{}",
            y.peak,
            date(y.first),
            date(y.last),
            y.work,
            y.heat
        );
    }
}

fn prepare(n: usize, sign: f64, t: f64, shift: usize) -> (Field, Field, Field) {
    let (mut old, fresh) = waves(n, sign, t).unwrap();
    old.rotate_left(shift);
    let a = Field::through(TAU, &old).unwrap();
    let b = Field::through(TAU, &fresh).unwrap();
    let sum = old
        .iter()
        .zip(fresh)
        .map(|(x, y)| x + y)
        .collect::<Vec<_>>();
    (a, b, Field::through(TAU, &sum).unwrap())
}

pub fn spectrum() {
    println!("knots,profile,energy,clipped,fold,peak,on,off,work,heat");
    for n in [8, 16, 32, 64, 128, 256, 512] {
        let (old, new, minus) = prepare(n, -1., 0., 0);
        let plus = prepare(n, 1., 0., 0).2;
        for (name, u) in [
            ("second", old),
            ("first", new),
            ("minus", minus),
            ("plus", plus),
        ] {
            let k = u.energy();
            let v = clipped(&u, 3.25);
            let f = u.flight().unwrap().duration().unwrap();
            let y = mill(u, 3.25, |_| {}).unwrap();
            println!(
                "{n},{name},{k},{v},{f},{},{},{},{},{}",
                y.peak,
                date(y.first),
                date(y.last),
                y.work,
                y.heat
            );
        }
    }
}
pub fn smooth() {
    // Direct integration by parts on the symmetric branch. The other
    // sign has a separate exclusion bound, not a fitted zero.
    let v = |x: f64| x.sin() + (2. * x).sin();
    let h = |x: f64| x - (2. * x).sin() / 4. - (4. * x).sin() / 8. + x.sin() - (3. * x).sin() / 3.;
    let peak = ((33f64.sqrt() - 1.) / 8.).acos();
    let q = 13. / 8.;
    let solve = |mut a: f64, mut b: f64, up: bool| {
        for _ in 0..60 {
            let x = (a + b) / 2.;
            if (v(x) < q) == up {
                a = x;
            } else {
                b = x;
            }
        }
        (a + b) / 2.
    };
    let a = solve(0., peak, true);
    let b = solve(peak, PI / 2., false);
    println!("stress,peak_angle,peak,left,right,on,off,work,energy");
    println!(
        "{},{peak},{},{a},{b},{},{},{},{}",
        2. * q,
        2. * v(peak),
        a / q,
        b / q,
        h(b) - h(a) - (b - a) * q * q,
        PI
    );
}
pub fn memory() {
    println!("age,sign,old,fresh,cross,energy,peak,on,off,work,heat");
    for k in 0..50 {
        let t = k as f64 / 100.;
        for sign in [-1., 1.] {
            let (a, b, u) = prepare(256, sign, t, 0);
            let (x, y, z) = (a.energy(), b.energy(), u.energy());
            let r = mill(u, 3.25, |_| {}).unwrap();
            println!(
                "{t},{sign},{x},{y},{},{z},{},{},{},{},{}",
                z - x - y,
                r.peak,
                date(r.first),
                date(r.last),
                r.work,
                r.heat
            );
        }
    }
}
fn terminal(mut u: Field) -> String {
    let mut date = 0.;
    loop {
        let result = u.flight().and_then(|f| {
            let next = f.next()?;
            if next.is_some() {
                date += f.duration().unwrap();
            }
            Ok(next)
        });
        match result {
            Ok(Some(v)) => u = v,
            Ok(None) => return format!("resolved,{date},{}", u.shocks()),
            Err(e) => return format!("{},na,na", e.replace(' ', "_")),
        }
    }
}
pub fn phase() {
    println!("shift,turns,energy,clipped,peak,on,off,work,heat,tail_heat,full,last_change,shocks");
    for k in 0..=64 {
        let u = prepare(128, -1., 0., k).2;
        let full = terminal(u.clone());
        let (v, initial) = (clipped(&u, 3.25), u.energy());
        let y = mill(u, 3.25, |_| {}).unwrap();
        println!(
            "{k},{},{initial},{v},{},{},{},{},{},{},{full}",
            k as f64 / 64.,
            y.peak,
            date(y.first),
            date(y.last),
            y.work,
            y.heat,
            y.tail_heat
        );
    }
}
pub fn stress() {
    println!("stress,minus_work,plus_work,minus_clipped,plus_clipped");
    let a = prepare(128, -1., 0., 0).2;
    let b = prepare(128, 1., 0., 0).2;
    for k in 1..=64 {
        let g = k as f64 / 16.;
        let x = mill(a.clone(), g, |_| {}).unwrap();
        let y = mill(b.clone(), g, |_| {}).unwrap();
        println!(
            "{g},{},{},{},{}",
            x.work,
            y.work,
            clipped(&a, g),
            clipped(&b, g)
        );
    }
}

/// Compare adding rounded components and rounding each component to
/// a common unit *before* adding. This instrument has the launch.
pub fn corners() {
    println!("shift,bits,mean,corner,offset,observed,predicted,peak,work,shocks");
    for k in 0..64 {
        for bits in [0, 26] {
            let (mut a, b) = waves(128, -1., 0.).unwrap();
            a.rotate_left(k);
            let scale = 2f64.powi(bits);
            let convert = |v: f64| {
                if bits == 0 {
                    v
                } else {
                    (v * scale).round() / scale
                }
            };
            let v = a
                .into_iter()
                .zip(b)
                .map(|(x, y)| convert(x) + convert(y))
                .collect::<Vec<_>>();
            let input = Field::through(TAU, &v).unwrap();
            let y = mill(input.clone(), 3.25, |_| {}).unwrap();
            // All 128 samples lift exactly to this independent ruler.
            let integer = |x: f64| {
                let a = x * 2f64.powi(64);
                assert_eq!(a, a as i128 as f64);
                a as i128
            };
            let total = v.iter().map(|&x| integer(x)).sum::<i128>();
            let mean = total as f64 / 2f64.powi(71);
            let mut u = input;
            let mut date = 0.;
            let mut info = String::from("na,na,na,na");
            loop {
                let f = u.flight().unwrap();
                if u.parts().len() == 2
                    && u.shocks() == 1
                    && u.parts().iter().all(|p| p.slope() > 0.)
                {
                    let right = usize::from(f.fluxes()[0].jump() > 0.);
                    let c = u.parts()[right].start;
                    let diff = (total - 128 * integer(c)) as f64 / 2f64.powi(71);
                    if diff == 0. {
                        assert!(f.duration().is_none());
                        info = format!("{c},0,none,none");
                    } else {
                        // Check an initial slope at the untouched knot
                        // in the launch against the final forward date.
                        let slopes = (0..128)
                            .filter(|&i| v[i] == c)
                            .map(|i| {
                                let (a, b) = if diff > 0. {
                                    (i, (i + 1) % 128)
                                } else {
                                    ((i + 127) % 128, i)
                                };
                                (v[b] - v[a]) * 128. / TAU
                            })
                            .filter(|m| *m > 0.)
                            .collect::<Vec<_>>();
                        let expected = PI / diff.abs() - 1. / slopes[0];
                        let observed = date + f.duration().unwrap();
                        assert!(slopes
                            .iter()
                            .all(|s| ((PI / diff.abs() - 1. / s) / expected - 1.).abs() < 1e-8));
                        assert!((observed / expected - 1.).abs() < 1e-8);
                        info = format!("{c},{diff},{observed},{expected}");
                    }
                }
                let Some(next) = f.next().unwrap() else { break };
                date += f.duration().unwrap();
                u = next;
            }
            println!(
                "{k},{bits},{mean},{info},{},{},{}",
                y.peak,
                y.work,
                u.shocks()
            );
        }
    }
}

pub fn stamps() {
    println!("launch,stress,price,energy,peak,turns,work,strokes,first,last,paid,released,heat");
    let edge = 35f64 / 512.;
    let cases = (84..=98)
        .map(|k| (k as f64 / 16., 1. / 16.))
        .chain([edge.next_down(), edge, edge.next_up(), 0.01, 0.125].map(|p| (5.75, p)));
    for (g, p) in cases {
        for (name, flip) in [("a", false), ("b", true)] {
            let u = aether_ebb::preparation::reordered(flip).unwrap();
            let mut sections = 0;
            let y = mill(u.clone(), g, |_| sections += 1).unwrap();
            let mut events = vec![];
            let z = aether_ebb::press(u.clone(), g, p, |t| {
                events.push(t);
                Ok(())
            })
            .unwrap();
            println!(
                "{name},{g},{p},{},{},{sections},{},{},{},{},{},{},{}",
                u.energy(),
                y.peak,
                y.work,
                z.strokes,
                date(events.first().copied()),
                date(events.last().copied()),
                z.work,
                z.released,
                z.heat
            );
        }
    }
}
