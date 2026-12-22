use super::*;
use aether_span::stretch::Axial;

fn flow(u: &mut Axial, scale: f64, inward: bool) {
    let centre = u.points.len() / 2;
    for (j, m) in u.points.iter_mut().enumerate() {
        let r = (j as f64 - centre as f64) / scale;
        let ramp = (r.abs() / 3.).min(1.);
        let edge = ((60. - r.abs()) / 16.).clamp(0., 1.);
        m.p = -3. * scale * ramp * edge * if inward { r.signum() } else { 1. };
    }
}

pub fn cross() {
    println!("root,dt,at,clear,mode,step,prior,site_a,site_b,low,work,pointwise,drift,start,d,w,old_d,old_w,truth,decision,x_a,x_b,x_l,x_r,foot_a,foot_b,bin_a,bin_b,book_a,book_b");
    for (root, sub) in [(8., 1), (8., 2), (8., 4), (16., 2)] {
        let s = holdout()[71].resample(root, 1. / (32 * sub) as f64);
        let mut z = s.paired(s, true, false, false);
        let energy = z.energy();
        let scale = root / 8.;
        let mut cuts = vec![];
        let mut books = [vec![], vec![]];
        let mut prev = None;
        let mut seq = 0;
        for step in 1..=s.steps {
            if [722, 704, 712, 726].map(|k| k * sub).contains(&(step - 1)) {
                cuts.push((step - 1, z.clear()));
            }
            let e = z.advance();
            if e.is_empty() {
                continue;
            }
            let [a, b] = e[..] else {
                panic!("mirror gates split")
            };
            for v in [a, b] {
                let m = v.contact.input;
                books[v.end].push(format!("{}~{}", mark(m.trace), mark(m.now)));
            }
            let r = islands(z.ruler());
            seq += 1;
            if seq == 4 {
                assert_eq!(r.count, 1);
                prev = Some((
                    step,
                    Shape {
                        distance: a.site.abs_diff(b.site) as f64 / root,
                        width: (r.right - r.left) / root,
                    },
                ))
            }
            if seq != 5 {
                continue;
            }
            assert_eq!(cuts.len(), 4);
            assert!(a.site != b.site && r.count == 1);
            let (prior, old) = prev.unwrap();
            let answer = a.contact.input.reply();
            // At zero axial sensitivity torsion is identical by construction.
            // Integrate it once. Each independent axial motion starts at rest.
            for (at, clear) in cuts {
                let mut pair = [false, true].map(|sense| {
                    let mut axis = Axial::from_line(z.ruler(), root * root, 0.);
                    flow(&mut axis, scale, sense);
                    axis
                });
                let pointwise = pair[0]
                    .points
                    .iter()
                    .zip(&pair[1].points)
                    .map(|(u, v)| 0.5 * (u.p * u.p - v.p * v.p).abs())
                    .fold(0., f64::max);
                for (axis, mode) in pair.iter_mut().zip(["parallel", "inward"]) {
                    let work = axis.energy();
                    let mut low = f64::INFINITY;
                    for _ in at..step {
                        low = low.min(axis.free_step(s.dt).expect("bond order"));
                    }
                    let drift = axis.energy() - work;
                    let [xa, xb, xl, xr] = [a.site as f64, b.site as f64, r.left, r.right]
                        .map(|i| (axis.place(i) - s.half as f64) / root);
                    let now = Shape {
                        distance: (xa - xb).abs(),
                        width: xr - xl,
                    };
                    let [l, h] = [a.site, b.site].map(|j| axis.local_ratio(j));
                    let [m, n] = [l, h].map(|v| (v * RESOLUTION).round());
                    let truth = flags(Some(old.changes(now)));
                    println!("{root},{},{at},{},{mode},{step},{prior},{},{},{low},{work},{pointwise},{drift},{energy},{},{},{truth},{answer},{xa},{xb},{xl},{xr},{l},{h},{m},{n},{},{}",s.dt,yes(clear),a.site,b.site,lengths(Some(now)),lengths(Some(old)),books[0].join("/"),books[1].join("/"))
                }
            }
            break;
        }
        assert_eq!(seq, 5);
    }
}

use aether_span::shared::{Impact, Instrument};

fn shape(z: &Instrument, x: &Axial, hits: &[Impact]) -> Option<Shape> {
    let [a, b] = hits else { return None };
    if a.end != 0 || b.end != 1 || a.site == b.site {
        return None;
    }
    for (v, eye) in hits.iter().zip(z.eyes()) {
        let g = islands(eye);
        if g.count != 1 || g.tied || g.at != v.site || g.peak >= 3. * std::f64::consts::PI {
            return None;
        }
    }
    let r = islands(z.ruler());
    r.shape(a.site, 8.)?;
    Some(Shape {
        distance: (x.place(a.site as f64) - x.place(b.site as f64)).abs() / 8.,
        width: (x.place(r.right) - x.place(r.left)) / 8.,
    })
}
fn log(books: &mut [Vec<String>; 2], e: &Impact) {
    let v = e.contact.input;
    books[e.end].push(format!("{}~{}", mark(v.trace), mark(v.now)));
}

pub fn reciprocal() {
    println!("sub,beta,mode,at,clear,prior,a_step,b_step,site_a,site_b,old_d,old_w,d,w,truth,decision_a,decision_b,foot_a,foot_b,bin_a,bin_b,book_a,book_b,start,work,low,high,heat,drift");
    for sub in [1, 2] {
        let s = holdout()[71].resample(8., 1. / (32 * sub) as f64);
        let at = 722 * sub;
        for beta in [0., 1. / 65536., 1. / 4096., 1. / 256., 1. / 16., 0.5, 1.] {
            let mut seed = s.paired(s, true, false, false);
            let mut axis = Axial::from_line(seed.ruler(), 64., beta);
            let start = seed.energy_on(&axis);
            let mut prev = None;
            let mut prior = 0;
            let mut books = [vec![], vec![]];
            for t in 1..=at {
                let e = seed.advance_on(&mut axis).unwrap();
                if !e.is_empty() {
                    for v in &e {
                        log(&mut books, v)
                    }
                    prev = shape(&seed, &axis, &e);
                    prior = t;
                }
            }
            for (mode, inward) in [("parallel", false), ("inward", true)] {
                let mut z = seed.clone();
                let mut x = axis.clone();
                let mut words = books.clone();
                let mut kick = axis.clone();
                flow(&mut kick, 1., inward);
                for (u, v) in x.points.iter_mut().zip(kick.points) {
                    if v.p != 0. {
                        u.p = v.p.signum() * (u.p * u.p + v.p * v.p).sqrt();
                    }
                }
                let work = x.energy() - axis.energy();
                let clear = yes(z.clear_on(&x));
                let mut steps = [0; 2];
                let mut sites = [-1; 2];
                let mut feet = [-1.; 2];
                let mut answers = ["??".to_owned(), "??".to_owned()];
                let mut current = None;
                let (mut low, mut high) = x.extrema();
                for t in at + 1..=s.steps {
                    let e = z.advance_on(&mut x).expect("maintain positive spacings");
                    let (lo, hi) = x.extrema();
                    low = low.min(lo);
                    high = high.max(hi);
                    if e.is_empty() {
                        continue;
                    }
                    if steps == [0; 2] {
                        current = shape(&z, &x, &e)
                    }
                    for v in &e {
                        let j = v.end;
                        if steps[j] != 0 {
                            continue;
                        }
                        steps[j] = t;
                        sites[j] = v.site as i32;
                        feet[j] = x.local_ratio(v.site);
                        answers[j] = v.contact.input.reply();
                        log(&mut words, v);
                    }
                    if !steps.contains(&0) {
                        break;
                    }
                }
                let truth = flags(prev.zip(current).map(|(a, b)| a.changes(b)));
                let bins = feet.map(|v| {
                    if v < 0. {
                        -1.
                    } else {
                        (RESOLUTION * v).round()
                    }
                });
                let heat = z.heat();
                let drift = z.energy_on(&x) + heat - start - work;
                println!("{sub},{beta},{mode},{at},{clear},{prior},{},{},{},{},{},{},{truth},{},{},{},{},{},{},{},{},{start},{work},{low},{high},{heat},{drift}",steps[0],steps[1],sites[0],sites[1],lengths(prev),lengths(current),answers[0],answers[1],feet[0],feet[1],bins[0],bins[1],words[0].join("/"),words[1].join("/"));
            }
        }
    }
}
