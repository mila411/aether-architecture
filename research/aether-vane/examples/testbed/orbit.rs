//! Discarded energy and altered positions are bench interventions only.
//! The continuous run never alters the material between light fronts.
use super::*;
use aether_accord::DIRECT;

fn fractions(b: &Vane) -> [f64; 3] {
    let w = b.weights().map(|v| v * v);
    let s = w.iter().sum::<f64>();
    w.map(|v| v / s)
}

/// Exact displacement after a single unit front followed by complete rest.
/// No closed form is used by the running junction.
fn predict(y: [f64; 3]) -> [f64; 3] {
    let [x, b, c] = y;
    let e = [(2. * x - 1.).powi(2), 4. * x * b, 4. * x * c];
    e.map(|u| 8. * DIRECT * u / (1. + DIRECT * DIRECT * u))
}

fn project(y: [f64; 3]) -> [f64; 3] {
    let delta = predict(y);
    let a: [f64; 3] = std::array::from_fn(|i| y[i] * (-2. * delta[i]).exp());
    let n = a.iter().sum::<f64>();
    a.map(|v| v / n)
}

fn branch(mut b: Vane, mode: &str) -> (Vane, f64) {
    if mode == "live" {
        return (b, 0.);
    }
    let dump = b.energy();
    for m in &mut b.mouths {
        *m = Section {
            q: m.q,
            ..Section::default()
        };
    }
    let [_, x, y] = b.mouths.map(|m| m.q);
    match mode {
        "mirror" => b.mouths.swap(1, 2),
        "matched" | "mean" => {
            let q = if mode == "matched" {
                -0.5 * (((-2. * x).exp() + (-2. * y).exp()) * 0.5).ln()
            } else {
                (x + y) * 0.5
            };
            for m in &mut b.mouths[1..] {
                m.q = q;
            }
        }
        "rest" => {}
        _ => unreachable!(),
    }
    (b, dump)
}

/// External diagnostic. The actual light on the live path enters only A.
fn side(b: Vane) -> f64 {
    let trial = |x| {
        let mut tmp = b;
        tmp.contact(x);
        tmp.mouths[0].p
    };
    trial([DARK, H, DARK]) - trial([DARK, DARK, H])
}
pub fn orbit() {
    println!("relation,control,read,qa,qb,qc,gap,side_effect,x,y,z,scatter,home,away,dx,law_error,field_error,dose,dump,escaped,heat,stored,error");
    for order in [1, -1] {
        let (input, paid) = reader::written(order);
        for mode in ["live", "rest", "mirror", "matched", "mean"] {
            let (mut b, dump) = branch(input, mode);
            let (mut ref_b, _) = branch(input, "rest");
            let mut cost = paid;
            for n in 1..=512 {
                let [a, u, v] = b.mouths.map(|m| m.q);
                let probe = side(b);
                let y = fractions(&b);
                let [x, f, g] = y;
                let r = (2. * x - 1.).powi(2);
                let target = project(y);
                let mut delta = 0f64;
                let (mut home, mut away) = (0., 0.);
                for i in 0..512 {
                    let x = if i == 0 { encounters::HERE } else { QUIET };
                    let [a, b_out, c_out] = cost.step(&mut b, x);
                    let check = ref_b.contact(x);
                    delta = delta.max((a + -check.light[0]).energy().sqrt());
                    home += a.energy();
                    away += b_out.energy() + c_out.energy();
                }
                let new = fractions(&b);
                let mut error = 0f64;
                for i in 0..3 {
                    error = error.max((new[i] - target[i]).abs());
                    let q0 = [a, u, v][i];
                    error = error.max((b.mouths[i].q - q0 - predict(y)[i]).abs());
                }
                if n <= 128 || n % 8 == 0 {
                    println!("{order},{mode},{n},{a},{u},{v},{},{probe},{x},{f},{g},{r},{home},{away},{},{error},{delta},{},{dump},{},{},{},{}",
                      u-v,new[0]-x,cost.dose,cost.out,cost.heat,b.energy(),cost.peak);
                }
            }
        }
    }
}

/// Keep x fixed. Move only the distribution of the remaining two weights.
/// A time limit is a censored result, not a third stable state.
pub fn basins() {
    println!("x0,gap,x1,x16,x64,x256,x1024,x2048,gap2048");
    let (b, _) = reader::written(1);
    for x in (0..=40)
        .map(|i| 0.135 + i as f64 * 0.0025)
        .chain([fractions(&b)[0], 0.5, 0.9])
    {
        for diff in (0..=24).map(|i| i as f64 * 0.1).chain([gap(&b).abs()]) {
            let y = (1. - x) / (1. + (2. * diff).exp());
            let mut f = [x, y, 1. - x - y];
            print!("{x},{diff}");
            for n in 1..=2048 {
                f = project(f);
                if [1, 16, 64, 256, 1024, 2048].contains(&n) {
                    print!(",{}", f[0]);
                }
            }
            println!(",{}", 0.5 * (f[2] / f[1]).ln());
        }
    }
}
