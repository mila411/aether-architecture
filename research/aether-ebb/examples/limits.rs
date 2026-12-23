use super::date;
use aether_ebb::{mill, rough, Arc, Cascade, Field, Result};

fn label(p: Cascade) -> &'static str {
    match p {
        Cascade::Slow => "slow",
        Cascade::Together => "together",
        Cascade::Before => "before",
        Cascade::After => "after",
    }
}
fn dates(mut u: Field) -> Result<(usize, f64, f64, usize, usize)> {
    let mut first = None;
    let mut t = 0.;
    let mut events = 0;
    let mut peak = 0;
    loop {
        let f = u.flight()?;
        let Some(v) = f.next()? else { break };
        t += f.duration().unwrap();
        peak = peak.max(v.shocks());
        if v.shocks() > 0 {
            first.get_or_insert(t);
        }
        events += 1;
        u = v;
    }
    Ok((events, first.unwrap(), t, peak, u.shocks()))
}

pub fn scales() {
    println!("profile,levels,energy,omitted,status,changes,first,last,shocks,work");
    for p in Cascade::ALL {
        for n in 1..=52 {
            let u = p.truncate(n).unwrap();
            let k = u.energy();
            let tail = p.remainder(2f64.powi(-(n as i32)));
            let prefix = format!("{},{n},{k:.15e},{tail:.15e}", label(p));
            match dates(u.clone())
                .and_then(|(m, a, b, _, j)| Ok((m, a, b, j, mill(u, 1. / 32., |_| {})?.work)))
            {
                Ok((m, a, b, j, w)) => println!("{prefix},resolved,{m},{a},{b},{j},{w:.15e}"),
                Err(e) => println!("{prefix},{},na,na,na,na,na", e.replace(' ', "_")),
            }
        }
    }
}
pub fn tails() {
    println!("profile,stress,first,last,work,heat,peak,finite_first,finite_last,finite_work,unresolved_energy");
    for p in Cascade::ALL {
        for k in 0..=18 {
            let g = 2f64.powi(-k);
            let a = p.response(g).unwrap();
            let b = mill(p.truncate(24).unwrap(), g, |_| {}).unwrap();
            println!(
                "{},{g},{},{},{:.15e},{:.15e},{},{},{},{:.15e},{:.15e}",
                label(p),
                date(a.first),
                date(a.last),
                a.work,
                a.heat,
                a.peak,
                date(b.first),
                date(b.last),
                b.work,
                p.remainder(2f64.powi(-24))
            );
        }
    }
}

// Change the relative velocities of the seams by adding one broad
// continuous triangular motion. Split at its kink when necessary.
fn tilt(u: Field, b: f64) -> Field {
    let mut v = vec![];
    let mut x = 0.;
    let add = |y: f64| b * (y.min(1. - y) - 0.25);
    for a in u.parts() {
        let end = x + a.width;
        let mid = 0.5;
        let l = a.start + add(x);
        let r = a.finish + add(end);
        if x < mid && mid < end {
            let c = a.start + (mid - x) * a.slope() + add(mid);
            v.push(Arc {
                width: mid - x,
                start: l,
                finish: c,
            });
            v.push(Arc {
                width: end - mid,
                start: c,
                finish: r,
            });
        } else {
            v.push(Arc {
                width: a.width,
                start: l,
                finish: r,
            });
        }
        x = end;
    }
    assert_eq!(x, 1.);
    Field::new(v).unwrap()
}
pub fn fray() {
    println!("profile,levels,tilt,energy,status,first,peak,final,work");
    for p in Cascade::ALL {
        for n in [4, 8, 12] {
            for b in [
                -0.125,
                -1. / 256.,
                -1. / 65536.,
                0.,
                1. / 65536.,
                1. / 256.,
                0.125,
            ] {
                let u = tilt(p.truncate(n).unwrap(), b);
                let key = format!("{},{n},{b},{:.15e}", label(p), u.energy());
                match dates(u.clone())
                    .and_then(|(_, t, _, k, j)| Ok((t, k, j, mill(u, 1. / 32., |_| {})?.work)))
                {
                    Ok((t, k, j, w)) => println!("{key},resolved,{t},{k},{j},{w:.15e}"),
                    Err(e) => println!("{key},{},na,na,na,na", e.replace(' ', "_")),
                }
            }
        }
    }
}
pub fn exposure() {
    println!("time,active,power,work,ratio");
    for k in 0..=40 {
        for i in [7, 8, 9, 10, 11, 12, 13, 16] {
            let t = 2f64.powi(-k) * i as f64 / 32.;
            let y = rough::exposure(t).unwrap();
            println!(
                "{t},{},{:.15e},{:.15e},{:.15e}",
                y.open,
                y.power,
                y.work,
                y.work / t
            );
        }
    }
}
pub fn strokes() {
    println!("price,count,first,last,spent,unspent");
    for p in [
        0.1,
        0.05,
        1. / 24.,
        0.04,
        0.03,
        0.02,
        0.015,
        0.01,
        0.005,
        0.001,
        0.0001,
        0.00001,
    ] {
        let v = rough::strokes(p).unwrap();
        let spent = v.len() as f64 * p;
        println!(
            "{p},{},{},{},{spent},{}",
            v.len(),
            date(v.first().copied()),
            date(v.last().copied()),
            1. / 12. - spent
        );
    }
}
