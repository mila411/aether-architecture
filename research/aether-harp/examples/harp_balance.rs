#![forbid(unsafe_code)]
//! A single engraved mark on the lamp. Fit the material and mark once
//! on two meshes. All other grids and interventions follow the freeze.
//! The two copies in each laboratory trial differ only by the pad spring.
use aether_harp::{lab::Lab, Lamp, Setup, Spring, Sum};
use std::{env, fmt::Write, fs, path::PathBuf};

const END: usize = 48;
const TRAIN: [usize; 2] = [32, 64];
const CHECK: [usize; 8] = [24, 48, 56, 72, 96, 128, 192, 256];
const GUARD: f64 = 1.25;
const UNITS: f64 = 1_000_000.;

// The complete reader. Neither its input nor the displayed state contains
// an arrival count, a clock, a reference history or a record of work.
fn signal(source: Lamp, mark: f64) -> bool {
    source.spin >= mark
}

fn apparatus(gear: f64, yield_speed: f64, omega: f64, tap: f64, clearance: f64) -> Setup {
    let mut s = Setup {
        gap: Some((clearance, 0.002)),
        tap,
        ..Setup::default()
    };
    s.load.spring = Spring::Pad { gap: 0.04, omega };
    s.load.gear = gear;
    s.load.yield_speed = yield_speed;
    s
}

fn candidates() -> Vec<Setup> {
    // Include the original apparatus. Its axial trip point has no role.
    // A two-grid pilot used (4, 0.05, 1.5, 0.12, 0.23).
    let mut all = vec![apparatus(1., 0.125, 1., 0.01, 0.22)];
    for gear in [1., 2., 4., 8.] {
        for y in [0., 0.025, 0.05, 0.125] {
            for tap in [0.05, 0.12, 0.25] {
                for omega in [0.5, 1.5] {
                    for clearance in [0.145, 0.23] {
                        all.push(apparatus(gear, y, omega, tap, clearance));
                    }
                }
                if gear > 1. && y != 0.025 {
                    all.push(apparatus(gear, y, 1.5, tap, 0.33));
                }
            }
        }
    }
    all
}

#[derive(Default)]
struct Trial {
    compressed: usize,
    released: usize,
    reaction: usize,
    light: usize,
    diverged: usize,
    trip: [usize; 2],
    dark: [usize; 2],
    end: [f64; 2],
    absorbed: [f64; 2],
    escaped: [f64; 2],
    inside: [f64; 2],
    strip: [f64; 2],
    peak: f64,
    at_trip: f64,
    error: [f64; 7],
}

impl Trial {
    fn chain(&self) -> bool {
        self.compressed > 0
            && self.reaction >= self.compressed
            && self.light > self.reaction
            && self.diverged >= self.light
    }
    fn settled(&self) -> bool {
        self.dark.iter().all(|&t| t > 0)
    }
    fn separates(&self) -> bool {
        self.chain() && self.trip[0] >= self.diverged && self.trip[1] == 0
    }
}

fn first(section: &mut usize, t: usize, event: bool) {
    if event && *section == 0 {
        *section = t;
    }
}

// All dates and side-by-side comparisons are laboratory evidence.
// A pad can release before its causal effect reaches the lamp.
fn pair(s: Setup, mark: f64) -> Trial {
    let n = s.n;
    let mut control = s;
    control.load.spring = Spring::Free;
    let mut pad = Lab::new(s);
    let mut free = Lab::new(control);
    let mut stats = Trial::default();
    assert!(mark > 0. && !signal(pad.world().lamp(), mark));
    for t in 1..=END * n {
        let a = pad.step();
        let b = free.step();
        let energy = pad
            .world()
            .pairs()
            .iter()
            .map(|x| s.load.potential(x.q))
            .collect::<Sum>()
            .get()
            / n as f64;
        stats.peak = stats.peak.max(energy);
        first(&mut stats.compressed, t, energy > 0.);
        first(&mut stats.released, t, stats.compressed > 0 && energy == 0.);
        if stats.reaction == 0 && a.cells.iter().zip(&b.cells).any(|(x, y)| x.j != y.j) {
            stats.reaction = t;
        }
        let mut returning = [0.; 2];
        for (i, (lab, r)) in [(&mut pad, a), (&mut free, b)].into_iter().enumerate() {
            let lamp = lab.world().lamp();
            // Absorption cannot decrease the display. The mark itself
            // reads the current value only, even after all light has gone.
            assert!(lamp.spin >= stats.end[i]);
            stats.end[i] = lamp.spin;
            first(&mut stats.trip[i], t, signal(lamp, mark));
            if i == 0 && stats.trip[0] == t {
                stats.at_trip = energy;
            }
            let e = r.received.into_iter().collect::<Sum>().get();
            returning[i] = e;
            let may_empty = r.missed != [0.; 2] || (s.tap == 1. && e > 0.);
            if t % n == 0 || may_empty || t == stats.trip[i] {
                let v = lab.audit();
                first(&mut stats.dark[i], t, v.light() == 0.);
                stats.inside[i] = v.light();
                stats.strip[i] = v.receiver;
            }
        }
        first(&mut stats.light, t, returning[0] != returning[1]);
        first(&mut stats.diverged, t, stats.end[0] != stats.end[1]);
    }
    stats.absorbed = [pad.received.get(), free.received.get()];
    stats.escaped = [pad.lost.get(), free.lost.get()];
    stats.error = [
        pad.balance_error.max(free.balance_error),
        pad.momentum_error.max(free.momentum_error),
        pad.work_error.max(free.work_error),
        pad.local_error.max(free.local_error),
        pad.span_error.max(free.span_error),
        pad.route_error.max(free.route_error),
        pad.unresolved.get().max(free.unresolved.get()),
    ];
    // The near edges of the strip and optical patch are 2.75 units
    // apart. Their cell centres add one more elastic step.
    assert!(stats.reaction == 0 || stats.compressed > 0 && stats.reaction >= stats.compressed);
    assert!(
        stats.light == 0 || stats.reaction > 0 && stats.light >= stats.reaction + 11 * n / 4 + 1
    );
    assert!(stats.diverged == 0 || stats.light > 0 && stats.diverged >= stats.light);
    for i in 0..2 {
        assert_eq!(stats.inside[i] == 0., stats.dark[i] > 0);
        assert_eq!(stats.trip[i] > 0, stats.end[i] >= mark);
    }
    stats
}

struct Fit {
    id: usize,
    setup: Setup,
    runs: [Trial; 2],
    lo: f64,
    hi: f64,
    mark: f64,
    score: f64,
}

impl Fit {
    fn train(id: usize, setup: Setup) -> Self {
        // Spin increases monotonically. After both roads empty the two
        // readings are final. A cut with light inside cannot train a mark.
        let runs = TRAIN.map(|n| pair(Setup { n, ..setup }, f64::INFINITY));
        let [p, q] = runs[0].end;
        let [u, v] = runs[1].end;
        // Reserve 1.25 times the observed mesh shift on each side.
        // This is a choice for selection, never a bound on another mesh.
        let lo = q.max(v) + GUARD * (q - v).abs();
        let hi = p.min(u) - GUARD * (p - u).abs();
        let mark = ((lo + hi) * 0.5 * UNITS).round() / UNITS;
        let score = (mark - lo).min(hi - mark);
        Self {
            id,
            setup,
            runs,
            lo,
            hi,
            mark,
            score,
        }
    }
    fn eligible(&self) -> bool {
        self.mark > 0. && self.runs.iter().all(|t| t.chain() && t.settled())
    }
}

const PARAM: &str = "dose,tap,opening,edge,gear,yield_speed,mu,gap,omega";
fn parameters(s: Setup) -> String {
    let Spring::Pad { gap, omega } = s.load.spring else {
        unreachable!()
    };
    let (opening, edge) = s.gap.unwrap_or((-1., -1.));
    format!(
        "{},{},{opening},{edge},{},{},{},{gap},{omega}",
        s.dose, s.tap, s.load.gear, s.load.yield_speed, s.load.mu
    )
}

fn numbers<const M: usize>(out: &mut String, values: [f64; M]) {
    for x in values {
        assert!(x.is_finite());
        write!(out, ",{x:.16e}").unwrap();
    }
}

fn fit_table(fits: &[Fit], chosen: usize) -> String {
    let mut out = format!("id,{PARAM},eligible,lower,upper,mark,score,chosen");
    for n in TRAIN {
        for field in [
            "pad",
            "free",
            "compression",
            "reaction",
            "light",
            "spin",
            "dark_pad",
            "dark_free",
            "energy_error",
            "p_error",
            "work_error",
        ] {
            write!(out, ",{field}_{n}").unwrap();
        }
    }
    out.push('\n');
    for f in fits {
        write!(
            out,
            "{},{},{}",
            f.id,
            parameters(f.setup),
            f.eligible() as u8
        )
        .unwrap();
        numbers(&mut out, [f.lo, f.hi, f.mark, f.score]);
        write!(out, ",{}", (f.id == chosen) as u8).unwrap();
        for t in &f.runs {
            numbers(&mut out, t.end);
            for date in [
                t.compressed,
                t.reaction,
                t.light,
                t.diverged,
                t.dark[0],
                t.dark[1],
            ] {
                write!(out, ",{date}").unwrap();
            }
            numbers(&mut out, [t.error[0], t.error[1], t.error[2]]);
        }
        out.push('\n');
    }
    out
}

fn validation(f: &Fit) -> String {
    let mut out = format!(
        concat!(
            "study,n,until,id,{},mark,compression,release,reaction,light,spin,trip_pad,trip_free,",
            "dark_pad,dark_free,chain,separates,settled,pass,peak,at_trip,end_pad,end_free,",
            "margin_pad,margin_free,absorbed_pad,absorbed_free,escaped_pad,escaped_free,",
            "inside_pad,inside_free,strip_pad,strip_free,energy_error,p_error,work_error,",
            "local_error,span_error,route_error,unresolved\n"
        ),
        PARAM
    );
    // This closure cannot update the calibration. A pass requires a
    // physical operation and an enduring separation after both roads empty.
    let mut test = |study: &str, s: Setup| {
        let t = pair(s, f.mark);
        write!(
            out,
            "{study},{},{},{},{},{:.16e}",
            s.n,
            END * s.n,
            f.id,
            parameters(s),
            f.mark
        )
        .unwrap();
        for date in [
            t.compressed,
            t.released,
            t.reaction,
            t.light,
            t.diverged,
            t.trip[0],
            t.trip[1],
            t.dark[0],
            t.dark[1],
        ] {
            write!(out, ",{date}").unwrap();
        }
        for flag in [
            t.chain(),
            t.separates(),
            t.settled(),
            t.separates() && t.settled(),
        ] {
            write!(out, ",{}", flag as u8).unwrap();
        }
        numbers(&mut out, [t.peak, t.at_trip]);
        numbers(&mut out, t.end);
        numbers(&mut out, [t.end[0] - f.mark, f.mark - t.end[1]]);
        for values in [t.absorbed, t.escaped, t.inside, t.strip] {
            numbers(&mut out, values);
        }
        numbers(&mut out, t.error);
        out.push('\n');
    };
    let s = f.setup;
    for n in TRAIN {
        test("replay", Setup { n, ..s });
    }
    for n in CHECK {
        test("mesh", Setup { n, ..s });
    }
    test("coarsest", Setup { n: 16, ..s });

    // These are separate perturbations of both members of a pair.
    // No result in this block enters the score or moves the mark.
    let Spring::Pad { gap, omega } = s.load.spring else {
        unreachable!()
    };
    let (opening, edge) = s.gap.unwrap();
    for sign in [-1., 1.] {
        for fraction in [0.0001, 0.001, 0.01, 0.05] {
            test(
                "dose",
                Setup {
                    dose: s.dose * (1. + sign * fraction),
                    ..s
                },
            );
            test(
                "share",
                Setup {
                    tap: s.tap * (1. + sign * fraction),
                    ..s
                },
            );
        }
        for n in [24, 128] {
            test(
                "dose_mesh",
                Setup {
                    n,
                    dose: s.dose * (1. + sign * 0.001),
                    ..s
                },
            );
        }
        test(
            "opening",
            Setup {
                gap: Some((opening + sign * 0.01, edge)),
                ..s
            },
        );
        let mut y = s;
        y.load.gear *= 1. + sign * 0.1;
        test("gear", y);
        let mut y = s;
        y.load.spring = Spring::Pad {
            gap: gap * (1. + sign * 0.1),
            omega,
        };
        test("gap", y);
    }
    let mut no_drive = s;
    no_drive.load.gear = 0.;
    test("disconnected", no_drive);
    test("sealed", Setup { tap: 0., ..s });
    test("full", Setup { tap: 1., ..s });
    test(
        "narrow",
        Setup {
            gap: Some((0.012, 0.002)),
            ..s
        },
    );
    test("open", Setup { gap: None, ..s });
    out
}

fn main() {
    let mut args = env::args_os().skip(1);
    let dir = PathBuf::from(args.next().expect("harp_balance NEW_DIRECTORY"));
    assert!(args.next().is_none(), "harp_balance NEW_DIRECTORY");
    fs::create_dir(&dir).unwrap();
    let fits: Vec<_> = candidates()
        .into_iter()
        .enumerate()
        .map(|(id, s)| Fit::train(id, s))
        .collect();
    // Largest guarded half-width. Ties favour the earlier construction.
    // A nonpositive best score remains a failed fit in the archive.
    let chosen = fits
        .iter()
        .filter(|f| f.eligible())
        .max_by(|a, b| a.score.total_cmp(&b.score).then_with(|| b.id.cmp(&a.id)))
        .expect("no causal, exhausted preparation");
    for (file, text) in [
        ("balance_fit.csv", fit_table(&fits, chosen.id)),
        ("balance.csv", validation(chosen)),
    ] {
        let width = text.lines().next().unwrap().split(',').count();
        assert!(text.lines().all(|l| l.split(',').count() == width));
        fs::write(dir.join(file), text).unwrap();
    }
}
