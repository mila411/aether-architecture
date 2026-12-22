use super::*;
use aether_span::stretch::*;
use std::f64::consts::PI;

fn expand(u: &mut Axial, rate: f64) -> f64 {
    let e = u.energy();
    let mid = u.points.len() / 2;
    for (i, m) in u.points.iter_mut().enumerate() {
        let j = i as f64 - mid as f64;
        let v = if j.abs() <= 100. {
            j
        } else {
            j.signum() * 0.5 * (300. - j.abs()).max(0.)
        };
        m.p += rate * v;
    }
    u.energy() - e
}
fn geometry(a: Islands, j: usize, x: &Axial) -> Option<Shape> {
    if a.count != 1 || a.peak >= 3. * PI {
        return None;
    }
    let lo = x.place(a.left);
    let hi = x.place(a.right);
    Some(Shape {
        distance: (x.place(j as f64) - (lo + hi) / 2.).abs() / 8.,
        width: (hi - lo) / 8.,
    })
}
/// Launch 71 with axial feedback from the first step. A localized
/// velocity gradient is a laboratory perturbation during the nominal gap.
pub fn run() {
    println!("coupling,flow,sub,status,blank,birth,step,site,work,low,high,scale,k_axial,coupling_energy,heat,drift,start,now,trace,decision,d,w,prior_d,prior_w,truth,native_d,native_w");
    for beta in [0., 1. / 65536., 1. / 256., 0.0625, 0.5, 1.] {
        for flow in [-0.5, -0.25, 0., 0.25, 0.5] {
            for sub in [1, 2] {
                let mut setup = holdout()[71];
                setup.dt /= sub as f64;
                let mut w = setup.world();
                let mut axial = Axial::new(&w, 64., beta);
                let mut prior = vec![];
                let mut before = None;
                let start = w.energy();
                let mut work = 0.;
                let (mut low, mut high) = (1_f64, 1_f64);
                let mut blank = false;
                let mut contact = 0;
                let mut written = false;
                for t in 1..=860 * sub {
                    if t == 704 * sub + 1 {
                        blank = w.pair.eye.peak() < PI && w.pair.rule.peak() < PI;
                        work = expand(&mut axial, flow * 32. / 76.);
                    }
                    let events = axial.advance(&mut w, &mut prior);
                    let (l, h) = axial.extrema();
                    low = low.min(l);
                    high = high.max(h);
                    let events = match events {
                        Ok(v) => v,
                        Err(bond) => {
                            println!("{beta},{flow},{sub},fold,{},{contact},{t},{bond},{work},{low},{high},-1,{},{},{},{},{start},_,_,??,-1,-1,{},??,-1,-1",yes(blank),axial.energy(),axial.correction(&w.pair),w.heat(),w.energy()+w.heat()+axial.energy()+axial.correction(&w.pair)-start-work,lengths(before));
                            written = true;
                            break;
                        }
                    };
                    for (j, c) in events {
                        contact += 1;
                        let rule = islands(&w.pair.rule);
                        let actual = geometry(rule, j, &axial);
                        let old = before;
                        before = actual;
                        if t <= 704 * sub {
                            continue;
                        }
                        let truth =
                            flags(old.zip(actual).map(|(p, v): (Shape, Shape)| p.changes(v)));
                        let native = rule.shape(j, 8.);
                        let e = axial.energy();
                        let coupling = axial.correction(&w.pair);
                        let drift = (w.energy() + w.heat() + e + coupling) - start - work;
                        println!("{beta},{flow},{sub},event,{},{contact},{t},{j},{work},{low},{high},{},{e},{coupling},{},{drift},{start},{},{},{},{},{},{truth},{}",yes(blank),1.+axial.strain(j),w.heat(),mark(c.input.now),mark(c.input.trace),c.input.reply(),lengths(actual),lengths(old),lengths(native));
                        written = true;
                    }
                    if written {
                        break;
                    }
                }
                if !written {
                    println!("{beta},{flow},{sub},silent,{},{contact},-1,-1,{work},{low},{high},-1,{},{},{},{},{start},_,_,??,-1,-1,{},??,-1,-1",yes(blank),axial.energy(),axial.correction(&w.pair),w.heat(),w.energy()+w.heat()+axial.energy()+axial.correction(&w.pair)-start-work,lengths(before))
                }
            }
        }
    }
}

fn packet(x: &mut Axial, j0: i32, rate: f64) -> f64 {
    let e = x.energy();
    let c = (x.points.len() / 2) as i32 + j0;
    for (i, m) in x.points.iter_mut().enumerate() {
        let j = i as i32 - c;
        if j.abs() < 10 {
            m.p += rate * (PI * j as f64 / 20.).cos().powi(2)
        }
    }
    x.energy() - e
}
/// Replay the same common preparation with a strain-sensitive probe.
/// Each case modifies only a world with both structures gone.
pub fn pressure() {
    println!("mode,offset,amount,beta,sub,step,site,work,low,high,local,old,new,bare,corrected,truth,d,w,old_d,old_w,est_d,est_w,paid,heat,drift,material");
    for beta in [0., 0.5] {
        for sub in [1, 2] {
            let mut setup = holdout()[71];
            setup.dt /= sub as f64;
            let mut seed = setup.world();
            let initial = seed.energy();
            let mut x = Axial::new(&seed, 64., beta);
            let mut last = None;
            let mut prior = vec![];
            let mut paid = 0.;
            for _ in 0..704 * sub {
                for (j, r) in x.with_strain(&mut seed, &mut prior).unwrap() {
                    paid += r.paid;
                    last = geometry(islands(&seed.pair.rule), j, &x)
                }
            }
            assert!(seed.pair.rule.peak() < PI && seed.pair.eye.peak() < PI);
            let mut cases = vec![];
            for amount in [-0.5, -0.25, 0., 0.25, 0.5] {
                cases.push(("flow", 0, amount));
            }
            for offset in [-30, -19, -10, 0, 10, 19, 30] {
                for amount in [-6., 6.] {
                    cases.push(("pulse", offset, amount))
                }
            }
            for (mode, offset, amount) in cases {
                let (mut w, mut a) = (seed.clone(), x.clone());
                let work = if mode == "flow" {
                    expand(&mut a, amount * 32. / 76.)
                } else {
                    packet(&mut a, offset, amount)
                };
                let (mut low, mut high) = (1_f64, 1_f64);
                for t in 704 * sub + 1..=860 * sub {
                    let hits = a.with_strain(&mut w, &mut prior).unwrap();
                    let (l, h) = a.extrema();
                    low = low.min(l);
                    high = high.max(h);
                    if let [(j, r)] = hits[..] {
                        let goal = geometry(islands(&w.pair.rule), j, &a);
                        let truth = flags(last.zip(goal).map(|(a, b)| a.changes(b)));
                        let drift = w.energy() + w.heat() + a.energy() + a.correction(&w.pair)
                            - initial
                            - work;
                        println!("{mode},{offset},{amount},{beta},{sub},{t},{j},{work},{low},{high},{},{},{},{},{},{truth},{},{},{},{},{},{drift},{}",a.local_ratio(j),mark(r.old.map(|z|z.0)),mark(r.new.map(|z|z.0)),flags(r.changes(false)),flags(r.changes(true)),lengths(goal),lengths(last),lengths(r.new.and_then(|z|z.shape(true))),paid+r.paid,w.heat(),flags(r.material_changes(beta)));
                        break;
                    }
                    assert!(hits.is_empty() && t < 860 * sub)
                }
            }
        }
    }
}
