//! A separate determination of the four traces. Temperatures here are
//! directional values, never a mean and a bias. Solve the equations of
//! motion by bisection. No reported trajectory drives this calculation.
use super::{near, table, Row};

const H: f64 = 1. / 128.;
const N: usize = 192;
const CENTRE: usize = 1;
const DOSE: f64 = 7.212178426156771 * 7.212178426156771 / 16.;
const CAP: f64 = 465. / 64.;

#[derive(Default, Clone, Copy)]
struct Head {
    y: f64,
    v: f64,
    e: f64,
    skin: f64,
    back: f64,
}
#[derive(Default, Clone, Copy)]
struct Price {
    force: f64,
    limit: f64,
    slide: f64,
    dry: f64,
    loss: f64,
}
impl Head {
    fn limit(self, centre: bool) -> f64 {
        let (level, w) = if centre { (CAP, 15.) } else { (16., 3.) };
        level / (1. + w * self.skin / (1. + self.skin))
    }
    fn update(&mut self, centre: bool, drive: f64, h: f64) -> Price {
        let m = if centre { 8. } else { 1. };
        let drag = if centre { 2.5 } else { 1.5 };
        let limit = self.limit(centre);
        let r = if centre {
            0.5
        } else {
            0.5 + 7.5 * self.skin / (1. + self.skin)
        };
        let free = |v: f64| (self.e + h * v) / (1. + h * r);
        let residual = |v: f64| {
            let contact = (4. * free(v)).clamp(-limit, limit);
            m * (v - self.v) + h * (drag * v + self.y + 0.5 * h * v + contact - drive)
        };
        let (mut lo, mut hi) = (-32., 32.);
        assert!(residual(lo) < 0. && residual(hi) > 0.);
        for _ in 0..72 {
            let x = 0.5 * (lo + hi);
            let d = residual(x);
            if d == 0. {
                lo = x;
                hi = x;
                break;
            }
            if d < 0. {
                lo = x;
            } else {
                hi = x;
            }
        }
        let v = 0.5 * (lo + hi);
        let force = (4. * free(v)).clamp(-limit, limit);
        let e = force / 4.;
        let slide = if force.abs() < limit {
            0.
        } else {
            self.e + h * v - e - h * r * e
        };
        let dry = (slide * force).abs();
        let loss = 0.5 * m * (v - self.v).powi(2) + 2. * (self.e - e).powi(2);
        let skin = 8. * self.skin + dry + h * r * e * force;
        let back = 64. * self.back + 0.5 * h * v * v;
        // Solve [8+h,-h;-h,64+h] T = energies. Deposit the integration
        // loss in the backing afterwards, as specified in the closure.
        let det = 512. + 72. * h;
        self.skin = ((64. + h) * skin + h * back) / det;
        self.back = ((8. + h) * back + h * skin) / det + loss / 64.;
        self.y += h * v;
        self.v = v;
        self.e = e;
        Price {
            force,
            limit,
            slide,
            dry,
            loss,
        }
    }
}
#[derive(Default, Clone, Copy)]
struct Section {
    out: [f64; 2],
    delay: [f64; 2],
    heat: [f64; 2],
    strain: f64,
}
impl Section {
    fn temp(self) -> f64 {
        0.5 * (self.heat[0] + self.heat[1])
    }
    fn flux(self) -> f64 {
        0.5 * (self.heat[0] - self.heat[1])
    }
    fn solve(self, x: f64, y: f64, h: f64) -> Self {
        let mut next = self;
        let s = x - y;
        let rate = (1. + 16. * self.temp()) / (16. * (1. + self.temp()));
        let relaxed = s * (1. - h * rate) / (1. + h * rate);
        let deposited = s * s - relaxed * relaxed;
        next.strain = (0.25 * self.strain + h * s) / (0.25 + h);
        let stretch =
            self.temp() / (4. + 4. * self.temp()) - next.strain / (8. + 8. * next.strain.abs());
        let a = 1. / (1. + stretch) - 1.;
        let b = (1. - a * a).sqrt();
        let alpha = h / (2. * (1. + h));
        for i in 0..2 {
            let incoming = 0.5 * (x + y + if i == 0 { relaxed } else { -relaxed });
            next.out[i] = incoming * a + self.delay[i] * b;
            next.delay[i] = incoming * b - self.delay[i] * a;
            next.heat[i] = (1. - alpha) * self.heat[i] + alpha * self.heat[1 - i] + deposited;
        }
        next
    }
}

#[derive(Clone)]
struct World<const WIDTH: usize> {
    heads: [Head; 3],
    arm: [Vec<Section>; 2],
    bank: Vec<Section>,
    net: [f64; 2],
    defect: f64,
    dry: f64,
}
impl<const WIDTH: usize> World<WIDTH> {
    fn new(c: f64) -> Self {
        let heads = [-1., 0., c].map(|v| Head {
            y: 4. * v,
            e: -v,
            ..Default::default()
        });
        let bank = vec![Section::default(); WIDTH];
        Self {
            heads,
            arm: [bank.clone(), bank.clone()],
            bank,
            net: [0.; 2],
            defect: 0.,
            dry: 0.,
        }
    }
    fn prepare(&mut self, branch: &str) {
        self.net = [0.; 2];
        self.defect = 0.;
        self.dry = 0.;
        if matches!(branch, "flat" | "current") {
            let t = 20. / 222.;
            self.heads = [Head {
                skin: t,
                back: t,
                ..Default::default()
            }; 3];
            for cell in self.arm.iter_mut().flatten() {
                let j = if branch == "current" { cell.flux() } else { 0. };
                *cell = Section {
                    heat: [t + j, t - j],
                    ..Default::default()
                };
            }
        }
    }
    fn ask(&mut self) {
        self.heads[1].v = self.heads[1].v.hypot((DOSE / 4.).sqrt());
    }
    fn tick(&mut self) -> Price {
        let h = 1.5 / WIDTH as f64;
        let [l, r] = self.arm.each_ref().map(|a| a[WIDTH - 1].out[0]);
        let [a, c] = self.arm.each_ref().map(|a| a[0].out[1]);
        let mut centre = Price::default();
        for (i, d) in [a, l - r, c].into_iter().enumerate() {
            let p = self.heads[i].update(i == CENTRE, 4. * d, h);
            self.defect += p.loss;
            if i == 1 {
                centre = p;
                self.dry += p.dry;
            }
        }
        let [u, v, w] = self.heads.map(|x| 0.5 * x.v);
        let mut skin = [0.; 3];
        for (road, [outer, inner]) in [[u - a, r + v], [w - c, l - v]].into_iter().enumerate() {
            let end = 2 * road;
            let arm = &mut self.arm[road];
            for j in 0..WIDTH {
                let x = if j > 0 { arm[j - 1].out[0] } else { outer };
                let y = if j + 1 < WIDTH {
                    arm[j + 1].out[1]
                } else {
                    inner
                };
                self.bank[j] = arm[j].solve(x, y, h);
            }
            // Move half the directional energy at every face into the
            // neighbour. Both end receipts use the skin before streaming.
            for (j, target) in arm.iter_mut().enumerate() {
                let p = if j == 0 {
                    self.heads[end].skin
                } else {
                    self.bank[j - 1].heat[0]
                };
                let m = if j + 1 == WIDTH {
                    self.heads[1].skin
                } else {
                    self.bank[j + 1].heat[1]
                };
                *target = self.bank[j];
                target.heat[0] = 0.5 * (target.heat[0] + p);
                target.heat[1] = 0.5 * (target.heat[1] + m);
            }
            let q = 0.5 * h * (self.bank[WIDTH - 1].heat[0] - self.heads[1].skin);
            self.net[road] += q;
            skin[1] += q;
            skin[end] += 0.5 * h * (self.bank[0].heat[1] - self.heads[end].skin);
        }
        for (x, amount) in self.heads.iter_mut().zip(skin) {
            x.skin += amount / 8.;
        }
        centre
    }
    fn compare(&self, p: Price, r: &Row) {
        let h = 1.5 / WIDTH as f64;
        for (i, name) in ["a", "b", "c"].into_iter().enumerate() {
            near(self.heads[i].skin, r.f(&format!("skin_{name}")));
            near(self.heads[i].back, r.f(&format!("body_{name}")));
        }
        let x = self.heads[1];
        for (name, val) in [
            ("y", x.y),
            ("v", x.v),
            ("e", x.e),
            ("dry", self.dry),
            ("loss", self.defect),
            ("force", p.force),
            ("limit", p.limit),
            ("slide", p.slide),
            ("heat_a", self.net[0]),
            ("heat_c", self.net[1]),
        ] {
            near(r.f(name), val);
        }
        let mut thermal = 0.;
        let mut motion = 0.;
        let mut low = f64::INFINITY;
        let mut high = 0_f64;
        let mut bias = 0_f64;
        let mut sum = 0.;
        let mut sample = |t: f64, c: f64| {
            thermal += t * c;
            low = low.min(t);
            high = high.max(t);
            sum += c * t * t;
        };
        for (i, x) in self.heads.iter().enumerate() {
            sample(x.skin, 8.);
            sample(x.back, 64.);
            let m = if i == 1 { 8. } else { 1. };
            motion += 0.5 * (m * x.v * x.v + x.y * x.y + 4. * x.e * x.e);
        }
        let mut extra = 0.;
        for cell in self.arm.iter().flatten() {
            sample(cell.temp(), 2. * h);
            bias = bias.max(cell.flux().abs());
            extra += 2. * h * cell.flux().powi(2);
            motion += 4.
                * h
                * cell
                    .out
                    .iter()
                    .chain(cell.delay.iter())
                    .map(|v| v * v)
                    .sum::<f64>();
        }
        near(r.f("motion"), motion);
        near(r.f("heat"), thermal);
        near(r.f("span"), high - low);
        near(r.f("bias"), bias);
        near(
            r.f("rms").powi(2),
            (sum + extra) / 222. - (thermal / 222.).powi(2),
        );
    }
}

/// Evolve the signed difference on its own near zero. This exposes
/// leading arrivals lost when two temperatures near 20/222 are subtracted.
fn signed_front(prepared: &[World<N>]) {
    let alpha = H / (2. * (1. + H));
    for r in table("front").iter().filter(|r| r.u("q") == 2) {
        let mut d = [[[0.; 2]; N]; 2];
        let mut next = d;
        for (i, line) in d.iter_mut().enumerate() {
            for (j, v) in line.iter_mut().take(N - r.u("cells")).enumerate() {
                let j0 = prepared[0].arm[i][j].flux();
                let j1 = prepared[1].arm[i][j].flux();
                let contrast = r.f("sign") * (j0 - j1);
                *v = [contrast, -contrast];
            }
        }
        let mut skin = [0.; 3];
        let mut back = [0.; 3];
        let mut first = 0;
        let mut sensed = 0;
        for n in 1..=1024 {
            for (s, b) in skin.iter_mut().zip(&mut back) {
                let flow = H * (*s - *b) / (1. + H * (1. / 8. + 1. / 64.));
                *s -= flow / 8.;
                *b += flow / 64.;
            }
            let mut new_skin = skin;
            for (i, line) in d.iter().enumerate() {
                let mut plus = skin[2 * i];
                let scatter =
                    |[p, m]: [f64; 2]| [(1. - alpha) * p + alpha * m, (1. - alpha) * m + alpha * p];
                for j in 0..N {
                    let [a, b] = scatter(line[j]);
                    let minus = if j + 1 == N {
                        skin[1]
                    } else {
                        scatter(line[j + 1])[1]
                    };
                    next[i][j] = [0.5 * (a + plus), 0.5 * (b + minus)];
                    plus = a;
                }
                new_skin[2 * i] += H / 16. * (scatter(line[0])[1] - skin[2 * i]);
                new_skin[1] += H / 16. * (plus - skin[1]);
            }
            std::mem::swap(&mut d, &mut next);
            skin = new_skin;
            if first == 0 && skin[1] != 0. {
                first = n;
                let leading = r.f("predicted");
                assert!((skin[1] - leading).abs() <= leading.abs() * 1e-9);
            }
            if sensed == 0 && skin[1].abs() > 1e-6 {
                sensed = n;
            }
            if n == 256 {
                near(skin[1], r.f("gap2"));
            }
        }
        assert_eq!(first, r.u("cone"));
        assert_eq!(sensed, r.u("sensitive"));
        near(skin[1], r.f("gap8"));
    }
}
pub fn check() {
    let mut old = vec![];
    let traces = table("trace");
    let maps = table("profiles");
    let mut records = traces.iter().peekable();
    let mut groups = maps.iter().peekable();
    for c in [-1, 1] {
        let mut prepared = World::<N>::new(c as f64);
        for _ in 0..8192 {
            prepared.tick();
        }
        old.push(prepared.clone());
        for branch in ["wait", "read", "flat", "current"] {
            let mut w = prepared.clone();
            w.prepare(branch);
            let predicts = |r: &Row, n: usize| {
                r.is("branch", branch) && r.i("a") == -1 && r.i("c") == c && r.u("n") == n
            };
            for n in 0..=16384 {
                let p = if n > 0 {
                    w.tick()
                } else {
                    let x = w.heads[1];
                    Price {
                        force: 4. * x.e,
                        limit: x.limit(true),
                        ..Default::default()
                    }
                };
                if n == 8192 || (branch != "wait" && n == 0) {
                    w.ask();
                }
                if records.peek().is_some_and(|r| predicts(r, n)) {
                    w.compare(p, records.next().unwrap());
                }
                if groups.peek().is_some_and(|r| predicts(r, n)) {
                    for i in 0..2 {
                        for (bin, cells) in w.arm[i].chunks_exact(8).enumerate() {
                            let r = groups.next().unwrap();
                            assert!(predicts(r, n) && r.u("arm") == i && r.u("bin") == bin);
                            near(
                                r.f("temperature"),
                                cells.iter().map(|x| x.temp()).sum::<f64>() / 8.,
                            );
                            near(
                                r.f("bias"),
                                cells.iter().map(|x| x.flux()).sum::<f64>() / 8.,
                            );
                        }
                    }
                }
            }
        }
    }
    signed_front(&old);
    assert!(records.next().is_none() && groups.next().is_none());
    println!(
        "Independent trajectories agree at {} contact records and {} spatial groups.",
        traces.len(),
        maps.len()
    );
}

/// Independently regenerate the exceptional mesh-8 history, including
/// the donor and every unobserved cell. Only the comparisons read CSV.
pub fn exception() {
    const GRID: usize = 96 * 8;
    const RATE: usize = 64 * 8;
    let histories = [-1., 1.].map(|c| {
        let mut w = World::<GRID>::new(c);
        for _ in 0..64 * RATE {
            w.tick();
        }
        w.ask();
        for _ in 0..64 * RATE {
            w.tick();
        }
        assert_eq!(w.dry, 0.);
        w
    });
    let swaps = table("swap");
    let mut rest = histories[1].clone();
    let energy = rest
        .heads
        .iter()
        .map(|b| 8. * b.skin + 64. * b.back)
        .sum::<f64>()
        + rest
            .arm
            .iter()
            .flatten()
            .map(|s| s.heat[0] + s.heat[1])
            .sum::<f64>()
            / (RATE as f64);
    let top = (20. + DOSE - energy) / 222.;
    for head in &mut rest.heads {
        *head = Head {
            skin: head.skin + top,
            back: head.back + top,
            ..Head::default()
        };
    }
    for x in rest.arm.iter_mut().flatten() {
        *x = Section {
            heat: x.heat.map(|u| u + top),
            ..Section::default()
        };
    }
    let skin = histories[0].heads[1].skin;
    let transfer = 8. * (skin - rest.heads[1].skin);
    let mut remote = rest.clone();
    remote.heads[1].skin = skin;
    for i in [0, 2] {
        remote.heads[i].back -= transfer / 128.;
    }
    let mut local = rest;
    local.heads[1].skin = skin;
    local.heads[1].back -= transfer / 64.;
    for (mut w, mode) in [(remote, "both"), (local, "local")] {
        w.ask();
        let mut first = 0;
        let mut peak = 0_f64;
        for n in 1..=32 * RATE {
            let x = w.tick();
            if first == 0 && x.slide != 0. {
                first = n;
            }
            peak = peak.max(x.force.abs() * CAP / x.limit);
        }
        let r = super::one(&swaps, |r| {
            r.u("q") == 8 && r.i("a") == -1 && r.i("c") == 1 && r.is("control", mode)
        });
        near(r.f("temperature"), skin);
        near(r.f("skin_change"), transfer);
        near(r.f("dry"), w.dry);
        near(r.f("peak"), peak);
        assert_eq!(r.u("first"), first);
        println!(
            "Independent mesh 8, {mode}. First step {first}, dry work {:.10}.",
            w.dry
        );
    }
}
