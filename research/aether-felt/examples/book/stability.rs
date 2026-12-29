use super::{pass, records::Book, setup, trial, write, Record, Trial};
use aether_felt::{
    bench::{Cut, Window, HORIZON},
    setups::{route, ROUTES},
    Layout,
};
use aether_harp::Sum;
use std::{fmt::Write, path::Path};

/// Compare simultaneous copies, with no interventions. Dry impulses
/// use the same monotone graph. Polarise loss terms before summing.
pub fn contrast(book: &mut Book, d: &str, q: usize, v: f64) {
    for name in ["both", "later", "opposite"] {
        let t = trial(d, name, q, v);
        let mut a = trial(d, "main", q, v).make().unwrap();
        let mut b = t.make().unwrap();
        let z = [
            [t.layout.primary[0].z, 0.],
            [t.layout.primary[1].z, t.layout.branch.z],
            [t.layout.branch.z, 0.],
        ];
        let initial = a.difference_energy(&b).unwrap();
        let mut losses = [Sum::default(); 3];
        let mut peak = 0f64;
        let mut gain = 0f64;
        let mut first = 0;
        let mut last = 0;
        let mut worst = 0f64;
        let mut before = initial;
        for j in 1..=t.rate() * HORIZON {
            let x = a.sites();
            let y = b.sites();
            let sa = a.step().unwrap();
            let sb = b.step().unwrap();
            let diff = |i| sa.incoming[i] - sb.incoming[i];
            let input = [[diff(0), 0.], [diff(1), diff(2)], [diff(3), 0.]];
            let after = a.sites();
            let other = b.sites();
            for i in 0..3 {
                for k in 0..2 {
                    let vel = after[i].v[k] - other[i].v[k];
                    let slip = input[i][k] - 0.5 * vel;
                    let accel = vel - (x[i].v[k] - y[i].v[k]);
                    let dry = (sa.contact[i].friction[k] - sb.contact[i].friction[k]) * vel;
                    assert!(dry >= -1e-28);
                    losses[0].add(z[i][k] * slip * slip / t.rate() as f64);
                    losses[1].add(dry);
                    losses[2].add(0.5 * t.layout.sites[i].mass[k] * accel * accel);
                }
            }
            if diff(2) != 0. && j <= t.layout.branch_ticks(t.rate()) {
                if first == 0 {
                    first = j
                }
                last = j
            }
            let dx = after[1].x[0] - other[1].x[0];
            peak = peak.max(dx.abs());
            if j % t.rate() == 0 {
                let now = a.difference_energy(&b).unwrap();
                let lost = losses.iter().map(|s| s.get()).sum::<f64>();
                gain = gain.max(now - before);
                worst = worst.max((now + lost - initial).abs());
                before = now;
                if a.fixed() && b.fixed() {
                    break;
                }
            }
        }
        let [slip, dry, num] = losses.map(Sum::get);
        let limit = (2. * initial / t.layout.sites[1].stiffness()).sqrt();
        let delta = |k| b.sites()[1].x[k] - a.sites()[1].x[k];
        assert!(peak <= limit && worst < 1e-20 && gain < 1e-20);
        writeln!(book.contrast,"{d},{name},{q},{first},{last},{:e},{:e},{peak:e},{initial:e},{before:e},{slip:e},{dry:e},{num:e},{gain:e},{worst:e},{limit:e}",delta(0),delta(1)).unwrap();
    }
}
fn line(out: &mut String, t: Trial, d: &str, key: &str, val: f64) {
    let attach = |a: Trial| {
        if d == "pair" || d == "hold" {
            a.tail(192, if d == "hold" { 16 } else { 24 }, 0.75)
        } else {
            a
        }
    };
    let r = t.run().unwrap();
    let compare = match d {
        "shed" => Window::new(t, &r)
            .ok()
            .map(|w| t.observe(|j| w.factor(Cut::Omit, j), |_, _, _| {}).unwrap()),
        "echo" => {
            let mut a = t;
            a.layout.tip.as_mut().unwrap().z = t.layout.branch.z;
            Some(a.run().unwrap())
        }
        _ => Some(attach(t).run().unwrap()),
    };
    let c = compare.unwrap_or_default();
    let blank =
        |r: &Record| r.fixed > 0 && r.marks[1].leave > 0 && r.end[1].x[0].abs() < super::MARK;
    let yes = match d {
        "hold" => blank(&r) && pass(&c, 1),
        "echo" => blank(&c) && pass(&r, 1),
        "shed" => blank(&r) && pass(&r, 2) && c.fixed > 0 && c.marks[2].start == 0,
        "pair" => r.fixed > 0 && r.marks[2].start == 0 && blank(&c) && pass(&c, 2),
        _ => unreachable!(),
    };
    writeln!(
        out,
        "{d},{},{key},{val:e},{:e},{:e},{},{},{},{},{},{:e},{:e},{},{},{},{},{}",
        t.q,
        r.end[1].x[0],
        r.end[2].x[0],
        r.marks[1].leave,
        r.marks[2].start,
        r.fixed,
        usize::from(compare.is_some()),
        c.marks[1].start,
        c.end[1].x[0],
        c.end[2].x[0],
        c.marks[1].leave,
        c.marks[2].start,
        c.fixed,
        usize::from(yes),
        r.marks[1].start
    )
    .unwrap();
}
fn variations(o: &mut String, d: &str, q: usize, v: f64) {
    let a = setup(d).unwrap();
    let mut emit = |key: &str, val: f64, x: Layout| line(o, Trial::new(x, q, v), d, key, val);
    emit("reference", 1., a);
    for path in ROUTES {
        let mut x = a;
        x.primary = route(path).unwrap();
        emit(path, 1., x)
    }
    for s in [20, 22] {
        let mut x = a;
        x.primary[1].units = s;
        emit("length", s as f64, x)
    }
    for factor in [0.95, 1.05] {
        for (i, site) in ["A", "B", "C"].into_iter().enumerate() {
            for (key, k) in [
                ("drag", 0),
                ("pad_drag", 1),
                ("spring", 0),
                ("link", 1),
                ("pad_mass", 1),
            ] {
                let mut x = a;
                let y = &mut x.sites[i];
                match key {
                    "drag" | "pad_drag" => y.drag[k] *= factor,
                    "spring" => y.spring[k] *= factor,
                    "link" => y.link *= factor,
                    _ => y.mass[k] *= factor,
                }
                emit(&format!("{site}_{key}"), factor, x)
            }
        }
    }
}
pub fn sweep(dir: &Path, v: f64) {
    let mut close=String::from("device,q,parameter,value,B,C,blank_B,first_C,fixed,control,first_B2,B2,C2,blank_B2,first_C2,fixed2,passes,first_B\n");
    let mut pulse = String::from(
        "device,q,gap,width,fraction,B,pad,C,peak_C,blank_B,first_C,fixed,energy,error\n",
    );
    for d in ["hold", "pair", "echo", "shed"] {
        for q in [4, 32] {
            variations(&mut close, d, q, v)
        }
    }
    for d in ["hold", "pair"] {
        let width = if d == "hold" { 16 } else { 24 };
        for q in [4, 32] {
            for gap in (168..=256).step_by(4).chain([288]) {
                for p in -8..=8 {
                    let frac = p as f64 / 8.;
                    if q > 4 && gap != 192 && !matches!(p, -6 | 6) {
                        continue;
                    }
                    let t = trial(d, "main", q, v).tail(gap, width, frac);
                    let r = t.run().unwrap();
                    writeln!(
                        pulse,
                        "{d},{q},{gap},{width},{frac},{:e},{:e},{:e},{:e},{},{},{},{:e},{:e}",
                        r.end[1].x[0],
                        r.end[1].x[1],
                        r.end[2].x[0],
                        r.marks[2].high,
                        r.marks[1].leave,
                        r.marks[2].start,
                        r.fixed,
                        r.initial - r.source,
                        r.residual
                    )
                    .unwrap();
                }
            }
        }
    }
    write(dir, "neighbours", close);
    write(dir, "pulse", pulse)
}
