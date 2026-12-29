#![forbid(unsafe_code)]
//! Change only the phase of the receiver between two dark interactions.
//! All predictions use a copied first stroke. Nothing drives the second one.
use aether_harp::{
    lab::Lab,
    Harp, Instrument,
    Intervention::{self, Disconnect, Replace, ReverseBoth, ReverseP, ReverseQ, Untouched},
    Pair, Setup, Spring, Sum,
};
use std::{env, f64::consts::TAU, fmt::Write, fs, path::Path};

const HEADER: &str = concat!(
    "n,period,gear,cut,branch,first_work,cut_potential,cut_kinetic,carried,",
    "at19,deposit,refund,second_work,at23,at24,skin_change,",
    "mirror_energy,q_term,p_term,prediction,state_defect,correction,",
    "free_error,identity_error,receiver_error,skin_error,",
    "skin_signal,skin_projection,skin_residue,skin_vs_keep,",
    "energy_error,momentum_error,work_balance,unresolved\n",
);

// The gap is a measurement. Stop if a contact sneaks into it.
fn quiet(run: &mut Lab, until: usize) {
    assert!(run.tick <= until);
    while run.tick < until {
        assert!(run.step().cells.iter().all(|e| e.gain == 0.));
    }
    assert_eq!(run.audit().light(), 0.);
}

#[derive(Default)]
struct Forecast {
    mirror: Sum,
    q: Sum,
    p: Sum,
    defect: Sum,
    correction: Sum,
    free_error: f64,
}

impl Forecast {
    // In coordinates (omega q, p) the unforced midpoint step is a rotation.
    // All preparations have unit reduced mass density.
    fn compare(start: &Lab, at19: &[Pair], end: &Lab, first: &[Pair]) -> Self {
        let load = start.world().setup().load;
        assert_eq!(load.mu, 1.);
        let n = start.world().setup().n;
        let w = load.omega();
        let h = 1. / n as f64;
        let theta = 2. * (h * w / 2.).atan();
        let turn = |t: usize| (((t * n - start.tick) as f64) * theta).sin_cos();
        let (s0, c0) = turn(19);
        let (s, c) = turn(23);
        let mut out = Self::default();
        for (i, x) in start.world().pairs().iter().enumerate() {
            let (q, p) = (w * x.q, x.p);
            let a = at19[i];
            out.free_error = out
                .free_error
                .max((c0 * q + s0 * p - w * a.q).abs())
                .max((c0 * p - s0 * q - a.p).abs());
            let m = first[2 * n - 1 - i];
            let (u, v) = if load.gear == 0. {
                (0., 0.)
            } else {
                (w * m.q, m.p)
            };
            out.mirror.add(0.5 * h * (u * u + v * v));
            out.q.add(h * q * (c * u - s * v));
            out.p.add(h * p * (s * u + c * v));
            let (fx, fy) = (c * q + s * p + u, c * p - s * q + v);
            let z = end.world().pairs()[i];
            let (dx, dy) = (w * z.q - fx, z.p - fy);
            let defect = 0.5 * h * (dx * dx + dy * dy);
            out.defect.add(defect);
            out.correction.add(h * (fx * dx + fy * dy) + defect);
        }
        assert!(out.free_error < 1e-11);
        out
    }
}

struct Outcome {
    run: Lab,
    mode: Intervention,
    fields: [f64; 21],
}

fn branch(prefix: &Lab, first: &[Pair], mode: Intervention) -> Outcome {
    let n = prefix.world().setup().n;
    let first_work = prefix.paid.get() - prefix.returned.get();
    let before = prefix.world().receiver_energy();
    let start = prefix.branch(mode);
    let load = start.world().setup().load;
    let potential = start
        .world()
        .pairs()
        .iter()
        .map(|x| load.potential(x.q))
        .collect::<Sum>()
        .get()
        / n as f64;
    let kinetic = start
        .world()
        .pairs()
        .iter()
        .map(|x| 0.5 * x.p * x.p)
        .collect::<Sum>()
        .get()
        / n as f64;
    let removed = start.carried.get();
    assert_eq!(removed, if mode == Replace { before } else { 0. });
    assert_eq!(start.world().receiver_energy() + removed, before);
    // Verify the intended intervention independently of the energy audit.
    for (x, y) in prefix.world().pairs().iter().zip(start.world().pairs()) {
        let expected = match mode {
            Untouched | Disconnect => *x,
            ReverseQ => Pair { q: -x.q, ..*x },
            ReverseP => Pair { p: -x.p, ..*x },
            ReverseBoth => Pair { q: -x.q, p: -x.p },
            Replace => Pair::default(),
        };
        assert_eq!(*y, expected);
    }
    assert_eq!(load.gear == 0., mode == Disconnect);
    assert!(waves(prefix.world()).eq(waves(start.world())));

    let mut run = start.clone();
    quiet(&mut run, 19 * n);
    let a = run.audit();
    let pairs = run.world().pairs().to_vec();
    let (mut deposit, mut refund) = (Sum::default(), Sum::default());
    while run.tick < 23 * n {
        for e in run.step().cells {
            let delta = e.work / n as f64;
            if delta > 0. {
                deposit.add(delta);
            } else {
                refund.add(-delta);
            }
        }
    }
    let b = run.audit();
    let net = deposit.get() - refund.get();
    let skin = b.skin() - a.skin();
    let forecast = Forecast::compare(&start, &pairs, &run, first);
    let predicted = forecast.mirror.get() + forecast.q.get() + forecast.p.get();
    let identity = (net - predicted - forecast.correction.get()).abs();
    let receiver_error = (b.receiver - a.receiver - net).abs();
    let skin_error = (skin + net).abs();
    assert!(identity < 1e-13 && receiver_error < 1e-13 && skin_error < 1e-13);
    if mode == Disconnect {
        assert_eq!((deposit.get(), refund.get()), (0., 0.));
    }
    quiet(&mut run, 24 * n);
    let end = run.audit();
    let fields = [
        first_work,
        potential,
        kinetic,
        removed,
        a.receiver,
        deposit.get(),
        refund.get(),
        net,
        b.receiver,
        end.receiver,
        skin,
        forecast.mirror.get(),
        forecast.q.get(),
        forecast.p.get(),
        predicted,
        forecast.defect.get(),
        forecast.correction.get(),
        forecast.free_error,
        identity,
        receiver_error,
        skin_error,
    ];
    Outcome { run, mode, fields }
}

// Include both directions on each of the two skins, everywhere on the ring.
fn waves(w: &Harp) -> impl Iterator<Item = f64> + '_ {
    w.skins().iter().flat_map(|s| {
        let (r, l) = s.waves();
        r.iter().chain(l).copied()
    })
}

// Remove freely travelling waves by differencing against the disconnected
// sibling. Resolve the remaining field along the fresh recipient's reaction.
fn traces(run: &Lab, keep: &Lab, fresh: &Lab, loose: &Lab) -> [f64; 4] {
    let h = 1. / run.world().setup().n as f64;
    let samples = || {
        waves(run.world())
            .zip(waves(keep.world()))
            .zip(waves(fresh.world()))
            .zip(waves(loose.world()))
            .map(|(((x, k), f), l)| (x - l, f - l, x - k))
    };
    let mut norm = Sum::default();
    let mut dot = Sum::default();
    let mut signal = Sum::default();
    let mut diff = Sum::default();
    for (x, m, d) in samples() {
        norm.add(h * m * m);
        dot.add(h * x * m);
        signal.add(h * x * x);
        diff.add(h * d * d);
    }
    assert!(norm.get() > 0.);
    let alpha = dot.get() / norm.get();
    let residue = samples()
        .map(|(x, m, _)| h * (x - alpha * m).powi(2))
        .collect::<Sum>();
    [signal.get(), alpha, residue.get(), diff.get()]
}

fn run(rows: &mut String, n: usize, period: usize, gear: f64, sample: bool) {
    let mut prefix = Lab::new(Setup {
        n,
        load: Instrument {
            spring: Spring::Harmonic {
                omega: TAU / period as f64,
            },
            gear,
            mu: 1.,
            yield_speed: 0.125,
        },
        ..Setup::default()
    });
    quiet(&mut prefix, 11 * n);
    assert!(prefix.through(14 * n).receiver > 0.);
    let mut natural = prefix.clone();
    quiet(&mut natural, 15 * n);
    let first = natural.world().pairs();
    for cut in [14, 16, 18] {
        quiet(&mut prefix, cut * n);
        if sample && cut != 16 {
            continue;
        }
        let group = [
            Untouched,
            ReverseQ,
            ReverseP,
            ReverseBoth,
            Replace,
            Disconnect,
        ]
        .map(|mode| branch(&prefix, first, mode));
        let [keep, _, _, _, fresh, loose] = &group;
        for row in &group {
            let l = &row.run;
            write!(rows, "{n},{period},{gear},{cut},{:?}", row.mode).unwrap();
            for x in row
                .fields
                .into_iter()
                .chain(traces(l, &keep.run, &fresh.run, &loose.run))
                .chain([
                    l.balance_error,
                    l.momentum_error,
                    l.work_error,
                    l.unresolved.get(),
                ])
            {
                assert!(x.is_finite());
                write!(rows, ",{x:.16e}").unwrap();
            }
            rows.push('\n');
        }
    }
}

fn main() {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let (dir, sample) = match args.as_slice() {
        [dir] => (dir, false),
        [dir, flag] if flag == "--sample" => (dir, true),
        _ => panic!("usage: harp_phase NEW_DIRECTORY [--sample]"),
    };
    let path = Path::new(dir);
    assert!(!path.exists(), "choose a fresh output directory");
    let mut rows = String::from(HEADER);
    for n in [16, 32, 64, 128] {
        for gear in [1., 4.] {
            if sample && (n != 64 || gear != 1.) {
                continue;
            }
            for period in [8, 16] {
                run(&mut rows, n, period, gear, sample);
            }
        }
    }
    assert!(rows.len() < 1_400_000);
    assert_eq!(rows.lines().count(), if sample { 13 } else { 289 });
    assert!(rows
        .lines()
        .all(|row| row.split(',').count() == HEADER.split(',').count()));
    fs::create_dir(path).unwrap();
    fs::write(path.join("phase.csv"), rows).unwrap();
}
