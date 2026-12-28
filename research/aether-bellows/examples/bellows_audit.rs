#![forbid(unsafe_code)]
//! Standalone optical replay. No calls to the Cartesian solver.
//! In contact c*d*p = r cos(theta), F*s = r sin(theta), r = ray energy.
//! Start at theta = 0 on first touch and release on reaching pi.

use std::f64::consts::PI;

const C: f64 = 8.;
const B: f64 = 1. / 128.;
const E: f64 = 0.00024413689976654387;
const F: f64 = 0.5;
const TAU: f64 = PI * E / (C * F); // grid and preparation scale only

// Mean velocity v, half difference u, half compression q, remaining L gap,
// two angles, two energies, dissipated energy. R starts in contact.
type State = [f64; 9];

struct Model {
    omega: f64,
    drag: f64, // 2*zeta*omega
    entry: Option<f64>,
    exit_l: Option<f64>,
    exit_r: Option<f64>,
}

impl Model {
    fn rate(&self, [v, u, q, _, l, r, el, er, _]: State) -> State {
        let fl = if self.entry.is_some() && self.exit_l.is_none() {
            F
        } else {
            0.
        };
        let fr = if self.exit_r.is_none() { F } else { 0. };
        let (sl, cl) = l.sin_cos();
        let (sr, cr) = r.sin_cos();
        let (vl, vr) = (v + u, v - u);
        let (push_l, push_r) = (fl * sl, -fr * sr);
        // The point has no relative mode. For two faces xL - xR = 2q.
        let du = if self.omega == 0. {
            0.
        } else {
            (push_l - push_r) / B - self.omega.powi(2) * q - self.drag * u
        };
        [
            (push_l + push_r) / B,
            du,
            u,
            if self.entry.is_none() { vl - C } else { 0. },
            fl * (C - vl * cl) / el,
            fr * (C + vr * cr) / er,
            -vl * push_l,
            -vr * push_r,
            B * self.drag * u * u,
        ]
    }

    // Fourth-order two-stage Gauss collocation, with the current contacts
    // extended smoothly over each trial. Check the stage iteration itself.
    fn step(&self, y: State, h: f64) -> State {
        let offset = h * 3_f64.sqrt() / 6.;
        let mut a = self.rate(y);
        let mut b = a;
        for pass in 0..16 {
            let mid: State = std::array::from_fn(|i| y[i] + 0.25 * h * (a[i] + b[i]));
            let na = self.rate(std::array::from_fn(|i| mid[i] - offset * b[i]));
            let nb = self.rate(std::array::from_fn(|i| mid[i] + offset * a[i]));
            if pass == 15 {
                let scale = [C, C, C * TAU, C * TAU, PI, PI, E, E, E];
                for i in 0..9 {
                    let change = (na[i] - a[i]).abs() + (nb[i] - b[i]).abs();
                    assert!(h * change < 1e-14 * scale[i], "unconverged Gauss stage");
                }
            }
            (a, b) = (na, nb);
        }
        std::array::from_fn(|i| y[i] + 0.5 * h * (a[i] + b[i]))
    }

    fn crossing(&self, [_, _, _, gap, l, r, ..]: State) -> bool {
        (self.entry.is_none() && gap <= 0.)
            || (self.exit_l.is_none() && l >= PI)
            || (self.exit_r.is_none() && r >= PI)
    }

    fn residuals(&self, [v, u, q, _, l, r, el, er, loss]: State) -> (f64, f64) {
        let material = 0.5 * B * (v * v + u * u + (self.omega * q).powi(2));
        let de = el + er + material + loss - 2. * E;
        let dp = B * v + (el * l.cos() - er * r.cos()) / C;
        assert!(v.abs() + u.abs() < C && el > 0. && er > 0. && loss >= 0.);
        assert!(de.abs() < 1e-13 * E && dp.abs() < 1e-8 * E / C);
        (de, dp)
    }
}

fn replay(alpha_pi: u32, zeta: f64, gap: f64, n: u32) -> [f64; 8] {
    let omega = f64::from(alpha_pi) * PI / TAU;
    let mut model = Model {
        omega,
        drag: 2. * zeta * omega,
        entry: (gap == 0.).then_some(0.),
        exit_l: None,
        exit_r: None,
    };
    let mut y = [0., 0., 0., C * TAU * gap, 0., 0., E, E, 0.];
    let mut t = 0.;
    for _ in 0..8 * n {
        let mut h = TAU / f64::from(n);
        let mut next = model.step(y, h);
        if model.crossing(next) {
            // Locate the earliest event, including both exits in a true tie.
            let mut lo = 0.;
            for _ in 0..50 {
                let mid = 0.5 * (lo + h);
                let trial = model.step(y, mid);
                if model.crossing(trial) {
                    h = mid;
                    next = trial;
                } else {
                    lo = mid;
                }
            }
            if model.entry.is_none() && next[3] <= 0. {
                model.entry = Some(t + h);
            }
            if model.exit_l.is_none() && next[4] >= PI {
                model.exit_l = Some(t + h);
                next[4] = PI;
            }
            if model.exit_r.is_none() && next[5] >= PI {
                model.exit_r = Some(t + h);
                next[5] = PI;
            }
        }
        t += h;
        y = next;
        let (de, dp) = model.residuals(y);
        if let (Some(entry), Some(exit_l), Some(exit_r)) = (model.entry, model.exit_l, model.exit_r)
        {
            let [_, _, _, _, _, _, left, right, loss] = y;
            if gap == 0. {
                assert_eq!((left, exit_l), (right, exit_r));
                if alpha_pi == 0 {
                    assert!(left == E && (exit_l / TAU - 1.).abs() < 1e-12);
                }
            }
            if alpha_pi == 0 && entry >= exit_r {
                // A single free reflection obeys (v_out+c)^2 = (v_in+c)^2 + 4E/B
                // in the incident direction. Check each separated reflection.
                let kick = |v: f64| ((C + v).powi(2) + 4. * E / B).sqrt() - C;
                let kinetic = |v: f64| 0.5 * B * v * v;
                let v1 = -kick(0.);
                let v2 = kick(v1);
                assert!((right - E + kinetic(v1)).abs() < 1e-10 * E);
                assert!((left - E - kinetic(v1) + kinetic(v2)).abs() < 1e-10 * E);
            }
            assert_eq!(loss > 0., zeta > 0.);
            return [left, right, entry, exit_l, exit_r, loss, de, dp];
        }
    }
    panic!("incomplete reflection");
}

fn distance(a: [f64; 8], b: [f64; 8]) -> f64 {
    [E, E, TAU, TAU, TAU, E]
        .into_iter()
        .enumerate()
        .map(|(i, unit)| (a[i] - b[i]).abs() / unit)
        .fold(0., f64::max)
}

fn main() {
    println!("kind,alpha_pi,zeta,gap,n,left,right,entry,exit_l,exit_r,loss,de,dp");
    for (alpha, zeta) in [(0, 0.), (1, 0.), (2, 0.), (1, 0.2)] {
        let kind = if alpha == 0 { "point" } else { "faces" };
        for gap in [0., 0.125, 0.5, 0.875, 1.5, 3.] {
            let [a, b, c] = [64, 128, 256].map(|n| {
                let row = replay(alpha, zeta, gap, n);
                print!("{kind},{alpha},{zeta:.16e},{gap:.16e},{n}");
                for value in row {
                    print!(",{value:.16e}");
                }
                println!();
                row
            });
            // Require contraction above round-off, even in a near tie.
            assert!(distance(b, c) <= 0.125 * distance(a, b) + 1e-13);
        }
    }
}
