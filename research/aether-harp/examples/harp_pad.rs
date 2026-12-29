#![forbid(unsafe_code)]
//! Two otherwise identical roads. The added pad cannot affect the strip
//! before some part of it has actually compressed. The controls below
//! keep the same axial trip point even where that choice fails.
use aether_harp::{
    lab::Lab,
    rig::{prepare, signal, TRIP},
    Reading, Setup, Spring, Sum,
};
use std::{env, fmt::Write, fs, path::PathBuf};

struct Tables {
    comparisons: String,
    planes: String,
    motion: String,
}
impl Tables {
    fn new() -> Self {
        Self{
        comparisons:concat!(
         "case,n,dose,tap,opening,edge,omega,gap,gear,mu,yield_speed,until,",
         "compression,release,centre,pair,reaction,span,arriving,cell,light,axial,spin,",
         "touch_live,touch_bare,dark_live,dark_bare,first_site,peak,at_axial,at_signal,",
         "onset_word,packet,words_live,words_bare,max_light_delta,max_axial_delta,",
         "end_live,end_bare,margin_live,margin_bare,inside_live,inside_bare,absorbed_live,absorbed_bare,",
         "potential,strip_live,strip_bare,energy_error,p_error,local_error,work_error,span_error,route_error,unresolved\n").into(),
        planes:"case,n,section,packet,plane,live,bare,axial_live,axial_bare,spin_live,spin_bare,pad,centre\n".into(),
        motion:"case,n,section,q_live,q_bare,p_live,p_bare,pad,strip,skin,light,free_flight,guides,source,axial_live,axial_bare,spin_live,spin_bare\n".into()
    }
    }
}
fn first(field: &mut usize, k: usize, condition: bool) {
    if condition && *field == 0 {
        *field = k
    }
}
fn dose(r: &Reading) -> f64 {
    r.received.iter().copied().collect::<Sum>().get()
}
fn trial(case: &str, s: Setup, t: &mut Tables) {
    let n = s.n;
    let Spring::Pad { gap, omega } = s.load.spring else {
        panic!()
    };
    let mut companion = s;
    companion.load.spring = Spring::Free;
    let mut live = Lab::new(s);
    let mut bare = Lab::new(companion);
    let mut onsets = [0_usize; 15];
    let cut = 48 * n;
    let show = n == 64 && matches!(case, "fitted" | "narrow" | "open" | "full" | "dim");
    let (mut at_axial, mut at_signal) = (-1., -1.);
    let mut max_delta = 0_f64;
    let mut max_axial = 0_f64;
    let mut peak = 0_f64;
    let (mut packets, mut plane, mut word, mut packet) = (0, 0, 0, 0);
    let mut count = [0; 2];
    let mut last_lit = false;
    let mut first_site = -1;
    let mut energy = 0.;
    for k in 1..=cut {
        let x = live.world().lamp();
        let y = bare.world().lamp();
        let a = live.step();
        let b = bare.step();
        let u = live.world();
        let v = bare.world();
        let c = u.lamp();
        let d = v.lamp();
        let e = dose(&a);
        let f = dose(&b);
        let active = e != 0. || f != 0.;
        if active {
            if !last_lit {
                packets += 1
            }
            plane += 1;
        }
        last_lit = active;
        energy = u
            .pairs()
            .iter()
            .map(|p| s.load.potential(p.q))
            .collect::<Sum>()
            .get()
            / n as f64;
        peak = peak.max(energy);
        let centre = u.pairs()[n - 1];
        let other = v.pairs()[n - 1];
        let changed = [x.axial != c.axial, y.axial != d.axial];
        let compressed = energy > 0.;
        if compressed && first_site < 0 {
            first_site = u.pairs().iter().position(|p| p.q > gap).unwrap() as i32;
        }
        let flags = [
            compressed,
            !compressed && onsets[0] > 0,
            centre.q > gap,
            u.pairs() != v.pairs(),
            a.cells.iter().zip(&b.cells).any(|(p, q)| p.j != q.j),
            a.across != b.across,
            a.incident != b.incident,
            a.received != b.received,
            e != f,
            c.axial != d.axial,
            c.spin != d.spin,
            changed[0] && signal(c.axial),
            changed[1] && signal(d.axial),
            (e > 0. || a.missed != [0.; 2]) && u.inventory().light() == 0.,
            (f > 0. || b.missed != [0.; 2]) && v.inventory().light() == 0.,
        ];
        for (slot, hit) in onsets.iter_mut().zip(flags) {
            first(slot, k, hit);
        }
        for (z, inc) in count.iter_mut().zip(changed) {
            *z += usize::from(inc)
        }
        if onsets[9] == k {
            at_axial = energy;
            word = count[0];
            packet = packets;
        }
        if onsets[11] == k {
            at_signal = energy;
        }
        max_delta = max_delta.max((e - f).abs());
        max_axial = max_axial.max((c.axial - d.axial).abs());
        if show && active {
            writeln!(t.planes,"{case},{n},{k},{packets},{plane},{e:.16e},{f:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{energy:.12e},{:.12e}",c.axial,d.axial,c.spin,d.spin,centre.q).unwrap();
        }
        if show && k % 8 == 0 {
            let inv = u.inventory();
            writeln!(t.motion,"{case},{n},{k},{:.10e},{:.10e},{:.10e},{:.10e},{energy:.10e},{:.10e},{:.10e},{:.10e},{:.10e},{:.10e},{:.10e},{:.16e},{:.16e},{:.10e},{:.10e}",
          centre.q,other.q,centre.p,other.p,inv.receiver,inv.skin(),inv.light(),inv.outgoing.iter().sum::<f64>(),inv.guides(),inv.source.energy(),c.axial,d.axial,c.spin,d.spin).unwrap();
        }
        if k % n == 0 || (show && (active || onsets.contains(&k))) {
            live.audit();
            bare.audit();
        }
    }
    let a = live.audit();
    let b = bare.audit();
    let hit = onsets[0];
    assert_eq!(hit > 0, peak > 0.);
    for &k in &onsets[3..=10] {
        assert!(k == 0 || hit > 0 && k >= hit);
    }
    for &k in &onsets[5..=10] {
        assert!(k == 0 || onsets[4] > 0 && k >= onsets[4] + 3 * n);
    }
    assert_eq!(a.light() == 0., onsets[13] > 0);
    assert_eq!(b.light() == 0., onsets[14] > 0);
    if case == "fitted" && n == 64 {
        assert!(onsets[11] >= onsets[9] && onsets[9] > hit && hit > 0);
        assert!(onsets[12] == 0 && onsets[13] > 0 && onsets[14] > 0);
    }
    let (opening, edge) = s.gap.unwrap_or((-1., -1.));
    write!(
        t.comparisons,
        "{case},{n},{:.16e},{:.16e},{opening},{edge},{omega},{gap},{},{},{},{cut}",
        s.dose, s.tap, s.load.gear, s.load.mu, s.load.yield_speed
    )
    .unwrap();
    for k in onsets {
        write!(t.comparisons, ",{k}").unwrap();
    }
    write!(t.comparisons,",{first_site},{peak:.16e},{at_axial:.16e},{at_signal:.16e},{word},{packet},{},{},{max_delta:.16e},{max_axial:.16e}",count[0],count[1]).unwrap();
    for value in [
        a.source.axial,
        b.source.axial,
        a.source.axial - TRIP,
        b.source.axial - TRIP,
        a.light(),
        b.light(),
        live.received.get(),
        bare.received.get(),
        energy,
        a.receiver,
        b.receiver,
        live.balance_error.max(bare.balance_error),
        live.momentum_error.max(bare.momentum_error),
        live.local_error.max(bare.local_error),
        live.work_error.max(bare.work_error),
        live.span_error.max(bare.span_error),
        live.route_error.max(bare.route_error),
        live.unresolved.get().max(bare.unresolved.get()),
    ] {
        write!(t.comparisons, ",{value:.16e}").unwrap();
    }
    t.comparisons.push('\n');
}
fn main() {
    let mut args = env::args_os().skip(1);
    let first = args.next().expect("harp_pad [--sample] NEW_DIRECTORY");
    let sample = first == "--sample";
    let dir = PathBuf::from(if sample { args.next().unwrap() } else { first });
    assert!(args.next().is_none());
    fs::create_dir(&dir).unwrap();
    let mut t = Tables::new();
    for n in [16, 24, 32, 48, 56, 64, 72, 96, 128, 192, 256] {
        if sample && n != 64 {
            continue;
        }
        let s = prepare("pad", n).unwrap();
        trial("fitted", s, &mut t);
        for name in ["open", "narrow", "full"] {
            trial(name, prepare(name, n).unwrap(), &mut t);
        }
        if !matches!(n, 32 | 64 | 128) || sample {
            continue;
        }
        for gap in [0.01, 0.02, 0.04, 0.08, 0.16, 0.32, 0.64, 1.28] {
            for omega in [0.25, 1., 2., 4.] {
                let mut y = s;
                y.load.spring = Spring::Pad { gap, omega };
                trial("pad", y, &mut t);
            }
        }
        for opening in [
            0.09, 0.1, 0.12, 0.145, 0.16, 0.18, 0.19, 0.2, 0.21, 0.23, 0.24, 0.25, 0.26, 0.28, 0.3,
            0.33, 0.38,
        ] {
            trial(
                "opening",
                Setup {
                    gap: Some((opening, 0.002)),
                    ..s
                },
                &mut t,
            );
        }
        for tap in [
            0., 0.0001, 0.001, 0.005, 0.009, 0.011, 0.015, 0.025, 0.05, 0.075, 0.1, 0.125, 0.15,
            0.2, 0.25, 0.5, 0.75,
        ] {
            trial("tap", Setup { tap, ..s }, &mut t);
        }
        for gear in [-1., 0., 0.25, 0.5, 0.9, 1.1, 2., 4.] {
            let mut y = s;
            y.load.gear = gear;
            trial("gear", y, &mut t);
        }
        for mu in [0.5, 0.9, 1.1, 2., 4., 16.] {
            let mut y = s;
            y.load.mu = mu;
            trial("mass", y, &mut t);
        }
        if n == 64 {
            for step in -20..=20 {
                let step = step as f64;
                trial(
                    "dose",
                    Setup {
                        dose: s.dose + step * 2.5e-8,
                        ..s
                    },
                    &mut t,
                );
                trial(
                    "share",
                    Setup {
                        tap: s.tap + step * 2.5e-8,
                        ..s
                    },
                    &mut t,
                );
            }
            for (name, dose) in [("dim", 0.24999), ("bright", 0.25001)] {
                trial(name, Setup { dose, ..s }, &mut t);
            }
        }
    }
    for (name, data) in [
        ("pad", t.comparisons),
        ("pad_planes", t.planes),
        ("pad_trace", t.motion),
    ] {
        let fields = data.lines().next().unwrap().split(',').count();
        assert!(
            data.len() < 1_400_000 && data.lines().all(|line| line.split(',').count() == fields)
        );
        fs::write(dir.join(format!("{name}.csv")), data).unwrap();
    }
}
