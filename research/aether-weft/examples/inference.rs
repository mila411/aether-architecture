use crate::{cells, list};
use aether_weft::{
    elastic::{
        perturbed, twin,
        Branch::{First, Second},
    },
    evidence::{Lab, EYES},
    string::{Echo, StringField},
};
use std::f64::consts::PI;
pub fn forever() {
    println!("eye,words,overlap,mimic,total,accuracy,compatible");
    let lab = Lab::new(4).unwrap();
    for eye in EYES {
        let s = lab.forever(eye).unwrap();
        println!(
            "{eye:?},{},{},{},{},{:.12},{:.12}",
            s.words,
            s.overlap,
            s.mimic,
            s.total,
            s.accuracy(),
            s.mimic as f64 / s.total as f64
        );
    }
}
pub fn graph() {
    let lab = Lab::new(4).unwrap();
    println!("id,cells,light,closed,fixed,population,field,point,magnitude,presence");
    let weights = EYES.map(|x| lab.constant(x).unwrap());
    for (i, s) in lab.frames().iter().enumerate() {
        println!(
            "{i},{},{},{},{},{},{},{},{},{}",
            cells(s),
            list(s.light()),
            lab.closed(i),
            u8::from(lab.row(i) == [(i, 16)]),
            weights[0][i],
            weights[1][i],
            weights[2][i],
            weights[3][i],
            weights[4][i]
        );
    }
}
pub fn incoming() {
    println!("source,destination,ways,closed");
    let lab = Lab::new(4).unwrap();
    for i in 0..lab.frames().len() {
        for &(j, n) in lab.row(i) {
            println!("{i},{j},{n},{}", u8::from(j == lab.closed(i)))
        }
    }
}
pub fn twins() {
    println!("eighths_pi,site,light,other,local_energy,other_energy,current,other_current,internal_speed,other_speed");
    for k in 0..=128 {
        let t = k as f64 * PI / 8.;
        for site in 0..8 {
            let x = site as f64 * PI / 4.;
            let f = twin(First, x, t).unwrap();
            let g = twin(Second, x, t).unwrap();
            assert_eq!(f.light(), g.light());
            println!(
                "{k},{site},{:.14},{:.14},{:.14},{:.14},{:.14},{:.14},{:.14},{:.14}",
                f.light(),
                g.light(),
                f.energy(),
                g.energy(),
                f.flux(),
                g.flux(),
                f.velocity[1],
                g.velocity[2]
            );
        }
    }
}
pub fn perturb() {
    println!("time,strength,light,other,difference,scaled");
    for i in 0..=32 {
        for e in [0., 0.25, 0.5] {
            let t = f64::from(i) / 32.;
            let f = perturbed(First, 0., t, e).unwrap();
            let s = perturbed(Second, 0., t, e).unwrap();
            let d = f.light() - s.light();
            let scale = if i == 0 || e == 0. {
                "na".to_owned()
            } else {
                format!("{:.14}", d / (e * t.powi(4)))
            };
            println!(
                "{t:.6},{e:.2},{:.14},{:.14},{d:.14e},{scale}",
                f.light(),
                s.light()
            );
        }
    }
}
pub fn echoes() {
    println!("half,sites,steps,unsigned,energy,preparations,compatible,denominator,accuracy");
    for m in [1, 2, 3, 4, 5, 6, 8, 12, 16, 24, 32, 40] {
        let n = 2 * m + 1;
        for t in 0..=n {
            for unsigned in [false, true] {
                let x = Echo::new(m, t, unsigned).unwrap();
                println!(
                    "{m},{n},{t},{},{:.3},{},{},{},{:.14}",
                    u8::from(unsigned),
                    n as f64 / 8.,
                    x.histories,
                    x.supported,
                    x.denominator,
                    x.accuracy()
                );
            }
        }
    }
}
pub fn echo_counts() {
    println!("sites,steps,distinct,preparations,p_supported,p_total,q_supported,q_total");
    for m in 1..=7 {
        let n = 2 * m + 1;
        let mut rows = vec![std::collections::BTreeMap::new(); n];
        for k in 0..1usize << n {
            let signs = (0..n)
                .map(|i| if k >> i & 1 == 1 { 1 } else { -1 })
                .collect::<Vec<_>>();
            let a = StringField::new(&signs).unwrap();
            let mut label = 0u64;
            for (i, row) in rows.iter_mut().enumerate() {
                label = label * 3 + (a.light(i + 1) + 1) as u64;
                *row.entry(label).or_insert(0usize) += 1;
            }
        }
        for (i, r) in rows.into_iter().enumerate() {
            let t = i + 1;
            let mut mass = 0u128;
            for (&label, p) in &r {
                let mut id = label;
                let mut q = 1u128;
                for _ in 0..t {
                    if id % 3 == 1 {
                        q *= 2
                    }
                    id /= 3;
                }
                assert!(q << n <= (*p as u128) << (2 * t));
                mass += q;
            }
            let z = Echo::new(m, t, false).unwrap();
            assert_eq!(mass * z.denominator, z.supported << (2 * t));
            println!(
                "{n},{t},{},{},{},{},{mass},{}",
                r.len(),
                1usize << n,
                r.values().sum::<usize>(),
                1usize << n,
                1u128 << (2 * t)
            );
        }
    }
}
