//! Probability of ever excluding all closed explanations, even allowing
//! arbitrary skipped observations in the closed experiment. The fresh
//! experiment delivers every event of the stated transducer exactly once.
use aether_weft::{
    evidence::Lab,
    gaps::{Memory, Onset, Record},
};
use std::collections::BTreeMap;
type Product = (usize, Memory);

fn step(x: Product, j: usize, mode: &str, levels: &[i32]) -> Product {
    let (i, memory) = x;
    let mut edge = Onset::default();
    edge.sample(levels[i]).unwrap();
    let read = match mode {
        "all" => Some(levels[j]),
        "lit" => (levels[j] != 0).then_some(levels[j]),
        "marked" | "unmarked" => edge.sample(levels[j]).unwrap(),
        _ => unreachable!(),
    };
    let kind = if mode == "marked" {
        Record::Rise
    } else {
        Record::Level
    };
    (j, read.map_or(memory, |v| memory.hear(kind, v).unwrap()))
}
fn audit(mode: &str, lab: &Lab) {
    let levels: Vec<_> = lab.frames().iter().map(|x| x.light()[0]).collect();
    let mut states: Vec<Product> = (0..16).map(|i| (i, Memory::Empty)).collect();
    let mut ids: BTreeMap<_, _> = states.iter().enumerate().map(|(i, &x)| (x, i)).collect();
    // A row holds the number of immediate exclusions and the edges
    // to still compatible pairs. The terminal has probability one.
    let mut rows = Vec::new();
    while rows.len() < states.len() {
        let x = states[rows.len()];
        let mut hits = 0u64;
        let mut successors = Vec::new();
        for &(j, w) in lab.row(x.0) {
            let y = step(x, j, mode, &levels);
            if y.1 == Memory::Excluded {
                hits += u64::from(w);
            } else {
                let k = *ids.entry(y).or_insert_with(|| {
                    states.push(y);
                    states.len() - 1
                });
                successors.push((k, u64::from(w)));
            }
        }
        assert_eq!(hits + successors.iter().map(|v| v.1).sum::<u64>(), 16);
        rows.push((hits, successors));
    }

    // First find the states from which a finite witness exists.
    let mut can: Vec<_> = rows.iter().map(|r| r.0 > 0).collect();
    for _ in 0..states.len() {
        for (i, (_, next)) in rows.iter().enumerate() {
            can[i] |= next.iter().any(|&(j, _)| can[j]);
        }
    }
    let sum = |i: usize, q: &[u64], d: u64| {
        let (hits, next) = &rows[i];
        hits * d + next.iter().map(|&(j, w)| q[j] * w).sum::<u64>()
    };
    // Fixed-point arithmetic only suggests a certificate. Accept only
    // exact integer equations, including zero on every hopeless state.
    const ONE: u64 = 1 << 48;
    let mut est = vec![0; states.len()];
    for _ in 0..256 {
        est = (0..states.len()).map(|i| sum(i, &est, ONE) / 16).collect();
    }
    let (den, q) = (1..=4096u64)
        .find_map(|d| {
            let v: Vec<_> = est.iter().map(|&z| (z * d + ONE / 2) / ONE).collect();
            (0..v.len())
                .all(|i| v[i] <= d && (v[i] > 0) == can[i] && v[i] * 16 == sum(i, &v, d))
                .then_some((d, v))
        })
        .expect("missing exact hitting certificate");
    assert!(q[..16].iter().all(|&x| x == q[0]));
    for (i, (source, memory)) in states.iter().enumerate() {
        println!(
            "{mode},{source},{memory:?},{},{},{den},{:.12}",
            rows[i].0,
            q[i],
            q[i] as f64 / den as f64
        )
    }
}
pub fn records() {
    println!("supply,frame,memory,immediate,numerator,denominator,eventual");
    let lab = Lab::new(4).unwrap();
    for mode in ["all", "lit", "unmarked", "marked"] {
        audit(mode, &lab)
    }
}
