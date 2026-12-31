#![forbid(unsafe_code)]
//! Resolve local forces at the hand and separate contributors to a
//! future extension. The lab can take an adjoint. The masses cannot.
mod common;
use aether_murmur::{
    lab::{dot, Blank},
    Chamber, Material, State, A, B, C, HAND, N, TIP,
};
use common::Run;
use std::fmt::Write;

struct Aligned {
    contributions: [f64; N],
    total: f64,
    squared: f64,
    mean: f64,
    gain: f64,
    cosine: f64,
}
impl Aligned {
    fn measure(w: &Chamber, x: &State, row: &State) -> Self {
        let parts = std::array::from_fn(|i| dot(&x.values()[w.bank(i)], &row.values()[w.bank(i)]));
        let total = parts.iter().sum::<f64>();
        let squared = parts.iter().map(|s| s * s).sum::<f64>();
        let mean = x.values()[w.hidden()]
            .chunks_exact(2)
            .zip(row.values()[w.hidden()].chunks_exact(2))
            .map(|(z, r)| 0.5 * dot(z, z) * dot(r, r))
            .sum::<f64>();
        let gain = w.gain(row, Blank::Bath);
        let cosine = if gain == 0. {
            0.
        } else {
            total / (gain * (2. * x.energy()).sqrt())
        };
        assert!(cosine.abs() <= 1. + 1e-12);
        Self {
            contributions: parts,
            total,
            squared,
            mean,
            gain,
            cosine,
        }
    }
}
fn main() {
    let run = Run::start();
    let mut trace=String::from("case,tick,spring,value,a,c,b,roads,independent_signs,independent_phases,gain,cosine,left_force,right_force,inner_force,probe_force,return_force,velocity,power,error\n");
    let mut sites = String::from("case,tick,site,position,energy,power,hand,load\n");
    let w = Chamber::new(Material::default(), 32, false).unwrap();
    let mut past = w.pair(1, 1);
    w.run(&mut past, 1024);
    w.rest(&mut past);
    let mut flip = past.clone();
    w.flip(&mut flip, 1 << A);
    let mut opposite = w.pair(1, -1);
    w.run(&mut opposite, 1024);
    w.rest(&mut opposite);
    let unrelated = w.sample(Blank::Bath, 12748, past.energy());
    let mut changed = opposite.clone();
    w.flip(&mut changed, 1 << A);
    for (label, x) in [
        ("like", past),
        ("flipped", flip),
        ("unlike", opposite),
        ("changed", changed),
        ("blank", unrelated),
    ] {
        if run.small && !matches!(label, "like" | "blank") {
            continue;
        }
        let mut y = x.clone();
        let mut h = w.unit(HAND);
        let mut t = w.unit(TIP);
        for tick in 0..=32 * 32 {
            if tick > 0 {
                w.step(&mut y);
                w.back(&mut h);
                w.back(&mut t);
            }
            let p = w.read(&y);
            let a = 8_f64.sqrt() * y.extension(B - 1);
            let c = 8_f64.sqrt() * y.extension(B + 1);
            let f = 2. * y.values()[w.bank(B).start];
            let v = p.momentum / 8_f64.sqrt();
            if tick % 4 == 0 {
                for (spring, row, value) in [("hand", &h, p.hand), ("load", &t, p.tip)] {
                    let z = Aligned::measure(&w, &x, row);
                    let error = (z.total - value).abs();
                    let u = z.contributions;
                    let roads = z.total - u[A] - u[B] - u[C];
                    assert!(error < 1e-10);
                    writeln!(trace,"{label},{tick},{spring},{value:.12},{:.12},{:.12},{:.12},{roads:.12},{:.12},{:.12},{:.12},{:.12},{a:.12},{c:.12},{f:.12},{:.12},{:.12},{v:.12},{:.12},{error:.6e}",
                        u[A],u[C],u[B],z.squared,z.mean,z.gain,z.cosine,p.tip,-p.hand,(a+c+f+p.tip-p.hand)*v).unwrap();
                }
            }
            if [0, 128, 256, 320, 432, 528, 616, 904, 1024].contains(&tick) {
                for i in 0..N {
                    let bank = w.bank(i);
                    for (j, l) in (bank.clone()).step_by(2).enumerate() {
                        let z = &y.values()[l..l + 2];
                        let speed = if j == 0 {
                            y.momentum(i) / if i == B { 8_f64.sqrt() } else { 1. }
                        } else {
                            2. * y.values()[l - 1]
                        };
                        let work = -2. * z[0] * speed;
                        let part =
                            |row: &State| dot(&x.values()[l..l + 2], &row.values()[l..l + 2]);
                        writeln!(
                            sites,
                            "{label},{tick},{i},{j},{:.12},{work:.12},{:.12},{:.12}",
                            0.5 * dot(z, z),
                            part(&h),
                            part(&t)
                        )
                        .unwrap();
                    }
                }
            }
        }
    }
    run.write("focus", trace);
    run.write("sites", sites);
}
