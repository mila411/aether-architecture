//! Expected work without drawing a thermal direction.
//! Only propagate forward using physical positions. No adjoint.
use super::{
    near,
    replay::{amount, old, signal},
    visit, Rig,
};
use std::collections::BTreeMap;

fn port() {
    let w = Rig::new(0.);
    let mut kept = old(&w, &signal(&w, "like", 20.));
    kept[..24].fill(0.);
    let mut base = vec![
        signal(&w, "like", 20.),
        signal(&w, "opposite", 20.),
        signal(&w, "left", 20.),
        kept,
    ];
    for i in 20..24 {
        let mut z = vec![0.; w.dim()];
        z[i] = 1.;
        base.push(z);
    }
    let mut states = base.iter().map(|v| w.state(v)).collect::<Vec<_>>();
    let mut records = BTreeMap::new();
    for step in 0..=4096 {
        if step > 0 {
            for x in &mut states {
                w.step(x);
            }
        }
        if step % 32 == 0 && [0, 8, 10, 16, 32, 64, 96, 128].contains(&(step / 32)) {
            let e = states.iter().map(|x| amount(&x.uv())).collect::<Vec<_>>();
            let overlap = 2. * e[4..].iter().sum::<f64>();
            records.insert(step / 32, ([e[0], e[1], e[2], e[3]], overlap));
        }
    }
    let dim = w.dim() as f64;
    visit("population", |r| {
        if r.s("material") != "standard" {
            return;
        }
        let k = match r.s("case") {
            "opposite" => 1,
            "left" => 2,
            "buried" => 3,
            _ => 0,
        };
        let (a, b) = (r.u("start"), r.u("end"));
        let mean = |at: usize| {
            let (v, g) = records[&at];
            let extra = if r.s("case").starts_with("rest") {
                20. * (4. - g) / (dim - 4.)
            } else {
                0.
            };
            r.f("dose") / 20. * v[k] + extra
        };
        near(mean(b) - mean(a), r.f("prediction"));
        if r.f("sd_blank") > 0. {
            let h = records[&(b - a)].1;
            near(
                r.f("sd_blank"),
                2. * r.f("background") * ((4. - h) / (dim * (dim + 2.))).sqrt(),
            );
        }
    });
}
fn follower() {
    let mut best = (0., 0., 0);
    visit("tuning", |r| {
        let k = r.f("stiffness");
        let w = Rig::new(k);
        let mut x = w.state(&signal(&w, "like", 20.));
        let (mut sum, mut peak, mut tick, mut kinetic) = (0., 0., 0, 0.);
        for i in 1..=4096 {
            w.step(&mut x);
            if i >= 1024 {
                let f = x.follower(k);
                let v = amount(&f);
                sum += v;
                if v > peak {
                    peak = v;
                    tick = i;
                    kinetic = f[1] * f[1] * 0.5;
                }
            }
        }
        let mean = sum / 3073.;
        near(peak, r.f("peak"));
        near(kinetic, r.f("kinetic"));
        near(peak - kinetic, r.f("spring"));
        near(mean, r.f("mean"));
        assert_eq!(tick, r.u("tick"));
        near(x.rise, r.f("forward"));
        near(x.fall, r.f("reverse"));
        near(x.rise - x.fall, r.f("end"));
        if mean > best.0 {
            best = (mean, k, tick);
        }
    });
    assert_eq!((best.1, best.2), (0.5, 3142));
    let w = Rig::new(best.1);
    let mut predictions = BTreeMap::new();
    for case in ["like", "opposite", "left", "difference", "common", "buried"] {
        let mut z = signal(&w, if case == "buried" { "like" } else { case }, 20.);
        if case == "buried" {
            z = old(&w, &z);
            z[..26].fill(0.);
        }
        let mut x = w.state(&z);
        for i in 1..=4096 {
            w.step(&mut x);
            if i == 3142 || [256, 320, 512, 1024, 2048, 4096].contains(&i) {
                predictions.insert((case, i), amount(&x.follower(0.5)));
            }
        }
    }
    visit("selectivity", |r| {
        if r.s("rig") != "tuned" {
            return;
        }
        let tick = r.u("tick");
        let like = predictions[&("like", tick)];
        let expected = match r.s("case") {
            "blank" | "control40" => 0.,
            "both" => like,
            "medium" => like / 10.,
            "weak" => like / 1000.,
            a => predictions[&(a, tick)],
        };
        near(r.f("expected"), expected);
    });
}
pub fn check() {
    port();
    follower();
    println!(
        "Verified the cold tuning grid, standard means and blank spreads by forward propagation"
    );
}
