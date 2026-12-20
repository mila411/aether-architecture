//! A single diffusing thermal line per specimen. The recipient sees
//! only its lamp and the delayed field through a passive junction.
use aether_undertone::{apparatus::*, Chain, Light};
use std::f64::consts::FRAC_1_SQRT_2 as B;

fn reflect(m: &mut Chain, x: f64, net: &mut f64) -> f64 {
    let out = m.step(Light { left: x, right: 0. }).unwrap();
    *net -= out.cooled;
    out.light.left
}

pub fn seed(gap: usize) -> Chain {
    adjusted(gap, 0.)
}
pub fn adjusted(gap: usize, epsilon: f64) -> Chain {
    let mut m = Chain::cold(specimen()).unwrap();
    let mut balance = 0.;
    for k in 0..EXPOSURE {
        let x = if k == 0 {
            B * FIELD * (1. + epsilon)
        } else if k == gap {
            B * FIELD
        } else {
            0.
        };
        let y = reflect(&mut m, x, &mut balance);
        balance += x * x - y * y;
    }
    assert!((balance - m.stock().total()).abs() < 1e-12);
    m
}

pub fn alone(m: &mut Chain, start: usize) -> (Reading, f64) {
    let tape = single_lamp();
    let mut r = Reading::default();
    let mut net = m.stock().total();
    for k in 0..SPAN {
        let x = tape[(start + k) % PERIOD];
        let y = reflect(m, x, &mut net);
        net += x * x - y * y;
        r.collect(k, x, y);
    }
    (r, (net - m.stock().total()).abs())
}

pub fn copy(mut m: Chain, delay: usize, gain: f64, start: usize) -> (Chain, Reading, f64, f64) {
    let tape = single_lamp();
    let mut guide = Guide::new(delay, gain).unwrap();
    let mut child = Chain::cold(specimen()).unwrap();
    let mut net = m.stock().total();
    let mut accepted = 0.;
    for k in 0..SPAN {
        let lamp = tape[(start + k) % PERIOD];
        let y = reflect(&mut m, lamp, &mut net);
        let local = if gain == 1. { 0. } else { lamp };
        let j = guide.couple(y, local).unwrap();
        let z = reflect(&mut child, j.input, &mut net);
        accepted += j.input * j.input;
        net += lamp * lamp + local * local - j.rejected * j.rejected - z * z;
    }
    let err = (net - m.stock().total() - child.stock().total() - guide.energy()).abs();
    let (reading, other) = alone(&mut child, start + SPAN);
    (child, reading, accepted, err.max(other))
}

pub fn grid() {
    println!("gap,transmission,delay,initial,previous,fraction,left,incident,delivered,heat,error");
    for gap in [1, 2] {
        let mut m = seed(gap);
        let (primary, err) = alone(&mut m, 0);
        let initial = primary.fractions().unwrap()[1];
        for gain in [0., 0.125, 0.25, 0.5, 0.75, 1.] {
            for delay in 1..=PERIOD {
                let (child, r, accepted, error) = copy(m.clone(), delay, gain, SPAN);
                let [prev, last] = r.fractions().unwrap();
                println!("{gap},{gain},{delay},{initial:.14e},{prev:.14e},{last:.14e},{:.14e},{:.14e},{accepted:.14e},{:.14e},{:.5e}",r.last,r.last_in,child.stock().heat,err.max(error));
            }
        }
    }
}

pub fn lineage() {
    println!("gap,stage,previous,fraction,incident,reflected,delivered,heat,error");
    for gap in 0..=24 {
        let mut m = seed(gap);
        let (mut r, mut err) = alone(&mut m, 0);
        let mut delivered = 0.;
        let limit = if matches!(gap, 1 | 2) { 32 } else { 1 };
        for i in 0..=limit {
            if i > 0 {
                (m, r, delivered, err) = copy(m, 12, 0.25, SPAN * (2 * i - 1));
            }
            let [a, b] = r.fractions().unwrap();
            println!(
                "{gap},{i},{a:.14e},{b:.14e},{:.14e},{:.14e},{delivered:.14e},{:.14e},{err:.5e}",
                r.last_in,
                r.last,
                m.stock().heat
            );
        }
    }
}

pub fn ring() {
    println!("initial,lines,transmission,end,port,emerged,incident_per_line,stored,cooled,error");
    let lamp = single_lamp();
    for name in ["cold", "one", "two", "equal"] {
        let mut m = seed(if name == "two" { 2 } else { 1 });
        alone(&mut m, 0);
        for n in 1..=4 {
            for t in [0., 0.25, 0.5, 0.75] {
                let lines = (0..n)
                    .map(|i| {
                        if name == "equal" || (i == 0 && name != "cold") {
                            m.clone()
                        } else {
                            Chain::cold(specimen()).unwrap()
                        }
                    })
                    .collect();
                let mut rig = Ring::close(lines, 12, t).unwrap();
                let mut inputs = vec![0.; n];
                let mut escaped = vec![0.; n];
                for j in 0..64 {
                    let mut ports = vec![0.; n];
                    let (mut incident, mut bath) = (0., 0.);
                    let before = rig.stored();
                    let end = (j + 1) * 2 * WINDOW;
                    for k in end - 2 * WINDOW..end {
                        let x = lamp[(SPAN + k) % PERIOD];
                        inputs.fill(x);
                        incident += x * x;
                        bath += rig.step(&inputs, &mut escaped).unwrap();
                        for (e, y) in ports.iter_mut().zip(&escaped) {
                            *e += y * y;
                        }
                    }
                    let stored = rig.stored();
                    let error =
                        (before + incident * n as f64 - ports.iter().sum::<f64>() - bath - stored)
                            .abs();
                    for (i, p) in ports.into_iter().enumerate() {
                        println!("{name},{n},{t},{end},{i},{p:.14e},{incident:.14e},{stored:.14e},{bath:.14e},{error:.5e}");
                    }
                }
            }
        }
    }
}
