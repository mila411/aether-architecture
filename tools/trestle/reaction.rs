//! Recompute the nominal instruments without importing the solver.
//! Use three simultaneous momentum equations on each of nine faces,
//! one uniform delay per route and no two-variable reduction.
use super::{case, close, one, sign, table, Row, MARK, Q};
use std::collections::VecDeque;
const H: f64 = 1. / 256.;
const L: usize = 2048;
const C: Mount = Mount {
    m: [1., 0.125, 0.03125],
    k: [0.0625, 0.25],
    link: 0.125,
    f: [6. * MARK, 4. * MARK],
};
#[derive(Clone, Copy)]
struct Mount {
    m: [f64; 3],
    k: [f64; 2],
    link: f64,
    f: [f64; 2],
}
#[derive(Default, Clone, Copy)]
struct State {
    x: [f64; 2],
    v: [f64; 3],
    p: f64,
}

fn solve(mut a: [[f64; 4]; 3]) -> [f64; 3] {
    for i in 0..3 {
        let k = (i..3)
            .max_by(|&j, &k| a[j][i].abs().total_cmp(&a[k][i].abs()))
            .unwrap();
        a.swap(i, k);
        let pivot = a[i][i];
        assert!(pivot.abs() > 1e-9);
        for x in &mut a[i] {
            *x /= pivot
        }
        let line = a[i];
        for (j, r) in a.iter_mut().enumerate() {
            if j != i {
                let v = r[i];
                for (x, y) in r.iter_mut().zip(line) {
                    *x -= v * y
                }
            }
        }
    }
    a.map(|r| r[3])
}
impl State {
    fn tick(&mut self, m: Mount, z: [f64; 3], a: [f64; 3]) -> [f64; 3] {
        // Unknowns are two relative speeds and one absolute speed.
        let d = [0, 1, 2].map(|j| m.m[j] + H * z[j] / 2.);
        let p = [0, 1, 2].map(|j| m.m[j] * self.v[j] + H * z[j] * a[j]);
        let sum = [d[0], d[1], d.iter().sum(), p.iter().sum()];
        let mut eq = [[0.; 4]; 2];
        for (i, r) in eq.iter_mut().enumerate() {
            let j = 1 - i;
            r[i] = d[i] + 0.5 * H * H * (m.k[i] + m.link);
            r[j] = -0.5 * H * H * m.link;
            r[2] = d[i];
            r[3] = p[i] - H * (m.k[i] * self.x[i] + m.link * (self.x[i] - self.x[j]));
        }
        for face in [
            [0., 0.],
            [-1., 0.],
            [1., 0.],
            [0., -1.],
            [0., 1.],
            [1., 1.],
            [-1., -1.],
            [1., -1.],
            [-1., 1.],
        ] {
            let mut sys = [eq[0], eq[1], sum];
            for i in 0..2 {
                if face[i] == 0. {
                    sys[i] = [0.; 4];
                    sys[i][i] = 1.
                } else {
                    sys[i][3] -= H * m.f[i] * face[i]
                }
            }
            let mut u = solve(sys);
            // A pivot may round a prescribed zero. Verify each equation
            // before restoring the exact constraint of this candidate.
            for r in sys {
                close(r[0] * u[0] + r[1] * u[1] + r[2] * u[2], r[3], 1e-18);
            }
            for i in 0..2 {
                if face[i] == 0. {
                    u[i] = 0.
                }
            }
            if (0..2).all(|i| {
                if face[i] == 0. {
                    let need = eq[i][3] - (0..3).map(|j| u[j] * eq[i][j]).sum::<f64>();
                    need.abs() <= H * m.f[i] + 1e-20
                } else {
                    u[i] * face[i] > 0.
                }
            }) {
                self.x[0] += H * u[0];
                self.x[1] += H * u[1];
                self.p += H * u[2];
                self.v = [u[0] + u[2], u[1] + u[2], u[2]];
                return self.v.map(|x| x / 2.);
            }
        }
        panic!("inconsistent momentum equations")
    }
    fn gap(&self) -> f64 {
        self.x[0] - self.x[1]
    }
}

fn prefixes() {
    let retreat = table("retreat");
    let release = table("release");
    let prices = table("prefix");
    let r = one(&release, |r| r.u("q") == 4);
    let mut old_x = r.f("at_peak");
    let mut old_y = old_x - r.f("gap0");
    let mut speed = r.f("s0");
    let mut coast = speed;
    let (mut spring, mut dry, mut wave, mut loss, mut hand) = (0., 0., 0., 0., 0.);
    let mut control = State::default();
    let mut isolated = control;
    let mut signals = vec![];
    for (i, a) in retreat.iter().enumerate() {
        assert_eq!(a.u("t"), 727 + i);
        assert_eq!([a.f("a0"), a.f("a1"), a.f("a2")], [0.; 3]);
        let (x, y, v) = (a.f("x"), a.f("y"), a.f("v2"));
        assert!(v > a.f("v0") && a.f("v0") > 0. && x < old_x);
        close(x - old_x, H * (a.f("v0") - v), 1e-18);
        close(y - old_y, H * (a.f("v1") - v), 1e-18);
        let h_impulse = 8. * H * (old_x + x);
        let k = h_impulse + 0.5 * H * (old_y + y);
        let drag = H * MARK * ((x - old_x).signum() + (y - old_y).signum());
        close(k, a.f("spring"), 1e-19);
        close(drag, a.f("dry"), 1e-18);
        close(0.125 * (v - speed), k + drag - 2. * H * v, 1e-18);
        spring += k * v;
        hand += h_impulse * v;
        dry += drag * v;
        loss += 0.0625 * (v - speed).powi(2);
        wave += H * v * v;
        close(v / 2., a.f("out"), 1e-18);
        coast *= 0.125 / (0.125 + 2. * H);
        a.near("coast", coast / 2.);
        control.tick(C, [0., 0., 4.], [0., 0., coast / 2.]);
        isolated.tick(C, [0., 0., 4.], [0., 0., v / 2.]);
        a.near("Ccf", control.x[0]);
        a.near("Cf", isolated.x[0]);
        signals.push(v / 2.);
        (old_x, old_y, speed) = (x, y, v)
    }
    assert!(hand > spring && dry < 0.);
    for (key, value) in [
        ("w_spring", spring),
        ("w_dry", dry),
        ("step_loss", loss),
        ("wave", wave),
    ] {
        close(r.f(key), value, 1e-20)
    }
    let mut enough = 0;
    for n in 0..=signals.len() {
        let end = n + 726;
        let a = one(&prices, |a| a.u("q") == 4 && a.u("end") == end);
        let mut s = State::default();
        let (mut first, mut blank, mut low, mut high) = (0, 0, 0_f64, 0_f64);
        let mut energy = 0.;
        for i in 0..n + 3 * 256 {
            let v = signals[..n].get(i).copied().unwrap_or(0.);
            energy += 4. * H * v * v;
            s.tick(C, [0., 0., 4.], [0., 0., v]);
            low = low.min(s.x[0]);
            high = high.max(s.x[0]);
            if sign(s.x[0]) != 0 && first == 0 {
                first = 727 + L + i
            }
            if sign(s.x[0]) == 0 && first != 0 && blank == 0 {
                blank = 727 + L + i
            }
        }
        assert_eq!((first, blank), (a.u("first"), a.u("blank")));
        close(a.f("energy"), energy, 1e-21);
        a.near("low", low);
        a.near("high", high);
        a.near("final", s.x[0]);
        let acc = 4. * s.v[2].abs() / (2. * C.m.iter().sum::<f64>() + 4. * H);
        let slack = (0..2)
            .map(|j| {
                C.f[j] - (C.k[j] * s.x[j] + C.link * (s.x[j] - s.x[1 - j])).abs() - C.m[j] * acc
            })
            .fold(f64::INFINITY, f64::min);
        assert!(s.v.iter().all(|&v| v == s.v[2]) && slack > 0.);
        a.near("margin", slack - 1e-14);
        if s.x[0] <= -MARK && enough == 0 {
            enough = end
        }
    }
    assert_eq!(enough, 757);
    println!("50 isolated prefixes including the empty window · first lasting mark through {enough} · hand spring work {hand:e}")
}

// Compare each saved point and all first crossings against a second
// integration. No massless joins, split buffers or solver coefficients
// from the instrument enter this calculation.
fn network(n: &str, is_return: bool, traces: &[Row], runs: &[Row]) {
    let reference = case(runs, 4, n);
    let mut samples = traces.iter().filter(|a| a.is("case", n)).peekable();
    let left = Mount {
        m: [1., 0.25, 1.],
        k: [0.4, 8.],
        link: 0.4,
        f: [0.001, 0.0005],
    };
    let middle = Mount {
        m: [0.5, 0.5, 0.125],
        k: [16., 1.],
        link: 2.,
        f: [MARK; 2],
    };
    let mut right = C;
    if is_return {
        right.f[1] = 1.9375e-5
    }
    let direct = !is_return || matches!(n, "two_lines" | "quiet_line");
    let (mut a, mut b, mut c) = (State::default(), State::default(), State::default());
    a.v[0] = 5.769742740925417e-4;
    let queue = |n| VecDeque::from(vec![[0_f64; 2]; n]);
    let mut main = queue(672);
    let mut arm = queue(L);
    let mut support = queue(L);
    let (mut first, mut gap, mut points) = (0, 0, 0);
    for i in 1..=16384 {
        let ab = is_return || i < 720;
        let bc = direct && (is_return || i < 688 || n == "attached");
        let [in_b, in_a] = main.pop_front().unwrap();
        let [e, d] = arm.pop_front().unwrap();
        let [g, h] = support.pop_front().unwrap();
        let from_a = a.tick(left, [8., 0., 0.], [in_a, 0., 0.])[0];
        let [to_a, to_c, out] = b.tick(
            middle,
            [if ab { 8. } else { 0. }, if direct { 8. } else { 0. }, 4.],
            [in_b, d, h],
        );
        let [to_b, _, back] = c.tick(right, [if bc { 8. } else { 0. }, 0., 4.], [e, 0., g]);
        main.push_back([from_a, if ab { to_a } else { in_b }]);
        arm.push_back([
            if !direct || n == "quiet_line" && i <= 2048 {
                0.
            } else {
                to_c
            },
            if bc { to_b } else { e },
        ]);
        let retreat = (727..=775).contains(&i);
        let launch = match n {
            "only" if !retreat => 0.,
            "omit" if retreat => 0.,
            "flip" if retreat => -out,
            "no_retreat" if (727..=792).contains(&i) => 0.,
            _ => out,
        };
        let reply = if n == "no_return" && i <= 4096 {
            0.
        } else {
            back
        };
        support.push_back([launch, reply]);
        if sign(c.x[0]) != 0 && first == 0 {
            first = i
        }
        if sign(c.gap()) != 0 && gap == 0 {
            gap = i
        }
        if samples.peek().is_some_and(|s| s.u("t") == i) {
            let s = samples.next().unwrap();
            points += 1;
            for (key, val) in [
                ("Bx", b.x[0]),
                ("By", b.x[1]),
                ("Bp", b.p),
                ("Cx", c.x[0]),
                ("Cy", c.x[1]),
                ("Cp", c.p),
            ] {
                s.near(key, val)
            }
            if is_return {
                for (key, val) in [
                    ("back", back),
                    ("from_C", reply),
                    ("to_B", h),
                    ("sent", launch),
                    ("to_C", g),
                    ("from_direct", if bc { e } else { 0. }),
                ] {
                    s.near(key, val)
                }
            } else {
                for (key, val) in [
                    ("send", launch),
                    ("incident", g),
                    ("terminal", e),
                    ("received", if bc { e } else { 0. }),
                    ("Cv", c.v[0]),
                    ("Cw", c.v[1]),
                    ("Cs", c.v[2]),
                ] {
                    s.near(key, val)
                }
            }
        }
    }
    assert!(points > 0 && samples.next().is_none());
    if is_return {
        assert_eq!(
            (first, gap),
            (reference.u("first_C"), reference.u("first_gap"))
        );
        reference.near("C", c.x[0]);
        reference.near("gap", c.gap());
    } else {
        assert_eq!(
            (first, gap),
            (reference.u("C_first"), reference.u("C_gap_first"))
        );
        reference.near("C_end", c.x[0]);
        reference.near("C_gap", c.gap());
    }
}

pub fn check() {
    let release = table("release");
    let runs = table("runs");
    for q in Q {
        let r = one(&release, |r| r.u("q") == q);
        let t = case(&runs, q, "cut");
        assert_eq!((t.u("peak"), t.u("B_blank")), (r.u("peak"), r.u("blank")));
        assert_eq!(r.u("flight"), 512 * q);
        assert_eq!(t.u("C_first"), r.u("last_cause") + 512 * q);
        assert_eq!(case(&runs, q, "only").u("C_first"), r.u("C_only"));
        assert!(r.u("last_cause") < r.u("blank") && r.u("last_cause") > r.u("peak"));
        assert!(r.f("B_then") > MARK && r.f("at_blank") < MARK);
        assert!(r.f("min_hand_v") > 0. && r.f("dP") > r.f("dH") && r.f("dH") > r.f("dR"));
        close(
            r.f("dH") - r.f("dP"),
            r.f("at_blank") - r.f("at_peak"),
            1e-18,
        );
        close(r.f("dH") - r.f("dR"), r.f("gap1") - r.f("gap0"), 1e-18);
        assert_eq!((r.u("failed_falls"), r.f("incoming")), (0, 0.));
        close(r.f("cost"), 2. * r.f("wave"), 1e-22);
        close(
            r.f("w_spring") + r.f("w_dry"),
            r.f("k1") - r.f("k0") + r.f("step_loss") + r.f("cost"),
            1e-20,
        );
        for j in ["0", "1"] {
            close(
                r.f(&format!("k{j}")),
                0.0625 * r.f(&format!("s{j}")).powi(2),
                1e-22,
            );
        }
        let stiffness = C.k[0] + C.link * C.k[1] / (C.k[1] + C.link);
        let min = 4. * (C.f[0] * MARK + 0.5 * stiffness * MARK * MARK);
        close(r.f("minimum"), min, 1e-22);
        assert!(r.f("k0") < min && min < r.f("cost"));
        assert!(r.f("max_C_coast") < MARK && r.f("end_only") < -MARK);
        assert!(r.f("coast_margin") > 0. && r.f("only_margin") > 0.);
    }
    prefixes();
    let traces = table("traces");
    for n in ["cut", "only", "omit", "flip", "attached"] {
        network(n, false, &traces, &runs)
    }
    let other = table("loop");
    let turns = table("round");
    for n in [
        "round",
        "no_return",
        "two_lines",
        "quiet_line",
        "no_retreat",
    ] {
        network(n, true, &other, &turns)
    }
    println!("Reconstructed ten circuits from momentum balance on nine contact faces")
}
