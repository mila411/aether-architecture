use super::*;

pub fn controls() {
    let mut setups = vec![];
    for id in [3, 71] {
        let s = holdout()[id];
        let mut mirror = s;
        mirror.eye.bias *= -1.;
        mirror.skew *= -1.;
        setups.extend([
            s,
            mirror,
            s.resample(8., 1. / 64.),
            s.resample(4., 1. / 16.),
            s.resample(16., 1. / 64.),
            Setup { offset: 0.5, ..s },
            Setup { rho: 0.01, ..s },
            Setup { rho: 0.1, ..s },
            Setup { split: 0.001, ..s },
            Setup { split: 0.01, ..s },
            Setup { split: 0.1, ..s },
            Setup { angle: 0., ..s },
            Setup { angle: 0.5, ..s },
            Setup { half: 528, ..s },
        ]);
    }
    batch(setups, true)
}

/// Interventions during a measured absence. Turn off no spring. The
/// quantities changed at this one instant continue to evolve normally.
pub fn erase() {
    println!("id,blank,margin,action,reference_energy,removed,record,peak,steps,hits,first,site,now,trace,decision,d,w,truth,scatter,heat,drift");
    for (id, at) in [(3, 500), (71, 704)] {
        let s = holdout()[id];
        let mut a = s.world();
        let mut old = vec![];
        let mut prior = None;
        for _ in 0..at {
            for (j, _) in a.advance(&mut old) {
                prior = islands(&a.pair.rule).shape(j, s.root)
            }
        }
        let margin = a.pair.margin();
        assert!(margin > 0.);
        let start = a.energy();
        for action in [
            "keep", "erase", "invert", "permute", "body", "reader", "both",
        ] {
            let mut x = a.clone();
            let r = x.record.as_mut().unwrap();
            match action {
                "keep" => {}
                "erase" => {
                    r.erase();
                }
                "invert" => {
                    for v in &mut r.modes[1].sites {
                        v.q *= -1.;
                        v.p *= -1.;
                    }
                }
                "permute" => r.modes.swap(2, 3),
                "body" => x.pair.rule.sites.fill(Motion::default()),
                "reader" => x.pair.eye.sites.fill(Motion::default()),
                "both" => {
                    x.pair.eye.sites.fill(Motion::default());
                    x.pair.rule.sites.fill(Motion::default())
                }
                _ => unreachable!(),
            }
            let record = r.energy();
            let removed = start - x.energy();
            let mut peak = 0_f64;
            let mut hits = 0;
            let mut row = String::from("-1,-1,_,_,??,-1,-1,??,0");
            for step in at + 1..=s.steps {
                let events = x.advance(&mut old);
                peak = peak.max(x.pair.eye.peak());
                for (j, c) in events {
                    if hits == 0 {
                        let target = islands(&x.pair.rule).shape(j, s.root);
                        let truth = flags(prior.zip(target).map(|(b, v)| b.changes(v)));
                        row = format!(
                            "{step},{j},{},{},{},{},{truth},{}",
                            mark(c.input.now),
                            mark(c.input.trace),
                            c.input.reply(),
                            lengths(target),
                            c.echo.scatter
                        );
                    }
                    hits += 1;
                }
            }
            let heat = x.heat() - a.heat();
            let residual = x.energy() + heat + removed - start;
            println!("{id},{at},{margin},{action},{start},{removed},{record},{peak},{},{hits},{row},{heat},{residual}",s.steps-at)
        }
    }
}
