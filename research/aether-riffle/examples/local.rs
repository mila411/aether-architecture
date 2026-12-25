use aether_riffle::contact::Encounters;
use aether_riffle::shell::{Frame, A, DARK};
use std::collections::{BTreeMap, BTreeSet};

fn frames() -> Vec<Frame> {
    let mut v = vec![];
    for x in 0..=8 {
        for y in 0..=8 {
            for z in 0..=8 {
                if let Some(r) = 16u8.checked_sub(x + y + z) {
                    if let Ok(f) = Frame::new([x, y, z, r]) {
                        v.push(f)
                    }
                }
            }
        }
    }
    v
}
pub fn contacts() {
    println!("source,target,sector,ways,total,any_switch,first_switch");
    let material = Encounters::default();
    for s in frames() {
        for (t, m) in material.row(s) {
            let any = s.lit() != t.lit();
            let turn = s.lit()[0] != t.lit()[0];
            println!(
                "{s},{t},{},{m},{},{},{}",
                s.sector(),
                8 * s.weight(),
                u8::from(any),
                u8::from(turn)
            );
        }
    }
}

/// Lower bounds from a forward propagation truncated separately at every
/// edge. The discarded mass bounds the error on each event probability.
pub fn asynchronous() {
    let db = Encounters::default();
    let rows: BTreeMap<_, _> = frames().into_iter().map(|s| (s, db.row(s))).collect();
    const SCALE: u128 = 1 << 96;
    println!("start,contacts,reachable,unit,missing,at_dark,at_plus,at_minus,optical_288,p_plus,p_dark,share");
    for (name, seed) in [("dark", DARK), ("cold", A)] {
        let mut law = BTreeMap::from([(seed, SCALE)]);
        let mut active = BTreeSet::from([seed]);
        for age in 0..=128 {
            if age <= 12 || age % 8 == 0 {
                let k: u128 = law
                    .iter()
                    .map(|(s, v)| *v * u128::from(s.brightness()))
                    .sum();
                let get = |s| law.get(&s).copied().unwrap_or(0);
                let loss = SCALE - law.values().sum::<u128>();
                println!(
                    "{name},{age},{},{SCALE},{loss},{},{},{},{k},{:.14e},{:.14e},{:.14e}",
                    active.len(),
                    get(DARK),
                    get(A),
                    get(A.inverted()),
                    get(A) as f64 / SCALE as f64,
                    get(DARK) as f64 / SCALE as f64,
                    k as f64 / (288. * SCALE as f64)
                );
            }
            if age == 128 {
                break;
            }
            active = active
                .iter()
                .flat_map(|s| rows[s].keys().copied())
                .collect();
            let mut next = BTreeMap::new();
            for (s, p) in law {
                for (&t, &m) in &rows[&s] {
                    *next.entry(t).or_insert(0) += p * u128::from(m) / u128::from(8 * s.weight());
                }
            }
            law = next;
        }
    }
}
