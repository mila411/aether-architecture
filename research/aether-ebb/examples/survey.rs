use aether_ebb::{Field, Result};
use std::collections::BTreeMap;

fn trial(x: &[f64]) -> Result<(usize, usize, usize, usize)> {
    let mut u = Field::through(6., x)?;
    let energy = u.energy();
    let mean = u.momentum() / 6.;
    let mut spent = 0.;
    let (mut peak, mut stages) = (0, 0);
    loop {
        peak = peak.max(u.shocks());
        let f = u.flight()?;
        spent += (0..u.parts().len()).map(|i| f.capacity(i)).sum::<f64>();
        if let Some(v) = f.next()? {
            stages += 1;
            u = v;
        } else {
            break;
        }
    }
    if (spent + 3. * mean * mean - energy).abs() > 1e-8 {
        return Err("total loss");
    }
    Ok((peak, u.shocks(), u.parts().len(), stages))
}

pub fn shapes() {
    let mut counts = BTreeMap::new();
    for k in 0..3usize.pow(8) {
        let mut j = k;
        let x: [f64; 8] = std::array::from_fn(|_| {
            let a = (j % 3) as f64 - 1.;
            j /= 3;
            a
        });
        let key = match trial(&x) {
            Ok((p, t, n, s)) => ("resolved", p, t, n, s),
            Err(e) => (e, 0, 0, 0, 0),
        };
        let entry = counts.entry(key).or_insert((0, k));
        entry.0 += 1;
    }
    println!("status,peak,last,arcs,changes,cases,first");
    for ((status, p, t, n, s), (qty, k)) in counts {
        println!("{},{p},{t},{n},{s},{qty},{k}", status.replace(' ', "_"));
    }
}
