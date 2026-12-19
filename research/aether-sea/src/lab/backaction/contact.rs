//! A causal intervention on a single cell or on B's actual aperture.
//! The receiver is fixed at -pi/4. It never recenters on a global phase.
use super::*;

pub(super) fn cone() -> Result {
    println!("law,source,n,rate,lag,ticks,elapsed,distance,deposit,outside,density,light,q,p");
    for name in LAWS {
        let l = law(name)?;
        let n = l.cells;
        let start = Prep::new(l).start("+-")?;
        let receiver = 7 * n / 8;
        let distance = |i: usize, j: usize| i.abs_diff(j).min(n - i.abs_diff(j));
        for source in ["point", "eye"] {
            let mut a = start.sea.clone();
            let mut b = a.clone();
            let mut mask = mask(
                b.cells(),
                Action {
                    side: "b",
                    ..Action::both(0.25)
                },
                None,
            );
            if source == "point" {
                mask.fill(0.);
                mask[n / 8] = 0.25;
            }
            let taken = b.absorb(&mask)?;
            let cost = b.budget().stored;
            let changed: Vec<_> = (0..n).filter(|&j| taken[j] > 0.).collect();
            let dist: Vec<_> = (0..n)
                .map(|i| changed.iter().map(|&j| distance(i, j)).min().unwrap())
                .collect();
            for age in 0..=n / 4 + 12 {
                let mut outside = 0;
                for (i, (x, y)) in a.cells().iter().zip(b.cells()).enumerate() {
                    outside += usize::from(dist[i] > age && x != y);
                }
                if l.lag > 0 && outside != 0 {
                    return Err("the response outran the discrete domain of dependence");
                }
                let x = a.cells()[receiver];
                let y = b.cells()[receiver];
                println!("{name},{source},{n},{},{},{age},{:.12},{},{cost:.12},{outside},{:.12e},{:.12e},{:.12e},{:.12e}",
                    l.rate,l.lag,age as f64*l.dt(),dist[receiver],y.density()-x.density(),y.intensity()-x.intensity(),y.q-x.q,y.p-x.p);
                a.step(&[])?;
                b.step(&[])?;
            }
        }
    }
    Ok(())
}

const SIGNS: [&str; 4] = ["++", "+-", "-+", "--"];

// Raw differences use ALL cells, whether or not they still form a visible
// aperture. Integrate their absolute value before the two sides can cancel.
fn compare(group: &[Run], name: &str, action: Action, stop: bool, stage: &str) -> Result {
    let samples = group.iter().map(probe).collect::<Result<Vec<_>>>()?;
    let n = group[0].sea.cells().len();
    for (kind, weights) in [
        ("a", [1., 0., -1., 0.]),
        ("b", [1., -1., 0., 0.]),
        ("swap", [0., 1., -1., 0.]),
        ("mixed", [1., -1., -1., 1.]),
    ] {
        let contrast = |f: &dyn Fn(usize) -> f64| (0..4).map(|u| weights[u] * f(u)).sum::<f64>();
        let mut l1 = [0.; 4];
        let mut fixed = 0.;
        for i in 0..n {
            let delta = |f: fn(Cell) -> f64| contrast(&|u| f(group[u].sea.cells()[i]));
            let changes = [
                delta(Cell::density),
                delta(Cell::intensity),
                delta(|c| c.q),
                delta(|c| c.p),
            ];
            for (x, d) in l1.iter_mut().zip(changes) {
                *x += d.abs() / n as f64;
            }
            if i == 7 * n / 8 {
                fixed = changes[1];
            }
        }
        let band = |i: usize| contrast(&|u| samples[u][0][i]);
        let [a, e, q, p] = l1;
        println!("{name},{},{},{},{},{stage},{},{kind},{a:.12e},{e:.12e},{q:.12e},{p:.12e},{fixed:.12e},{:.12e},{:.12e},{:.12e}",
            if stop {"stop"}else{"free"},action.side,action.fraction,action.protocol.name(),time(group[0].frame),
            band(0),band(1),band(2));
    }
    Ok(())
}

pub(super) fn effects() -> Result {
    println!("law,branch,side,dose,action,stage,t,contrast,activity_l1,light_l1,q_l1,p_l1,light_at_a,paid_inner,paid_middle,paid_outer");
    for name in LAWS {
        let setup = Prep::new(law(name)?);
        let starts = SIGNS
            .map(|s| setup.start(s))
            .into_iter()
            .collect::<Result<Vec<_>>>()?;
        compare(&starts, name, Action::both(0.), false, "before")?;
        for stop in [false, true] {
            for act in [
                Action::both(0.),
                Action::both(0.25),
                Action::both(0.5),
                Action {
                    side: "a",
                    ..Action::both(0.25)
                },
                Action {
                    side: "b",
                    ..Action::both(0.25)
                },
                Action::repeat(0.5, Protocol::Train),
                Action::repeat(0.5, Protocol::Bright),
            ] {
                let mut group = starts.clone();
                let mut detectors = vec![Detector::default(); 4];
                for r in &mut group {
                    if stop {
                        r.stop();
                    }
                }
                for k in READ..=END {
                    for (r, d) in group.iter_mut().zip(&mut detectors) {
                        r.to(k)?;
                        d.act(r, act)?;
                    }
                    if [READ, 213, 240, 320, END].contains(&k) {
                        compare(&group, name, act, stop, "after")?;
                    }
                }
            }
        }
    }
    Ok(())
}
