//! Reconstruct impulses from the four absolute velocities. Check
//! Coulomb complementarity and stored energy in physical coordinates.
//! No active-set solver, simulation library, or event labels enter.
use super::{close, one, table, Row, MARK};
const DT: f64 = 1. / 256.;
const E: f64 = MARK * MARK;

#[derive(Clone, Copy)]
struct Motion {
    v: [f64; 4],
    y: [f64; 3],
}
impl Motion {
    fn read(r: &Row) -> Self {
        Self {
            v: ["h", "r", "v", "p"].map(|k| r.f(k)),
            y: ["x", "y", "d"].map(|k| r.f(k)),
        }
    }
}
struct Body {
    mass: f64,
    k: f64,
    f: f64,
    stop: f64,
    clear: f64,
    bias: f64,
    a: f64,
}
impl Body {
    fn data(r: &Row) -> Self {
        Self {
            mass: r.f("m"),
            k: r.f("k"),
            f: r.f("f"),
            stop: r.f("K"),
            clear: r.f("play"),
            bias: r.f("bias"),
            a: 1.,
        }
    }
    fn centre(&self, z: Motion) -> f64 {
        let [u, v, _, p] = z.v;
        (u + v + (8. - self.mass) * p) / (10. - self.mass)
    }
    fn reach(&self, s: Motion) -> f64 {
        self.a * s.y[0] + (1. - self.a) * s.y[1] - s.y[2] - self.bias
    }
    fn excess(&self, y: f64) -> f64 {
        y.signum() * (y.abs() - self.clear).max(0.)
    }
    fn jaw(&self, x: f64) -> f64 {
        0.5 * self.stop * self.excess(x).powi(2)
    }
    fn energy(&self, z: Motion) -> [f64; 2] {
        let [x, y, d] = z.y;
        let [h, r, v, p] = z.v;
        let u = self.centre(z);
        let core = 0.5
            * ((h - u).powi(2)
                + (r - u).powi(2)
                + (8. - self.mass) * (p - u).powi(2)
                + x * x
                + y * y
                + 0.125 * (x - y).powi(2));
        let store = 0.5 * (self.mass * (1. - self.mass / 10.) * (v - u).powi(2) + self.k * d * d)
            + self.jaw(self.reach(z));
        [core, store]
    }
}
#[derive(Default)]
struct Paid {
    tip: f64,
    foot: f64,
    heat: f64,
    loss: f64,
}
fn dry(j: f64, w: f64, limit: f64) {
    if w == 0. {
        assert!(j.abs() <= limit + 3e-18)
    } else {
        close(j, limit * w.signum(), 3e-18)
    }
}
impl Paid {
    fn check(&mut self, g: &Body, old: Motion, r: &Row, read: f64) -> Motion {
        let s = Motion::read(r);
        let a = g.reach(old);
        let b = g.reach(s);
        let j = r.f("impulse");
        if (a - b).abs() > 1e-13 * MARK {
            close(j * (b - a), DT * (g.jaw(b) - g.jaw(a)), 1e-14 * E);
            let lo = g.stop * g.excess(a.min(b)) * DT;
            let hi = g.stop * g.excess(a.max(b)) * DT;
            assert!(j >= lo - 3e-18 && j <= hi + 3e-18)
        } else {
            close(j, DT * g.stop * g.excess(a), 3e-17)
        }
        let [x, y, d] = std::array::from_fn(|i| 0.5 * (old.y[i] + s.y[i]));
        let springs = [x + (x - y) / 8., y + (y - x) / 8., g.k * d];
        let arm = [g.a, 1. - g.a, -1.];
        let mass = [1., 1., g.mass, 8. - g.mass];
        let mut p = 0.;
        let mut reaction = 0.;
        let u = g.centre(s);
        for (i, m) in mass.into_iter().enumerate() {
            let dv = s.v[i] - old.v[i];
            self.loss += 0.5 * m * dv * dv;
            p += s.v[i] * m;
            if i == 3 {
                close(m * dv, reaction - read, 5e-18);
                continue;
            }
            let w = s.v[i] - s.v[3];
            close(s.y[i] - old.y[i], DT * w, 4e-20);
            let resist = if i == 2 { read } else { 0. } - m * dv - j * arm[i];
            let q = resist - DT * springs[i];
            dry(q, w, DT * if i == 2 { g.f } else { 2. * MARK });
            self.heat += q * w;
            reaction += resist;
            if i == 2 {
                self.foot += (resist - read) * (s.v[3] - u)
            } else {
                self.tip -= j * arm[i] * (s.v[i] - u)
            }
        }
        close(p, 0., 4e-18);
        s
    }
}
pub fn check() {
    let fixtures = table("fixtures");
    let steps = table("readings");
    let work = table("work");
    for name in ["listen", "near", "far", "give", "over", "both"] {
        let r = one(&fixtures, |r| r.is("name", name) && r.is("mode", "normal"));
        let body = Body::data(r);
        let rows = steps
            .iter()
            .filter(|s| s.is("name", name))
            .collect::<Vec<_>>();
        let mut old = Motion::read(rows[0]);
        let e0 = body.energy(old).iter().sum::<f64>();
        let mut bill = Paid::default();
        for (i, r) in rows.iter().enumerate() {
            assert_eq!(r.u("t"), i);
            if i > 0 {
                old = bill.check(&body, old, r, 0.)
            }
            let [c, d] = body.energy(old);
            for (k, x) in [
                ("tip", bill.tip),
                ("foot", bill.foot),
                ("jaw", body.jaw(body.reach(old))),
                ("core", c),
                ("store", d),
            ] {
                close(r.f(k), x, 2e-11 * E)
            }
            close(c + d + bill.heat + bill.loss, e0, 3e-11 * E)
        }
        if let Some(w) = work.iter().find(|r| r.is("name", name) && r.u("q") == 4) {
            let a = rows[w.u("before")];
            let b = rows[w.u("t")];
            let (x, y) = (a.f("x"), a.f("y"));
            assert!(x.abs() < MARK && (1.125 * y - 0.125 * MARK).abs() < 2. * MARK);
            let demand = 0.5 * (E + y * y + 0.125 * (MARK - y).powi(2)) + 2. * MARK * (MARK - x);
            close(w.f("need"), demand - a.f("core"), 1e-12 * E);
            close(
                w.f("paid"),
                b.f("tip") - a.f("tip") + b.f("foot") - a.f("foot"),
                1e-12 * E,
            );
        }
    }
    strand();
    println!("Rebuilt four-body impulses, both terminals and all stored energies on 7,362 samples")
}
fn strand() {
    let r = Motion::read(one(&table("readings"), |s| {
        s.is("name", "listen") && s.u("t") == 0
    }));
    let body = Body {
        mass: 0.125,
        k: 1. / 512.,
        f: MARK / 32.,
        stop: 64.,
        clear: 0.65625 * MARK,
        bias: 0.,
        a: 0.5,
    };
    let (z, mu, k, f) = (1. / 128., 1. / 512., 1. / 16384., MARK / 8192.);
    let e0 = body.energy(r).iter().sum::<f64>();
    let rows = table("strand");
    let mut old = r;
    let mut bill = Paid::default();
    let mut heat = 0.;
    let mut line = 0.;
    let (mut y, mut w) = (0., 0.);
    for (i, row) in rows.iter().enumerate() {
        assert_eq!(row.u("t"), i + 1);
        let delayed = |key| if i >= 128 { rows[i - 128].f(key) } else { 0. };
        let (a, b) = (delayed("out_far"), delayed("out_near"));
        assert_eq!((row.f("in_near"), row.f("in_far")), (a, b));
        let (s, t) = (row.f("out_near"), row.f("out_far"));
        old = bill.check(&body, old, row, DT * z * (a - s));
        close(0.5 * (old.v[2] - old.v[3]), a + s, 1e-18);
        let u = row.f("remote");
        let v = row.f("speed");
        close(t, 0.25 * v, 1e-18);
        close(u - y, DT * v, 1e-19);
        let friction = DT * (z * (b - t) - 0.5 * k * (u + y)) - mu * (v - w);
        dry(friction, v, DT * f);
        let slip = 2. * DT * z * (b - t).powi(2);
        let loss = 0.5 * mu * (v - w).powi(2);
        close(slip, row.f("slip"), 1e-17 * E);
        close(friction * v, row.f("dry"), 1e-17 * E);
        close(loss, row.f("numerical"), 1e-17 * E);
        line += 2. * DT * z * (s * s + t * t - a * a - b * b);
        heat += slip + loss + friction * v;
        assert!(line >= -1e-14 * E);
        let total = body.energy(old).iter().sum::<f64>()
            + bill.heat
            + bill.loss
            + heat
            + line
            + 0.5 * (mu * v * v + k * u * u);
        close(total, e0, 1e-10 * E);
        assert_eq!(
            (old.y[0], old.y[1], old.y[2], u),
            (
                -row.f("other_y"),
                -row.f("other_x"),
                -row.f("other_d"),
                -row.f("other_remote")
            )
        );
        (y, w) = (u, v);
    }
    assert!(y < -MARK && w == 0.);
    close(line, 0., 1e-14 * E)
}
