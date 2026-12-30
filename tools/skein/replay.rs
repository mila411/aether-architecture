//! A second implementation for two cuts through the chamber.
//! No observed velocity is used as a drive. Solve the scalar momentum
//! residual by bisection, move both travelling fields out of place,
//! charge heat by the difference of the two shear energies and solve
//! the two thermal balances as a 2 x 2 system.
use super::{close, one, table, Row, KICK};

#[derive(Clone, Copy, Default)]
struct Site {
    f: f64,
    g: f64,
    p: f64,
    r: f64,
    z: f64,
    heat: f64,
}
impl Site {
    fn norm(self) -> f64 {
        self.f * self.f + self.g * self.g + self.p * self.p + self.r * self.r
    }
}
#[derive(Clone, Copy)]
enum Travel {
    Lag,
    Cold,
    Hot(f64),
}
#[derive(Clone)]
struct Line {
    law: Travel,
    now: Vec<Site>,
    next: Vec<Site>,
}
impl Line {
    fn new(q: usize, law: Travel) -> Self {
        let n = 96 * q;
        Self {
            law,
            now: vec![
                Site {
                    heat: if matches!(law, Travel::Hot(_)) {
                        1.
                    } else {
                        0.
                    },
                    ..Site::default()
                };
                n
            ],
            next: vec![Site::default(); n],
        }
    }
    fn incident(&self) -> (f64, f64) {
        (self.now[0].g, self.now.last().unwrap().f)
    }
    fn shift(&mut self, h: f64, left: f64, right: f64) -> f64 {
        let mut stretch = 0.;
        for (i, s) in self.now.iter().enumerate() {
            let f = if i > 0 { self.now[i - 1].f } else { left };
            let g = self.now.get(i + 1).map_or(right, |v| v.g);
            let theta = s.heat / (1. + s.heat);
            let x = match self.law {
                Travel::Cold => h / 16.,
                _ => h * (1. + 15. * theta) / 16.,
            };
            let z = if matches!(self.law, Travel::Lag) {
                (0.25 * s.z + h * (f - g)) / (0.25 + h)
            } else {
                0.
            };
            let length = match self.law {
                Travel::Cold => 0.,
                Travel::Hot(t) => t * theta,
                Travel::Lag => theta / 4. - z / (8. + 8. * z.abs()),
            };
            stretch += 2. * h * length;
            let stress = (f - g) * (1. - x) / (1. + x);
            let sum = f + g;
            let u = (sum + stress) / 2.;
            let v = (sum - stress) / 2.;
            let root = (1. + 2. * length).sqrt();
            self.next[i] = Site {
                f: (root * s.p - length * u) / (1. + length),
                g: (root * s.r - length * v) / (1. + length),
                p: (root * u + length * s.p) / (1. + length),
                r: (root * v + length * s.r) / (1. + length),
                z,
                heat: s.heat + (f - g).powi(2) - stress.powi(2),
            }
        }
        std::mem::swap(&mut self.now, &mut self.next);
        stretch
    }
}

#[derive(Clone, Copy, Default)]
struct Body {
    y: f64,
    v: f64,
    e: f64,
    skin: f64,
    body: f64,
}
#[derive(Clone, Copy)]
struct Pad {
    mass: f64,
    rate: f64,
    weak: f64,
    cap: f64,
}
const LIGHT: Pad = Pad {
    mass: 1.,
    rate: 15.,
    weak: 3.,
    cap: 16.,
};
const MILD: Pad = Pad {
    mass: 8.,
    rate: 0.25,
    weak: 0.25,
    cap: 7.0625,
};
const STRONG: Pad = Pad {
    mass: 8.,
    rate: 15.,
    weak: 3.,
    cap: 7.0625,
};
struct Cost {
    slide: f64,
    limit: f64,
    loss: f64,
}
impl Body {
    fn energy(self, p: Pad) -> f64 {
        0.5 * (self.y * self.y + p.mass * self.v * self.v + 4. * self.e * self.e)
            + self.skin
            + self.body
    }
    fn update(&mut self, p: Pad, h: f64, port: f64, drive: f64) -> Cost {
        let theta = self.skin / (8. + self.skin);
        let relax = h * 0.5 * (1. + p.rate * theta);
        let limit = p.cap / (1. + p.weak * theta);
        let force = |v: f64| (4. * (self.e + h * v) / (1. + relax)).clamp(-limit, limit);
        let residual = |v: f64| {
            p.mass * (v - self.v) + h * ((0.5 + port) * v + self.y + h * v / 2. + force(v) - drive)
        };
        let (mut lo, mut hi) = (-16., 16.);
        assert!(residual(lo) < 0. && residual(hi) > 0.);
        for _ in 0..60 {
            let v = (hi + lo) / 2.;
            if residual(v) > 0. {
                hi = v
            } else {
                lo = v
            }
        }
        let v = (hi + lo) / 2.;
        let e = force(v) / 4.;
        let delta = self.e + h * v - e;
        let slide = if force(v).abs() == limit {
            delta - relax * e
        } else {
            0.
        };
        if slide != 0. {
            assert!(slide * e >= -1e-13)
        }
        let loss = (p.mass * (v - self.v).powi(2) + 4. * (e - self.e).powi(2)) / 2.;
        let s = self.skin + 4. * e * delta;
        let b = self.body + 0.5 * h * v * v;
        let g = h / 8.;
        let k = h / 64.;
        let det = 1. + g + k;
        *self = Self {
            y: self.y + h * v,
            v,
            e,
            skin: ((1. + k) * s + k * b) / det,
            body: (g * s + (1. + g) * b) / det,
        };
        Cost { slide, limit, loss }
    }
}

#[derive(Clone)]
struct World {
    h: f64,
    x: [Body; 3],
    left: Line,
    right: Line,
    pad: Pad,
    lost: f64,
}
struct Tick {
    ab: f64,
    cb: f64,
    stretch: f64,
    b: Cost,
}
impl World {
    fn energy(&self) -> f64 {
        self.lost
            + self
                .x
                .into_iter()
                .zip([LIGHT, self.pad, LIGHT])
                .map(|(x, p)| x.energy(p))
                .sum::<f64>()
            + 2. * self.h
                * self
                    .left
                    .now
                    .iter()
                    .chain(&self.right.now)
                    .map(|s| s.heat + 2. * s.norm())
                    .sum::<f64>()
    }
    fn step(&mut self) -> Tick {
        let (ba, ab) = self.left.incident();
        let (bc, cb) = self.right.incident();
        let h = self.h;
        let a = self.x[0].update(LIGHT, h, 1., 4. * ba);
        let b = self.x[1].update(self.pad, h, 2., 4. * (ab - cb));
        let c = self.x[2].update(LIGHT, h, 1., 4. * bc);
        self.lost += a.loss + b.loss + c.loss;
        self.left
            .shift(h, self.x[0].v / 2. - ba, cb + self.x[1].v / 2.);
        let stretch = self
            .right
            .shift(h, self.x[2].v / 2. - bc, ab - self.x[1].v / 2.);
        Tick { ab, cb, stretch, b }
    }
    fn prepared(sign: f64) -> Self {
        Self {
            h: 1. / 128.,
            x: [
                Body {
                    y: -4.,
                    e: 1.,
                    ..Body::default()
                },
                Body::default(),
                Body {
                    y: 4. * sign,
                    e: -sign,
                    ..Body::default()
                },
            ],
            left: Line::new(2, Travel::Lag),
            right: Line::new(2, Travel::Lag),
            pad: MILD,
            lost: 0.,
        }
    }
    fn length(q: usize, swell: f64, speed: f64) -> Self {
        let mut x = [Body::default(); 3];
        x[1].v = speed;
        x[1].skin = 2.;
        Self {
            h: 1. / (64 * q) as f64,
            x,
            left: Line::new(q, Travel::Cold),
            right: Line::new(q, Travel::Hot(swell)),
            pad: Pad { rate: 0., ..LIGHT },
            lost: 0.,
        }
    }
}

fn compare(w: &World, id: usize, rows: &[Row], frame: &[Row]) -> World {
    let mut w = w.clone();
    let mut cloth = frame.iter().filter(|r| r.u("id") == id).peekable();
    let before = w.energy();
    let mut frame_count = 0;
    let n = if id < 2 { 8192 } else { 4096 };
    let mut history = rows.iter().filter(|r| r.u("id") == id);
    let mut first = None;
    let mut dry = 0.;
    for t in 0..=n {
        if t > 0 {
            let row = history.next().unwrap();
            assert_eq!(row.u("n"), t);
            let u = w.step();
            let [a, b, c] = w.x;
            for (key, value) in [
                ("va", a.v),
                ("vb", b.v),
                ("vc", c.v),
                ("hand", b.y),
                ("e", b.e),
                ("skin", b.skin),
                ("body", b.body),
                ("ab", u.ab),
                ("cb", u.cb),
                ("force", 4. * b.e),
                ("limit", u.b.limit),
                ("slip", u.b.slide),
            ] {
                close(value, row.f(key), 1e-10)
            }
            if u.b.slide != 0. {
                first.get_or_insert(t);
                dry += u.b.limit * u.b.slide.abs();
            }
        }
        if t % 128 == 0 {
            close(w.energy(), before, 1e-9)
        }
        if cloth.peek().is_some_and(|x| x.u("n") == t) {
            frame_count += 1;
            for (road, line) in [&w.left, &w.right].into_iter().enumerate() {
                for (group, sites) in line.now.chunks_exact(8).enumerate() {
                    let row = cloth.next().unwrap();
                    assert_eq!(
                        (row.u("n"), row.u("road"), row.u("group")),
                        (t, road, group)
                    );
                    let mut sum = [0.; 4];
                    for s in sites {
                        sum[0] += s.heat;
                        sum[1] += (s.f + s.p - s.r - s.g) * 0.5;
                        sum[2] += 2. * s.norm();
                        sum[3] += s.z;
                    }
                    for (key, x) in ["heat", "strain", "energy", "response"]
                        .into_iter()
                        .zip(sum)
                    {
                        close(x / 8., row.f(key), 5.1e-9)
                    }
                }
            }
        }
    }
    assert!(history.next().is_none() && cloth.next().is_none());
    assert_eq!(frame_count, if id < 2 { 89 } else { 65 });
    if id < 2 {
        assert!(first.is_none())
    } else {
        let file = table("press");
        let x = one(&file, |r| {
            r.u("q") == 2
                && r.is("law", "lag")
                && r.i("a") == -1
                && r.i("c") == if id < 4 { -1 } else { 1 }
                && r.is("writer", "Mild")
                && r.is("reader", if id % 2 == 0 { "Mild" } else { "Strong" })
                && r.is("dose", "same")
                && r.is("keep", "Whole")
        });
        assert_eq!(first.map_or(-1, |s| s as i64), x.i("slip"));
        close(dry, x.f("dry"), 1e-10);
        close(w.energy() - 20., x.f("work"), 1e-9);
    }
    w
}

fn packet() {
    let packets = table("packet");
    let hands = table("hands");
    let cases = table("sight");
    for q in [2, 4] {
        let source = one(&cases, |r| {
            r.u("q") == q
                && r.f("swell") == 0.375
                && r.f("speed") == 5.4375
                && r.u("prefix") == 128 * q
        });
        let id = source.u("id");
        let mut road = World::length(q, 0.375, source.f("speed"));
        let bare = road.clone();
        let mut skin = World::length(q, 0., source.f("speed"));
        let plain = skin.clone();
        skin.pad = LIGHT;
        skin.x[0].v = (2. * source.f("extra")).sqrt();
        let mut k = 0;
        for r in packets.iter().filter(|r| r.u("id") == id) {
            assert_eq!(r.u("section"), k);
            road.left.now[k].f = r.f("out");
            road.left.now[k].p = r.f("inside");
            k += 1;
        }
        assert_eq!(k, q * 96);
        let mut fixed = road.clone();
        fixed.right.law = Travel::Hot(0.);
        close(road.energy(), skin.energy(), 1e-11);
        close(road.energy(), source.f("start"), 1e-11);
        let mut worlds = [skin, road, bare, fixed, plain];
        let origins = worlds.each_ref().map(World::energy);
        let mut n = 0;
        for r in hands.iter().filter(|r| r.u("id") == id) {
            n += 1;
            assert_eq!(n, r.u("n"));
            let [s, l, _, _, _] = worlds.each_mut().map(World::step);
            let [a, b, c, d, e] = worlds.each_ref().map(|w| w.x[1]);
            for (k, v) in [
                ("y0", a.y),
                ("y1", b.y),
                ("v0", a.v),
                ("v1", b.v),
                ("e0", a.e),
                ("e1", b.e),
                ("h0", a.skin + a.body),
                ("h1", b.skin + b.body),
                ("drive0", 4. * (s.ab - s.cb)),
                ("drive1", 4. * (l.ab - l.cb)),
                ("stretch", l.stretch),
                ("clean", c.y),
                ("fixed", d.y),
                ("plain", e.y),
            ] {
                close(v, r.f(k), 1e-10)
            }
            if n <= source.u("prefix") {
                close(a.y, b.y, 2e-12);
                close(a.v, b.v, 2e-12);
            } else if n == source.u("prefix") + 1 {
                assert!((a.y - b.y).abs() > 1e-9)
            }
        }
        assert_eq!(n, 192 * q);
        for (w, cost) in worlds.iter().zip(origins) {
            close(w.energy(), cost, 1e-9)
        }
    }
}

// A direct test of the critical-load prediction. Work is assigned to the
// final speed, with no velocity, force, or slip time taken from the CSV.
fn push(w: &World, work: f64) -> World {
    let mut c = w.clone();
    c.x[1].v = (c.x[1].v.powi(2) + 2. * work / c.pad.mass).sqrt();
    close(c.energy() - w.energy(), work, 1e-10);
    c
}
fn observe(w: &mut World, duration: usize) -> (i64, f64, f64) {
    let mut first = -1;
    let mut dry = 0.;
    let mut peak = 0_f64;
    let energy = w.energy();
    for n in 1..=duration * 128 {
        let t = w.step();
        peak = peak.max(4. * w.x[1].e.abs() * w.pad.cap / t.b.limit);
        if t.b.slide != 0. {
            if first < 0 {
                first = n as i64;
            }
            dry += t.b.slide.abs() * t.b.limit;
        }
    }
    close(w.energy(), energy, 1e-9);
    (first, dry, peak)
}
fn trial(w: &World, r: &Row) -> World {
    let mut c = push(w, 0.5 * KICK * KICK);
    close(c.x[1].v - w.x[1].v, r.f("speed"), 1e-10);
    let (date, dry, peak) = observe(&mut c, 64);
    assert_eq!(date, r.i("slip"));
    close(dry, r.f("dry"), 1e-10);
    close(peak / c.pad.cap, r.f("peak"), 1e-10);
    close(c.energy() - c.lost, r.f("after"), 1e-9);
    c
}
fn caps() {
    let again = table("again");
    let margins = table("margin");
    let mut checked = 0;
    for sign in [-1, 1] {
        for (reader, pad) in [("Mild", MILD), ("Strong", STRONG)] {
            let mut fresh = World::prepared(sign as f64);
            fresh.pad = pad;
            let (date, _, pre) = observe(&mut fresh, 64);
            assert_eq!(date, -1);
            let mut wait = fresh.clone();
            assert_eq!(observe(&mut wait, 64).0, -1);
            let row = |scene: &str| {
                one(&again, |r| {
                    r.u("q") == 2
                        && r.i("a") == -1
                        && r.i("c") == sign
                        && r.is("reader", reader)
                        && r.is("scene", scene)
                })
            };
            let used = trial(&fresh, row("first"));
            trial(&wait, row("wait"));
            trial(&used, row("twice"));
            for pm in [950, 990, 995, 1000, 1005, 1015, 1050] {
                let r = one(&margins, |r| {
                    r.u("q") == 2
                        && r.i("c") == sign
                        && r.is("reader", reader)
                        && r.u("permille") == pm
                });
                close(pre, r.f("pre_peak"), 1e-10);
                let p = push(&fresh, 0.5 * KICK * KICK * (pm as f64 / 1000.));
                let mut free = p.clone();
                free.pad.cap = 64.;
                let (date, _, critical) = observe(&mut free, r.u("time"));
                assert_eq!(date, -1);
                close(critical, r.f("threshold"), 1e-10);
                // Both bracketing caps would also leave the writing unchanged.
                for cap in [critical - 1e-5, critical + 1e-5, pad.cap] {
                    assert!(cap > pre);
                    let mut test = p.clone();
                    test.pad.cap = cap;
                    let (date, dry, _) = observe(&mut test, r.u("time"));
                    assert_eq!(date > 0, cap < critical);
                    assert_eq!(dry > 0., cap < critical);
                }
                checked += 1;
            }
        }
    }
    assert_eq!(checked, 28);
    println!("Independent press · 12 reads, 28 first-slip thresholds and 84 cap tests");
}

pub fn check() {
    let first = table("release");
    let second = table("answer");
    let carpet = table("carpet");
    for (id, c) in [-1., 1.].into_iter().enumerate() {
        let mut w = compare(&World::prepared(c), id, &first, &carpet);
        w.x[1].v += KICK / (8.0_f64).sqrt();
        for (k, pad) in [MILD, STRONG].into_iter().enumerate() {
            w.pad = pad;
            compare(&w, 2 + id * 2 + k, &second, &carpet);
        }
    }
    packet();
    caps();
    println!("Independent replay · 32,768 steps, 21,024 spatial groups and 1,152 five-way optical comparisons");
}
