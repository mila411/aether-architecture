use aether_riffle::four::{Eye, Ratio, Refinement, Ring, A, DARK, MAX_STEPS, SCALE};
use aether_riffle::hand::{predecessors, Hand, Pool};
use aether_riffle::{Mixer, FOUR};

pub fn states() {
    let law = Ring::default();
    let draws = Mixer::new(FOUR).scatter(DARK);
    println!("field,a,b,c,d,optical,internal,weight,from_dark,successors");
    for (i, &s) in law.states().iter().enumerate() {
        let [a, b, c, d] = s.light();
        let [k, h, _] = s.energy();
        println!(
            "{s},{a},{b},{c},{d},{k},{h},{},{},{}",
            s.multiplicity(),
            draws.count(s),
            law.transitions(i).len()
        );
    }
}
pub fn edges() {
    let law = Ring::default();
    println!("source,target,assignments,ways");
    for (i, &s) in law.states().iter().enumerate() {
        let k = s.multiplicity();
        for &(j, w) in law.transitions(i) {
            let m = w * k;
            assert_eq!(m % SCALE as u32, 0);
            println!("{s},{},{},{}", law.states()[j], m / (SCALE as u32), k);
        }
    }
}
pub fn movie() {
    let law = Ring::default();
    println!("reader,steps,num,den,match_probability,uniform_error");
    for eye in Eye::ALL {
        for t in 0..=MAX_STEPS {
            let p = law.mimic(eye, t).unwrap();
            println!(
                "{eye:?},{t},{},{},{:.12e},{:.12e}",
                p.0,
                p.1,
                p.value(),
                p.value() / 2.
            );
        }
    }
}
pub fn wait() {
    let ring = Ring::default();
    let mut full = ring.at(DARK).unwrap();
    let mut missing = full.clone();
    println!("age,visit_num,visit_den,seen_num,seen_den,light_num,light_den,at_dark");
    for t in 0..=MAX_STEPS {
        let v = ring.probability(&full, |s| s == A);
        let no = missing.total();
        let seen = Ratio::new(no.1 - no.0, no.1);
        let k = ring.light_share(&full);
        println!(
            "{t},{},{},{},{},{},{},{}",
            v.0,
            v.1,
            seen.0,
            seen.1,
            k.0,
            k.1,
            ring.probability(&full, |s| s == DARK)
        );
        if t < MAX_STEPS {
            ring.advance(&mut full, |_| true).unwrap();
            ring.advance(&mut missing, |s| s != A).unwrap();
        }
    }
}
pub fn size() {
    println!("sites,copies,slots,log10_match,log10_cycle,first,stationary,uniform_bound");
    for n in [4, 6, 8, 16, 32] {
        for m in [1, 2, 3, 4, 8, 16, 32, 64, 128, 256, 512, 1024] {
            let v = Refinement::new(n, m).unwrap();
            println!(
                "{n},{m},{},{:.10},{:.10},{:.12e},{:.12e},{:.12e}",
                4 * m,
                v.log10_match,
                v.log10_cycle,
                v.first_share,
                v.stationary_share,
                v.uniform_bound
            );
        }
    }
}
pub fn ancestry() {
    println!("pairs,before,at_cut,recovered,same,weight,all_weight,all_states,optical");
    for b in 0..=5 {
        let d = Pool::DARK.background(b).unwrap();
        let next = d.step(Hand::Right).unwrap();
        let ancestors = predecessors(d).unwrap();
        let total: u128 = ancestors.iter().map(|(_, w)| w).sum();
        for (p, w) in &ancestors {
            println!(
                "{b},{p},{d},{next},{},{w},{total},{},{:.12}",
                u8::from(*p == next),
                ancestors.len(),
                next.optical()
            );
        }
    }
}
pub fn handed() {
    println!("preparation,hand,bind,age,population,a,b,c,optical,internal,product");
    for (name, start) in [
        ("repeat", Pool::RETURN),
        ("new", Pool::OTHER),
        ("opposite", Pool::OTHER.inverted()),
    ] {
        for hand in [Hand::Right, Hand::Left, Hand::Still] {
            for bind in [false, true] {
                let mut p = start;
                let mut stored = 0;
                for age in 0..=6 {
                    if bind {
                        let (s, paid) = p.bind();
                        p = s;
                        stored += paid.iter().filter(|b| **b).count();
                    }
                    let [x, y, z] = p.light();
                    let optical = p.optical();
                    let e = f64::from(p.counts().iter().sum::<u32>()) / 2.;
                    assert_eq!(e + stored as f64, 2.);
                    println!(
                        "{name},{hand:?},{},{age},{p},{x},{y},{z},{optical:.12},{:.12},{stored}",
                        u8::from(bind),
                        e - optical
                    );
                    p = p.step(hand).unwrap();
                }
            }
        }
    }
}
