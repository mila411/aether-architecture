use super::{close, table, Row, MARK};
const H: f64 = 1. / 256.;
const L: usize = 2048;

/// At C the secondary pad never departs from its support during
/// this flight. Verify that premise rather than reuse the coupled solve.
#[derive(Default)]
struct Hand {
    x: f64,
    v: f64,
    first: usize,
    last: usize,
    max: f64,
    min: f64,
}
impl Hand {
    fn advance(&mut self, j: usize, a: f64) {
        let k = 0.0625 + 0.125;
        let p = self.v / 32. + H * (8. * a - k * self.x);
        let friction = H * 3e-5;
        let inv = 1. / (1. / 32. + 4. * H + 0.5 * k * H * H);
        self.v = if p > friction {
            (p - friction) * inv
        } else if p < -friction {
            (p + friction) * inv
        } else {
            0.
        };
        let next = self.x + H * self.v;
        assert!(0.125 * ((self.x + next) / 2.).abs() < 1e-5);
        self.x = next;
        if self.v != 0. {
            self.last = j
        }
        if self.x.abs() >= MARK && self.first == 0 {
            self.first = j
        }
        self.max = self.max.max(self.x);
        self.min = self.min.min(self.x);
    }
}
fn capture(rows: &[Row], r: &Row) {
    let (start, end) = (r.u("from"), r.u("to"));
    let mut hand = Hand::default();
    let mut energy = 0.;
    for (n, step) in rows.iter().enumerate() {
        let j = n + 1;
        let a = if j > start && j <= end {
            step.f("sent")
        } else {
            0.
        };
        hand.advance(j + L, a);
        energy += 8. * H * a * a;
    }
    assert!(hand.v == 0. && r.u("local") == 1);
    assert_eq!(hand.first, r.u("start"));
    assert_eq!(hand.last, r.u("last_motion"));
    close(hand.x, r.f("C"), 1e-17);
    close(hand.max, r.f("peak"), 1e-17);
    close(hand.min, r.f("min"), 1e-17);
    close(energy, r.f("sent"), 1e-22);
}
fn energy(r: &Row) -> f64 {
    let [x, y, v, u] = ["x", "y", "v", "u"].map(|s| r.f(s));
    0.25 * (v * v + u * u) + 4. * x * x + 0.5 * y * y + 4. * (x - y).powi(2)
}
fn release(rows: &[Row], measure: &Row) {
    let mut hand = Hand::default();
    let mut loss = [0.; 6];
    let mut input_end = 0;
    for (i, a) in rows.iter().enumerate() {
        assert_eq!(a.u("tick"), i + 1);
        let j = i + 1;
        let [x, y, v, u] = ["x", "y", "v", "u"].map(|s| a.f(s));
        close(a.f("sent"), u / 2., 0.);
        close(a.f("back"), v / 2., 0.);
        close(a.f("arrival"), a.f("sent"), 0.);
        hand.advance(j + L, a.f("arrival"));
        close(hand.x, a.f("C"), 1e-17);
        assert_eq!(a.f("shoe_C"), 0.);
        if j <= 891 && a.f("primary") != 0. {
            input_end = j
        }
        if !(751..=891).contains(&j) {
            continue;
        }
        let old = &rows[i - 1];
        assert!(x < old.f("x") && v < 0.);
        close(x - old.f("x"), H * v, 1e-19);
        close(y - old.f("y"), H * u, 1e-19);
        assert_eq!(a.f("primary").abs() + a.f("secondary").abs(), 0.);
        let link = 4. * H * (x + old.f("x") - y - old.f("y")) * u;
        let dry = H * 1e-5 * (u.abs() + v.abs());
        let num = 0.25 * ((u - old.f("u")).powi(2) + (v - old.f("v")).powi(2));
        let back = 2. * H * v * v;
        let to = 2. * H * u * u;
        let slip = back + to;
        close(energy(old) - energy(a), dry + num + 2. * slip, 1e-22);
        for (k, (column, value)) in [
            ("link", link),
            ("dry", dry),
            ("numerical", num),
            ("slip", slip),
            ("back", back),
            ("to_C", to),
        ]
        .into_iter()
        .enumerate()
        {
            if k < 4 {
                close(a.f(column), value, 1e-23)
            }
            loss[k] += value
        }
    }
    for (value, col) in loss
        .into_iter()
        .zip(["link", "dry", "numerical", "slip", "back", "to_C"])
    {
        close(value, measure.f(col), 1e-21)
    }
    assert_eq!(input_end, 747);
    assert_eq!(hand.first, 2834);
    assert!(rows[hand.first - L - 1].f("x") > 3. * MARK);
    assert_eq!(
        rows.iter()
            .take(891)
            .enumerate()
            .max_by(|a, b| a.1.f("x").total_cmp(&b.1.f("x")))
            .unwrap()
            .0
            + 1,
        750
    );
    assert!(rows[889].f("x") >= MARK && rows[890].f("x") < MARK);
    close(energy(&rows[749]), measure.f("B0"), 1e-21);
    close(energy(&rows[890]), measure.f("B1"), 1e-21);
}
pub fn check() {
    let rows = table("retreat");
    let ledger = table("release");
    for r in &ledger {
        assert_eq!(r.u("incident"), 0);
        assert!(r.u("last_input") <= r.u("peak"));
        assert_eq!(r.u("falling"), r.u("blank") - r.u("peak"));
        assert_eq!(r.u("flight"), r.u("q") * 512);
        assert_eq!(r.u("affected"), r.u("peak") + 1 + r.u("flight"));
        assert!(r.u("changed_C") >= r.u("affected"));
        assert!(r.u("changed_B") >= r.u("changed_C") + r.u("flight"));
        let sum = ["slip", "dry", "numerical", "back", "to_C"]
            .map(|k| r.f(k))
            .iter()
            .sum();
        close(r.f("B0") - r.f("B1"), sum, 1e-21);
        let need = 4. * (3e-5 * MARK + 0.5 * (0.0625 + 0.125 / 3. * 2.) * MARK.powi(2));
        close(r.f("minimum"), need, 1e-22);
        assert!(r.f("pad0") < need && r.f("pad0") + r.f("link") >= 2. * r.f("to_C"));
        assert!(2. * r.f("to_C") >= need);
        if r.u("q") == 4 {
            release(&rows, r)
        }
    }
    let mut earliest = [usize::MAX; 2];
    let mut n = 0;
    for x in table("prefix") {
        if x.u("q") == 4 {
            capture(&rows, &x);
            n += 1;
            let k = x.u("k");
            if x.f("C") >= MARK && &x["part"] != "back" {
                let i = usize::from(&x["part"] == "front");
                earliest[i] = earliest[i].min(k)
            }
            close(x.f("B_at_k"), rows[k - 1].f("x"), 0.);
        }
    }
    assert_eq!((n, earliest), (426, [785, 821]));
    assert!(rows[820].f("x") > 2. * MARK);
    println!("141 steps without incidence · 426 independent reconstructions at C · first retained prefixes 785 and 821")
}
