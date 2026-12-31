#![forbid(unsafe_code)]
//! An existence test chosen after the two separate imitations.
//! Can one preparation match both the local trace and the delivered work?
#[path = "angles/mod.rs"]
mod angles;
mod common;
use aether_murmur::{
    lab::{dot, scale, sign, Blank, Draw},
    output::{Hardware, Machine},
    Chamber, Material, State, HAND, TIP,
};
use common::Run;
use std::fmt::Write;

fn add(x: &mut [f64], a: f64, y: &[f64]) {
    assert_eq!(x.len(), y.len());
    for (v, b) in x.iter_mut().zip(y) {
        *v += a * b;
    }
}
#[derive(Default)]
struct Basis(Vec<Vec<f64>>);
impl Basis {
    fn remove(&self, v: &mut [f64]) {
        for _ in 0..2 {
            for u in &self.0 {
                let d = dot(u, v);
                add(v, -d, u);
            }
        }
    }
    fn insert(&mut self, mut v: Vec<f64>) {
        self.remove(&mut v);
        // No decisions about near-dependent directions.
        assert!(dot(&v, &v) > 1e-6);
        scale(&mut v, 0.5);
        self.0.push(v);
    }
}
/// A short Krylov space at time 8. Take these directions back to release
/// and add the road. The middle four coordinates are already represented
/// to working precision. The direct, loaded replay tests the approximation.
fn constraints(w: &Chamber) -> Basis {
    let mut local = Basis::default();
    for i in [TIP, TIP + 1, HAND, HAND + 1] {
        local.insert(w.unit(i).values().to_vec());
    }
    for _ in 0..128 {
        let mut a = w.state(local.0.last().unwrap().clone()).unwrap();
        w.back(&mut a);
        local.insert(a.values().to_vec());
    }
    let mut first = Basis::default();
    for v in local.0 {
        let mut m = w.state(v).unwrap();
        for _ in 0..8 * w.rate() {
            w.back(&mut m);
        }
        first.insert(m.values().to_vec());
    }
    for i in w
        .visible()
        .filter(|i| i / 2 != HAND / 2 && i / 2 != TIP / 2)
    {
        first.insert(w.unit(i).values().to_vec());
    }
    first
}
/// Keep P x. Rotate the residual to make the entire new state orthogonal
/// to x at the same energy. The starting point is constructed, not sampled
/// from the unconditional law. The controller is discarded before release.
fn specimen(w: &Chamber, x: &State) -> State {
    let b = constraints(w);
    let mut r = x.values().to_vec();
    b.remove(&mut r);
    let l = dot(&r, &r);
    let c = 1. - l / (2. * x.energy());
    assert!((0.0..0.5).contains(&c));
    let a = c / (1. - c);
    let mut y = x.values().to_vec();
    add(&mut y, -1. - a, &r);
    let mut z = w.sample(Blank::Whole, 0, x.energy()).values().to_vec();
    b.remove(&mut z);
    let d = dot(&z, &r) / l;
    add(&mut z, -d, &r);
    scale(&mut z, (1. - a * a) * l / 2.);
    add(&mut y, 1., &z);
    assert!(y[w.visible()].iter().all(|v| v.abs() < 1e-11));
    y[w.visible()].fill(0.);
    let y = w.state(y).unwrap();
    assert!((x.energy() - y.energy()).abs() < 1e-11);
    let cosine = dot(x.values(), y.values()) / (2. * x.energy());
    assert!(cosine.abs() < 1e-11);
    println!(
        "{} directions, projected fraction {c:.12}, cosine {cosine:.3e}",
        b.0.len()
    );
    y
}

fn pair(
    w: &Chamber,
    x: State,
    y: State,
    label: &str,
    save: bool,
    results: &mut String,
    tape: &mut String,
) {
    let rate = w.rate();
    let e = x.energy();
    let mut machines = [x, y].map(|s| Machine::new(w, s, Hardware::default()).unwrap());
    let mut first = [[-1; 2]; 2];
    let mut diff = [-1; 3];
    let mut sign_date = -1;
    let mut err_10 = 0f64;
    let mut step_err = 0f64;
    let mut work_err = 0f64;
    let mut err = 0f64;
    for tick in 0..=rate * 128 {
        for (m, dates) in machines.iter_mut().zip(&mut first) {
            if tick > 0 {
                for (hit, t) in m.step().into_iter().zip(dates) {
                    if hit > 0. && *t < 0 {
                        *t = tick as i64;
                    }
                }
            }
            err = err.max((m.energy() - e).abs());
        }
        let [u, v] = machines.each_ref().map(|m| w.read(m.state()).samples());
        let [p, q] = machines.each_ref().map(|m| m.travel());
        let delta = u
            .into_iter()
            .zip(v)
            .map(|(a, b)| (a - b).abs())
            .fold(0., f64::max);
        let work = (p[0] - q[0]).abs().max((p[1] - q[1]).abs());
        if tick <= 18 * rate {
            step_err = step_err.max(delta);
            work_err = work_err.max(work);
            if tick <= 10 * rate {
                err_10 = err_10.max(delta);
            }
        }
        for (threshold, at) in [1e-9, 1e-6, 0.01].into_iter().zip(&mut diff) {
            if delta > threshold && *at < 0 {
                *at = tick as i64;
            }
        }
        if sign_date < 0 && [0, 2].into_iter().any(|i| sign(u[i], 1.) != sign(v[i], 1.)) {
            sign_date = tick as i64;
        }
        if save && (tick <= 32 * rate || tick % (rate / 4) == 0) {
            write!(tape, "{tick}").unwrap();
            for a in [u, v] {
                for t in a {
                    write!(tape, ",{t:.12}").unwrap();
                }
            }
            for t in p.into_iter().chain(q) {
                write!(tape, ",{t:.12}").unwrap();
            }
            writeln!(tape, ",{delta:.12e},{work:.12e}").unwrap();
        }
    }
    assert!(err < 1e-9);
    let [[n1, p1], [n2, p2]] = first;
    let [[a, b], [c, d]] = machines.each_ref().map(|m| m.travel());
    let [fine, mid, coarse] = diff;
    let clear = machines.iter().all(|m| m.clear() == [true, true]);
    writeln!(results,"{label},{rate},{err_10:.12e},{step_err:.12e},{work_err:.12e},{fine},{mid},{coarse},{sign_date},{n1},{p1},{n2},{p2},{a:.12},{b:.12},{c:.12},{d:.12},{clear},{err:.6e}").unwrap();
    if save {
        assert!(step_err < 1e-10 && work_err < 1e-10 && clear);
        assert_eq!(first, [[419, 500]; 2]);
        assert!(sign_date > 18 * 32);
    }
}

// Follow the same conditional examples as matches.csv. Stop selecting
// after the first 41 readings. Test actual output separately in each case.
fn sequences(w: &Chamber, x: &State, small: bool) -> String {
    let mut text=String::from("ensemble,seed,prefix,loaded_prefix,hit_minus,hit_plus,k_minus,k_plus,clear_minus,clear_plus,error\n");
    let mut rows = [HAND, HAND + 1, TIP, TIP + 1].map(|i| w.unit(i));
    let mut film = Vec::new();
    for i in 0..=10 * w.rate() {
        if i > 0 {
            for r in &mut rows {
                w.back(r);
            }
        }
        if i % (w.rate() / 4) == 0 {
            film.push([rows[0].clone(), rows[2].clone()]);
        }
    }
    let read =
        |a: &[State; 2], z: &State| a.each_ref().map(|r| sign(dot(z.values(), r.values()), 1.));
    let old: Vec<_> = film.iter().map(|r| read(r, x)).collect();
    for kind in [Blank::Whole, Blank::Seated, Blank::Bath] {
        let cone = angles::Pair::new(w, kind, &rows).unwrap();
        assert!(cone.joint(x.energy(), 1.) > 0.);
        for seed in 0..if small { 64 } else { 512 } {
            let z = cone.draw(w, &mut Draw::new(seed), x.energy(), 1.);
            let prefix = film
                .iter()
                .zip(&old)
                .take_while(|(r, mark)| read(r, &z) == **mark)
                .count();
            if prefix != 41 {
                continue;
            }
            let mut m = Machine::new(w, z, Hardware::default()).unwrap();
            let mut first = [-1; 2];
            let mut error = 0f64;
            let mut joint = 41;
            for tick in 0..=128 * w.rate() {
                if tick != 0 {
                    for (at, force) in first.iter_mut().zip(m.step()) {
                        if *at < 0 && force > 0. {
                            *at = tick as i64;
                        }
                    }
                }
                if tick % (w.rate() / 4) == 0 {
                    error = error.max((m.energy() - x.energy()).abs());
                    let j = tick / (w.rate() / 4);
                    let v = w.read(m.state());
                    if j < joint && old[j] != [sign(v.hand, 1.), sign(v.tip, 1.)] {
                        joint = j;
                    }
                }
            }
            assert!(error < 1e-9);
            let [a, b] = first;
            let [u, v] = m.travel();
            let [l, r] = m.clear();
            writeln!(
                text,
                "{kind:?},{seed},{prefix},{joint},{a},{b},{u:.12},{v:.12},{l},{r},{error:.6e}"
            )
            .unwrap();
        }
    }
    text
}

fn main() {
    let run = Run::start();
    let w = Chamber::new(Material::default(), 32, false).unwrap();
    let mut x = w.pair(1, 1);
    w.run(&mut x, 1024);
    w.rest(&mut x);
    let y = specimen(&w, &x);
    let mut states = String::from("site,s_written,p_written,s_constructed,p_constructed\n");
    for (i, (a, b)) in x
        .values()
        .chunks_exact(2)
        .zip(y.values().chunks_exact(2))
        .enumerate()
    {
        writeln!(
            states,
            "{i},{:.16e},{:.16e},{:.16e},{:.16e}",
            a[0], a[1], b[0], b[1]
        )
        .unwrap();
    }
    run.write("initial", states);
    let mut tests=String::from("test,rate,err_10,err_18,work_18,fine,mid,coarse,sign,minus,plus,other_minus,other_plus,k1_minus,k1_plus,k2_minus,k2_plus,clear,error\n");
    let mut tape=String::from("tick,hand,p_b,tip,p_tip,other_hand,other_b,other_tip,other_p,k_minus,k_plus,other_minus,other_plus,difference,work\n");
    for rate in [32, 64, 128, 256] {
        if run.small && rate != 32 {
            continue;
        }
        for swap in [false, true] {
            let u = Chamber::new(Material::default(), rate, swap).unwrap();
            pair(
                &u,
                x.clone(),
                y.clone(),
                if swap { "swapped" } else { "fixed" },
                !swap && rate == 32,
                &mut tests,
                &mut tape,
            );
        }
        if rate != 32 {
            let u = Chamber::new(Material::default(), rate, false).unwrap();
            let mut a = u.pair(1, 1);
            u.run(&mut a, 32 * rate);
            u.rest(&mut a);
            let b = specimen(&u, &a);
            pair(&u, a, b, "rebuilt", false, &mut tests, &mut tape);
        }
    }
    // Move along a great circle at fixed energy. Neither trajectory is
    // retuned to any later choice of time step or reader.
    for (name, radians) in [("near", 1e-6_f64), ("tilt", 1e-3), ("wide", 0.1)] {
        let v = x
            .values()
            .iter()
            .zip(y.values())
            .map(|(a, b)| radians.sin() * a + radians.cos() * b)
            .collect();
        pair(
            &w,
            x.clone(),
            w.state(v).unwrap(),
            name,
            false,
            &mut tests,
            &mut tape,
        );
    }
    run.write("precision", tests);
    run.write("double", tape);
    run.write("sequence", sequences(&w, &x, run.small));
}
