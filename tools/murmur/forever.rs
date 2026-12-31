#![forbid(unsafe_code)]
//! Independent fixed-point check for the standard 32-step apparatus.
//! No simulator, trigonometric library, random numbers or CSV input.
//! Physical speed and ordinary (unscaled) elongation, one input speed
//! unit per end. See BOUND.md for the norm enclosure and exact inequality.
const Q: i128 = 1 << 52;
const MICRO: i128 = 1_000_000;
const SIZE: usize = 232;
const B: usize = 4;
const LOAD: usize = 9;
const DEGREE: usize = 12;
const STRIDE: usize = 80;
const HORIZON: usize = 4096;
type Body = [i128; 2]; // unscaled stretch and speed, both in units 1/Q
type Motion = [Body; SIZE];

struct Site {
    mass4: i128,
    k: i128,
    parent: Option<usize>,
    half: bool,
}
impl Site {
    fn new(mass4: i128, k: i128, parent: Option<usize>, half: bool) -> Self {
        Self {
            mass4,
            k,
            parent,
            half,
        }
    }
}
struct Star {
    index: usize,
    children: Vec<usize>,
    rate: i128,
    cos: i128,
    sinc: i128,
    bend: i128,
}

fn coefficient(alpha: i128, start: i128) -> i128 {
    assert!((0..=Q / 32).contains(&alpha));
    let mut term = if start == 2 { Q / 2 } else { Q };
    let mut value = term;
    for n in 1..=8 {
        let j = start + 2 * n;
        term = term * alpha / Q / (j * (j - 1));
        value += if n % 2 == 0 { term } else { -term };
    }
    value
}
struct Bench {
    sites: Vec<Site>,
    turns: [Vec<Star>; 2],
    start: Vec<usize>,
}
impl Bench {
    fn new() -> Self {
        let mut sites = vec![
            Site::new(4, 8, Some(1), true),
            Site::new(4, 4, Some(2), false),
            Site::new(4, 4, Some(3), true),
            Site::new(4, 8, Some(B), false),
            Site::new(32, 1, None, true),
            Site::new(4, 8, Some(B), false),
            Site::new(4, 4, Some(5), true),
            Site::new(4, 4, Some(6), false),
            Site::new(4, 8, Some(7), true),
            Site::new(4, 1, Some(B), false),
        ];
        let mut start = vec![];
        for i in 0..9 {
            start.push(sites.len());
            let mut parent = i;
            for _ in 0..if i % 4 == 0 { 72 } else { 1 } {
                sites.push(Site::new(1, 4, Some(parent), !sites[parent].half));
                parent = sites.len() - 1;
            }
        }
        start.push(sites.len());
        assert_eq!(sites.len(), SIZE);
        let mut turns = [vec![], vec![]];
        for (i, site) in sites.iter().enumerate() {
            let children: Vec<_> = (0..SIZE).filter(|&j| sites[j].parent == Some(i)).collect();
            let rate = if site.half { 64 } else { 32 };
            let k = site.k + children.iter().map(|&j| sites[j].k).sum::<i128>();
            assert!(k <= 22);
            let alpha = 4 * Q * k / (site.mass4 * rate * rate);
            turns[usize::from(!site.half)].push(Star {
                index: i,
                children,
                rate,
                cos: coefficient(alpha, 0),
                sinc: coefficient(alpha, 1),
                bend: coefficient(alpha, 2),
            });
        }
        Self {
            sites,
            turns,
            start,
        }
    }
    fn run(&self, z: &mut Motion, n: usize) {
        for _ in 0..n {
            for pass in [0, 1, 0] {
                for turn in &self.turns[pass] {
                    let i = turn.index;
                    let site = &self.sites[i];
                    let mut f = -site.k * z[i][0];
                    for &j in &turn.children {
                        f += self.sites[j].k * z[j][0];
                    }
                    let v = z[i][1];
                    let den = site.mass4 * turn.rate;
                    let dx = (turn.sinc * v + 4 * turn.bend * f / den) / (Q * turn.rate);
                    z[i][1] = (turn.cos * v + 4 * turn.sinc * f / den) / Q;
                    z[i][0] += dx;
                    for &j in &turn.children {
                        z[j][0] -= dx;
                    }
                }
            }
        }
    }
    /// Upper norm in millionths. The final extra unit encloses the
    /// accumulated error of the entire construction of this vector.
    fn norm(&self, z: &Motion) -> i128 {
        let n = self
            .sites
            .iter()
            .zip(z)
            .map(|(s, [x, v])| s.mass4 * v * v + 4 * s.k * x * x)
            .sum::<i128>();
        (n.isqrt() + 1) * MICRO / (2 * Q) + 2
    }
    fn initial(&self, like: bool) -> Motion {
        let mut z = [[0; 2]; SIZE];
        z[0][1] = Q;
        z[8][1] = if like { Q } else { -Q };
        self.run(&mut z, 1024);
        z[..10].fill([0; 2]);
        z
    }
    fn piece(&self, z: &Motion, i: usize) -> Motion {
        let mut x = [[0; 2]; SIZE];
        let r = self.start[i]..self.start[i + 1];
        x[r.clone()].copy_from_slice(&z[r]);
        x
    }
    /// P=(I+U^80)/2, M=(I-U^80)/2. Produce the thirteen norm
    /// enclosures for P^(12-j) M^j. These factors commute exactly.
    fn split(&self, z: Motion) -> Vec<i128> {
        let mut row = vec![z];
        for _ in 0..DEGREE {
            let mut next = Vec::new();
            let last = row.len() - 1;
            for (j, a) in row.into_iter().enumerate() {
                let mut b = a;
                self.run(&mut b, STRIDE);
                for sign in [1, -1] {
                    if sign < 0 && j != last {
                        continue;
                    }
                    let c = std::array::from_fn(|i| {
                        std::array::from_fn(|m| (a[i][m] + sign * b[i][m]) / 2)
                    });
                    next.push(c);
                }
            }
            row = next;
        }
        row.iter().map(|x| self.norm(x)).collect()
    }
}

fn sum_bound(a: &[i128], b: &[i128]) -> i128 {
    let mut sum = 0;
    let mut copies = 1;
    for j in 0..=DEGREE {
        sum += copies * a[j] * b[j];
        copies = copies * (DEGREE - j) as i128 / (j + 1) as i128;
    }
    assert_eq!(copies, 0);
    sum / MICRO + 1
}

/// Restore the physical preparation speed sqrt(20) and round upwards.
fn high(x: i128) -> i128 {
    x * 4473 / 1000 + 1
}
fn low(x: i128) -> i128 {
    x * 4472 / 1000
}

fn main() {
    let b = Bench::new();
    let mut unit = [[0; 2]; SIZE];
    unit[LOAD][0] = Q;
    let tip = b.split(unit);
    for like in [true, false] {
        let z = b.initial(like);
        let mut rest = z;
        rest[b.start[0]..b.start[1]].fill([0; 2]);
        rest[b.start[8]..].fill([0; 2]);
        let radius = high(b.norm(&rest));
        let pad = radius * 6 / 1000 + 1;
        let mut upper = radius;
        if like {
            let mut max = 0;
            for corner in 0..8 {
                let mut v = rest;
                for i in [1, 2, 3, 5, 6, 7] {
                    if corner & (1 << (i.min(8 - i) - 1)) != 0 {
                        for a in &mut v[b.start[i]..b.start[i + 1]] {
                            *a = [-a[0], -a[1]];
                        }
                    }
                }
                let bound = high(sum_bound(&tip, &b.split(v)));
                println!("corner {corner}  complete tick <= {bound}");
                max = max.max(bound);
            }
            upper = max + pad;
        }
        let traces: Vec<Vec<i128>> = (0..9)
            .map(|i| {
                let mut x = b.piece(&z, i);
                (0..HORIZON)
                    .map(|_| {
                        b.run(&mut x, 1);
                        x[LOAD][0]
                    })
                    .collect()
            })
            .collect();
        let mut minimum = i128::MAX;
        let mut active = 0;
        for mask in 0..512 {
            let same = (mask & 1) == (mask >> 8);
            if same != like {
                continue;
            }
            active += 1;
            let peak = (0..HORIZON)
                .map(|t| {
                    traces
                        .iter()
                        .enumerate()
                        .map(|(i, x)| if mask & (1 << i) == 0 { x[t] } else { -x[t] })
                        .sum::<i128>()
                        .abs()
                })
                .max()
                .unwrap();
            minimum = minimum.min(low(peak * MICRO / Q - 9));
        }
        println!("like={like}  units=1e-6  radius={radius}  never_above={upper}  other_{active}_reach_at_least={minimum}");
        assert_eq!(active, 256);
        assert!(upper < 1_500_000 && minimum > 1_500_000);
    }
}
