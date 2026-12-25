use aether_riffle::four::{Ratio, Ring, DARK, MAX_STEPS};
use aether_riffle::retention::Incoming;
use aether_riffle::shell::{Frame, A};
use std::collections::BTreeMap;

fn variation<K>(views: BTreeMap<K, [u128; 2]>, den: u128) -> Ratio {
    let (mut a, mut b, mut total) = (0, 0, 0);
    for [x, y] in views.into_values() {
        a += x;
        b += y;
        total += x.abs_diff(y);
    }
    assert_eq!((a, b), (den, den));
    Ratio::new(total, 2 * den)
}
pub fn retention() {
    let a = Incoming::receive(A).unwrap();
    let b = Incoming::receive(A.inverted()).unwrap();
    println!("keep,total,view,correct_match,opposite_match,ways,tv_num,tv_den,accuracy,posterior_if_match");
    for (keep, total) in [
        (0, 1),
        (1, 10000),
        (1, 1000),
        (1, 100),
        (1, 20),
        (1, 10),
        (1, 4),
        (1, 2),
        (3, 4),
        (9, 10),
        (99, 100),
        (1, 1),
    ] {
        let x = a.redraw(keep, total).unwrap();
        let y = b.redraw(keep, total).unwrap();
        let yes = x[&A];
        let no = y.get(&A).copied().unwrap_or(0);
        let den = u128::from(14 * total).pow(4);
        for view in ["frame", "point", "unsigned", "match"] {
            let key = |s: Frame| match view {
                "frame" => s.light(),
                "point" => [s.light()[0], 0, 0, 0],
                "unsigned" => s.light().map(i8::abs),
                "match" => [i8::from(s == A), 0, 0, 0],
                _ => unreachable!(),
            };
            let mut joint = BTreeMap::new();
            for (k, map) in [&x, &y].into_iter().enumerate() {
                for (&s, &w) in map {
                    joint.entry(key(s)).or_insert([0; 2])[k] += w;
                }
            }
            let tv = variation(joint, den);
            println!(
                "{keep},{total},{view},{yes},{no},{den},{},{},{:.12},{:.12}",
                tv.0,
                tv.1,
                (1. + tv.value()) / 2.,
                yes as f64 / (yes + no) as f64
            );
        }
    }
}

/// An unconditioned stationary world is usually not at the common cut.
/// Compare a fixed-date sample from the dark start to this wider null.
pub fn delay() {
    let ring = Ring::default();
    let mut law = ring.at(DARK).unwrap();
    println!("age,view,tv_num,tv_den,accuracy");
    for t in 0..=MAX_STEPS {
        let w = law.denominator();
        let common = w * Ratio::new(w, 12870).1;
        for view in ["frame", "brightness", "point", "magnitude"] {
            let mut bins = BTreeMap::new();
            for (&s, &m) in ring.states().iter().zip(law.weights()) {
                let key = match view {
                    "frame" => s.light(),
                    "brightness" => [s.energy()[0] as i8, 0, 0, 0],
                    "point" => [s.0[0].sum(), 0, 0, 0],
                    "magnitude" => [s.0[0].sum().abs(), 0, 0, 0],
                    _ => unreachable!(),
                };
                let row = bins.entry(key).or_insert([0; 2]);
                row[0] += m * (common / w);
                row[1] += u128::from(s.multiplicity()) * (common / 12870);
            }
            let r = variation(bins, common);
            println!("{t},{view},{},{},{:.12}", r.0, r.1, (1. + r.value()) / 2.);
        }
        if t < MAX_STEPS {
            ring.advance(&mut law, |_| true).unwrap()
        }
    }
}

pub fn selection() {
    println!("length,policy,numerator,denominator,probability");
    // Probability under the mixed law of seeing a mirror-compatible
    // *whole* movie. A fixed start is one opportunity after D. A triggered
    // start includes the first A in the length and hides how long it took.
    for length in 1..=16u32 {
        for (label, draws) in [
            ("fixed", length.div_ceil(2)),
            ("triggered", (length - 1) / 2),
            ("selected", 0),
        ] {
            let p = Ratio::new(1, 1296u128.pow(draws));
            println!("{length},{label},{},{},{:.12e}", p.0, p.1, p.value());
        }
    }
}
