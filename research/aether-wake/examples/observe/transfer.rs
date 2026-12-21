use aether_wake::{guide::*, lab::*, opposite::*, *};

pub fn relay(trace: bool) {
    if trace {
        println!("mask,case,t,x,y,incident,reflected,emitted,motion,common,error");
    } else {
        println!("mask,case,protected,source_first,source_left,source_other,incident,initial,first,peak,peak_at,reflected,emitted,left,error");
    }
    let (warm, gate) = reference();
    let law = Law::default();
    for m in std::iter::once(0).chain(balanced()) {
        if trace && !matches!(m, 0 | 63 | 95 | 111 | 483) {
            continue;
        }
        let (detector, rays, stock, err) = observe(
            if m == 0 { Line::still() } else { signs(m) },
            tapped(),
            false,
        );
        let (a, b) = opposite::<N>(m as u32);
        for (case, initial, material, port) in [
            ("matched", warm, law, Inlet::Matched),
            ("alone", warm, law, Inlet::One),
            ("flat", warm, law, Inlet::Uniform),
            ("cold", Line::still(), law, Inlet::Matched),
            ("frozen", warm, Law::linear(), Inlet::Matched),
        ] {
            let mut first = 0;
            let mut peak = 0.;
            let mut peak_at = 0;
            let mut light = 0.;
            let mut reflection = 0.;
            let mut worst = err;
            let data = listen(&rays, initial, material, port);
            for (j, r) in data.iter().enumerate() {
                if r.emitted >= gate && first == 0 {
                    first = j + 1;
                }
                if r.emitted > peak {
                    peak = r.emitted;
                    peak_at = j + 1;
                }
                light += r.emitted;
                reflection += r.reflected;
                worst = worst.max(r.residual);
                if trace {
                    let Pair(x, y) = j
                        .checked_sub(FLIGHT)
                        .and_then(|i| rays.get(i))
                        .copied()
                        .unwrap_or(ZERO);
                    println!("{m:012b},{case},{},{x:.12e},{y:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.5e}",j+1,r.received,r.reflected,r.emitted,r.motion,r.common,r.residual);
                }
            }
            if !trace {
                let outside = if m == 0 {
                    0.
                } else {
                    N as f64 - stock - detector.total
                };
                println!("{m:012b},{case},{},{},{stock:.12e},{outside:.12e},{:.12e},{:.12e},{first},{peak:.12e},{peak_at},{reflection:.12e},{light:.12e},{:.12e},{worst:.4e}",a||b,detector.first,detector.total,initial.energy(),data[DURATION-1].motion);
            }
        }
    }
}

pub fn cascade() {
    relay(false)
}
/// The gate at 40 is a retrospective fit to the ideal receiver. The
/// 160-contact gate is the one used in the original cascade.
pub fn jitter() {
    println!("turn,pattern,class,count,by40,by160,first,last,incident_max,peak_min,peak_max,error");
    let (pristine, gate) = reference();
    let fields: Vec<_> = std::iter::once((0, [ZERO; WINDOW]))
        .chain(balanced().map(|m| {
            let (a, b) = opposite::<N>(m as u32);
            let (_, f, _, _) = observe(signs(m), tapped(), false);
            (if a || b { 1 } else { 2 }, f)
        }))
        .collect();
    for h in [0., 1e-12, 1e-10, 1e-8, 1e-7, 1e-6, -1e-6, 1e-4] {
        for (pattern, period) in [("one", N), ("two", 2), ("all", 1)] {
            let mut w = pristine;
            for v in w.0.iter_mut().step_by(period) {
                *v = v.turn(h);
            }
            assert!((w.energy() - pristine.energy()).abs() < 1e-12);
            for (s, label) in ["dark", "protected", "open"].into_iter().enumerate() {
                let (mut n, mut fast, mut hit, mut first, mut last) = (0, 0, 0, 0, 0);
                let (mut dose, mut floor, mut peak, mut err) = (0f64, f64::MAX, 0f64, 0f64);
                for (_, f) in fields.iter().filter(|(k, _)| *k == s) {
                    let out = listen(f, w, Law::default(), Inlet::Matched);
                    n += 1;
                    let p = out.iter().map(|r| r.emitted).fold(0., f64::max);
                    for v in out {
                        err = err.max(v.residual);
                    }
                    dose = dose.max(power(f));
                    floor = floor.min(p);
                    peak = peak.max(p);
                    if let Some(t) = out.iter().position(|v| v.emitted >= gate).map(|i| i + 1) {
                        hit += 1;
                        fast += usize::from(t <= 40);
                        if first == 0 || t < first {
                            first = t;
                        }
                        last = last.max(t);
                    }
                }
                println!("{h:.5e},{pattern},{label},{n},{fast},{hit},{first},{last},{dose:.12e},{floor:.12e},{peak:.12e},{err:.5e}");
            }
        }
    }
}

pub fn guide() {
    relay(true)
}
