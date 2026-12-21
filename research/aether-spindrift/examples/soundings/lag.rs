use super::*;
use aether_spindrift::bench::Comb;
use aether_spindrift::readout::{canonical, digits, projection, representative};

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
    run(n, mask, comb, limit).0
}
fn run(n: usize, mask: usize, comb: Comb, limit: usize) -> (Vec<Layer>, Sheet) {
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
    (record, s)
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

#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct View {
    spectrum: Vec<u32>,
    paid: Vec<u32>,
    hit: Vec<u32>,
    stock: Vec<u8>,
}
pub fn visibility() {
    use std::collections::{BTreeMap, BTreeSet};
    println!("case,n,words,through,shapes,spectra,paid_views,hit_views,both_views,stock_views,combined,rotational_failures,still_flying,uncertified,extra,latest_launch,latest_hit,ceiling,error");
    for n in 4..=12 {
        let c = Comb::clear(4);
        for (name, comb) in [
            ("clear", c),
            (
                "lean",
                Comb {
                    amplitude: 16.,
                    sine: 0.125,
                    ..c
                },
            ),
            (
                "full",
                Comb {
                    amplitude: 32.,
                    ..c
                },
            ),
        ] {
            let mut classes = BTreeMap::new();
            let limit = 2 * n + 12;
            let (mut late, mut last, mut flying, mut active, mut extra, mut broken) =
                (0, 0, 0, 0, 0, 0);
            let (mut error, mut ceiling) = (0_f64, 0_f64);
            for mask in 0..1 << n {
                let input: Vec<_> = (0..n).map(|i| ((mask >> i) & 1) as u8).collect();
                let (r, s) = run(n, mask, comb, limit);
                for (k, y) in r.iter().enumerate() {
                    if y.jobs != 0 {
                        late = late.max(k);
                    }
                    if y.collisions != 0 {
                        last = last.max(k);
                    }
                    extra += y.elsewhere;
                }
                let z = *r.last().unwrap();
                error = error.max(z.error);
                let upper = s.law().foam.ceiling(z.usable);
                ceiling = ceiling.max(upper);
                active += usize::from(upper >= s.law().foam.quantum);
                flying += usize::from(z.flying != 0);
                // The observer has lost the origin, reflection and even the
                // half-pitch phase. Retain only the spatial pattern of loose mass.
                let mut stock = Vec::new();
                for (i, x) in s.sites.iter().enumerate() {
                    if i % 2 == 0 {
                        assert_eq!(x.loose % DOSE, 0);
                        stock.push(u8::try_from(x.loose / DOSE).unwrap())
                    } else {
                        assert_eq!(x.loose, 0)
                    }
                }
                let view = View {
                    spectrum: r[..n].iter().map(|y| y.expected.count_ones()).collect(),
                    paid: r.iter().map(|y| y.jobs.count_ones()).collect(),
                    hit: r.iter().map(|y| y.collisions.count_ones()).collect(),
                    stock: canonical(&stock),
                };
                if let Some(old) = classes.get(&canonical(&input)) {
                    if old != &view {
                        broken += 1
                    }
                } else {
                    classes.insert(canonical(&input), view);
                }
            }
            let views = || classes.values();
            let spectra = views().map(|x| &x.spectrum).collect::<BTreeSet<_>>();
            let paid = views().map(|x| &x.paid).collect::<BTreeSet<_>>();
            let hits = views().map(|x| &x.hit).collect::<BTreeSet<_>>();
            let both = views().map(|x| (&x.paid, &x.hit)).collect::<BTreeSet<_>>();
            let stock = views().map(|x| &x.stock).collect::<BTreeSet<_>>();
            let all = views()
                .map(|x| (&x.paid, &x.hit, &x.stock))
                .collect::<BTreeSet<_>>();
            println!("{name},{n},{},{limit},{},{},{},{},{},{},{},{broken},{flying},{active},{extra},{late},{last},{ceiling},{error}",
        1<<n,classes.len(),spectra.len(),paid.len(),hits.len(),both.len(),stock.len(),all.len());
        }
    }
}

fn encode(a: &[u8]) -> u64 {
    assert!(a.len() <= 64);
    a.iter().fold(0u64, |m, &x| {
        assert!(x <= 1);
        (m << 1) + x as u64
    })
}

// Inspect a late record with an actual uniform flash. Only the laboratory
// retains totals or compares spatial views modulo translation and reflection.
pub fn remains() {
    println!("n,pattern,total,last,last_hit,paid_sequence,hit_sequence,stock,query,readouts,doses,peak_pile,ceiling,probe_input,read_flight,read_heat,error");
    for n in 4..=16 {
        let c = Comb::clear(4);
        for mask in 0..1usize << n {
            let input: Vec<u8> = (0..n).map(|i| ((mask >> i) & 1) as u8).collect();
            if canonical(&input) != input {
                continue;
            }
            let (g, mut s) = run(n, mask, c, 2 * n + 12);
            let z = *g.last().unwrap();
            let upper = s.law().foam.ceiling(z.usable);
            assert!(upper < s.law().foam.quantum && z.flying == 0);
            let counts: Vec<_> = g.iter().map(|r| r.jobs.count_ones() as u8).collect();
            let hits: Vec<_> = g.iter().map(|r| r.collisions.count_ones() as u8).collect();
            let total = counts.iter().map(|&v| v as usize).sum::<usize>();
            assert_eq!(total, hits.iter().map(|&v| v as usize).sum::<usize>());
            let last = counts.iter().rposition(|&x| x > 0).unwrap_or(0);
            let end = hits.iter().rposition(|&x| x > 0).unwrap_or(0);
            let mass = s
                .sites
                .iter()
                .step_by(2)
                .map(|v| u8::try_from(v.loose / DOSE).unwrap())
                .collect::<Vec<_>>();
            let mut lab = Lab::new(&s);
            let mut read = vec![0u8; 2 * n];
            let f = lab.tick(
                &mut s,
                |_| (flash(4.), true),
                |i, e| {
                    if e.paid() {
                        assert_eq!(i % 2, 0);
                        read[i / 2] = 1;
                    }
                },
                |_, _| {},
            );
            assert_eq!(read.iter().map(|&a| a as usize).sum::<usize>(), f.paid);
            println!(
                "{n},{},{total},{last},{end},{},{},{},{},{},{},{},{upper},{},{},{},{}",
                encode(&input),
                digits(counts.into_iter()),
                digits(hits.into_iter()),
                digits(canonical(&mass).into_iter()),
                encode(&canonical(&read)),
                f.paid,
                mask.count_ones(),
                mass.iter().max().unwrap(),
                f.input,
                f.end.flying,
                f.end.heat,
                z.error.max(lab.error)
            );
        }
    }
}

fn check_projection(n: usize, word: usize, key: &[u8]) -> f64 {
    let (rows, s) = run(n, word, Comb::clear(4), 2 * n + 12);
    for (k, row) in rows.iter().enumerate() {
        let expected = if k == 0 || k > 4 + n {
            0
        } else {
            key[k - 1] as u32
        };
        assert_eq!(row.collisions.count_ones(), expected);
        assert_eq!(
            row.jobs.count_ones(),
            if k == 0 {
                word.count_ones()
            } else if k <= 4 {
                expected
            } else {
                0
            }
        );
        assert_eq!(row.elsewhere, 0);
    }
    let stock = s
        .sites
        .iter()
        .step_by(2)
        .map(|x| (x.loose / DOSE) as u8)
        .collect::<Vec<_>>();
    assert_eq!(canonical(&stock), key[4 + n..]);
    let end = *rows.last().unwrap();
    assert_eq!(end.flying, 0);
    assert!(end.usable < 0.5);
    end.error
}
pub fn horizon() {
    use std::collections::BTreeMap;
    println!("n,shapes,views,excess,first,second,simulated,error");
    for n in 4..=22 {
        let mut views = BTreeMap::new();
        let (mut count, mut tested, mut error) = (0, 0, 0_f64);
        let mut example = None;
        for word in 0..1 << n {
            if !representative(word, n) {
                continue;
            }
            count += 1;
            let key = projection(n, word);
            if n <= 16 {
                error = error.max(check_projection(n, word, &key));
                tested += 1;
            }
            if let Some(&old) = views.get(&key) {
                if example.is_none() {
                    example = Some((old, word));
                    if n > 16 {
                        for b in [old, word] {
                            error = error.max(check_projection(n, b, &key));
                            tested += 1;
                        }
                    }
                }
            } else {
                views.insert(key, word);
            }
        }
        let (a, b) = example.unwrap_or((0, 0));
        println!(
            "{n},{count},{},{},{a},{b},{tested},{error}",
            views.len(),
            count - views.len()
        );
        if example.is_some() {
            break;
        }
    }
}
