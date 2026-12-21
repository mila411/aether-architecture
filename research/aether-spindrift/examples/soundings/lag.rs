use super::*;
use aether_spindrift::bench::Comb;

#[derive(Default, Clone, Copy)]
struct Layer {
    jobs: usize,
    expected: usize,
    collisions: usize,
    loose: usize,
    elsewhere: usize,
    low: f64,
    high: f64,
    trapped: u64,
    flying: u64,
    usable: f64,
    heat: f64,
    escape: f64,
    error: f64,
}
fn pattern(n: usize, mask: usize, comb: Comb, limit: usize) -> Vec<Layer> {
    let word: Vec<_> = (0..n).map(|i| mask & (1 << i) != 0).collect();
    let mut s = comb.sheet(&word);
    let m = s.sites.len();
    let mut lab = Lab::new(&s);
    let mut record = Vec::new();
    let mut extra = 0;
    let mut hits = 0;
    let bit_at = |k: usize, i: usize| {
        let x = (i + m - k * comb.pitch / 2 % m) % m;
        if x % comb.pitch == 0 {
            1usize << (x / comb.pitch)
        } else {
            0
        }
    };
    let stride = comb.interval();
    for t in 0..=stride * limit {
        let k = t / stride;
        let mut y = Layer {
            low: f64::INFINITY,
            collisions: hits,
            ..Layer::default()
        };
        if t % stride == 0 {
            for (i, p) in s.sites.iter().enumerate() {
                if p.loose >= DOSE {
                    y.loose |= bit_at(k, i)
                }
            }
            hits = 0;
        }
        let f = lab.tick(
            &mut s,
            |i| {
                if t == 0 {
                    comb.pulse(i)
                } else {
                    (Beam::OFF, true)
                }
            },
            |i, e| {
                let slot = bit_at(k, i);
                if e.paid() {
                    if slot == 0 || t % stride != 0 {
                        extra += 1
                    } else {
                        y.jobs |= slot;
                    }
                }
                if t % stride == 0 && slot & y.collisions != 0 {
                    y.low = y.low.min(e.offer);
                    y.high = y.high.max(e.offer);
                }
            },
            |i, a| {
                if a.amount > 0 {
                    assert_eq!((t + 1) % stride, 0);
                    let b = bit_at(k + 1, i);
                    assert_ne!(b, 0);
                    assert_eq!(a.amount, DOSE);
                    hits |= b;
                }
            },
        );
        if t % stride == 0 {
            for (j, &x) in word.iter().enumerate() {
                if x && word[(j + k) % n] {
                    y.expected |= 1 << j
                }
            }
            if !y.low.is_finite() {
                y.low = 0.;
            }
            y.elsewhere = extra;
            extra = 0;
            y.flying = f.end.flying;
            y.trapped = f.end.loose;
            y.usable = f.end.usable();
            y.heat = f.end.heat;
            y.escape = lab.out;
            y.error = lab.error;
            record.push(y);
        }
    }
    record
}

// At this point the parents and receipts are only indices in the notebook.
fn row(case: &str, n: usize, mask: usize, c: Comb, k: usize, r: Layer) {
    println!(
        "{case},{n},{mask},{},{},{},{},{k},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
        c.pitch,
        c.amplitude,
        c.spread,
        c.sine,
        r.expected,
        r.collisions,
        r.loose,
        r.jobs,
        r.elsewhere,
        r.expected.count_ones(),
        r.collisions.count_ones(),
        r.jobs.count_ones(),
        r.low,
        r.high,
        r.trapped,
        r.flying,
        r.usable,
        r.heat,
        r.escape,
        r.error
    );
}
const HEAD:&str="case,n,mask,pitch,amp,spread,sine,lag,want,hit,ready,paid,extra,pairs,contacts,jobs,min_offer,max_offer,loose,flying,usable,heat,escape,error";

pub fn blind() {
    println!("{HEAD}");
    for (n, d) in [(5, 12), (7, 20), (9, 16), (10, 8)] {
        let c = Comb::clear(d);
        for mask in 0..1 << n {
            for (k, r) in pattern(n, mask, c, n).into_iter().enumerate() {
                row("clear", n, mask, c, k, r)
            }
        }
    }
}

pub fn separation() {
    println!("{HEAD}");
    let c = Comb::clear(12);
    for (name, comb) in [
        ("clear", c),
        ("dim", Comb { amplitude: 3., ..c }),
        ("bright", Comb { amplitude: 8., ..c }),
        (
            "full",
            Comb {
                amplitude: 32.,
                ..c
            },
        ),
        (
            "lean",
            Comb {
                amplitude: 16.,
                sine: 0.125,
                ..c
            },
        ),
        (
            "blur",
            Comb {
                spread: 1. / 64.,
                ..c
            },
        ),
        (
            "mist",
            Comb {
                spread: 1. / 4096.,
                amplitude: 32.,
                ..c
            },
        ),
        (
            "absent",
            Comb {
                missing: Some(0),
                ..c
            },
        ),
    ] {
        for mask in 0..256 {
            for (k, r) in pattern(8, mask, comb, 10).into_iter().enumerate() {
                row(name, 8, mask, comb, k, r);
            }
        }
    }
}
