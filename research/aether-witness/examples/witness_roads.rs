#![forbid(unsafe_code)]
//! The primary experiment. Four fresh roads. The scalar equivalent is
//! a check on the incoming light. Only the loaded rotors drive a pointer.
//! Save the exact optical boundary for the cheaper interventions.
use aether_harp::{lab::Lab, Intervention, Setup, Sum};
use aether_witness::{
    bench::{nominal, Road, HISTORIES},
    split::Wheels,
    LampEnd, Load, Pointer, Shape,
};
use std::{env, fmt::Write, fs, path::PathBuf};

fn isolated(mut copy: Lab, n: usize) -> f64 {
    let mut peak = 0_f64;
    while copy.tick < 10 * n {
        copy.step();
        for p in copy.world().pairs() {
            peak = peak.max(p.q)
        }
    }
    let s = copy.world().setup();
    copy.audit();
    for p in copy.world().pairs() {
        peak = peak.max(p.q.hypot(p.p / (s.load.mu * s.load.omega())));
    }
    peak
}
fn test(case: &str, s: Setup, roads: &mut String, planes: &mut String) {
    let n = s.n;
    let mut worlds = HISTORIES.map(|past| Road::new(s, past).unwrap());
    let mut free = worlds
        .each_ref()
        .map(|w| Wheels::launch(w.lab.world().lamp()));
    let mut lamp = worlds.each_ref().map(|w| {
        LampEnd::new(
            w.lab.world().lamp(),
            Pointer::new(Shape::calibrated()).unwrap(),
        )
    });
    let mut unloaded = [0; 4];
    let mut changed = [0; 4];
    let mut landing = [(0, "-"); 4];
    let mut heat = [Sum::default(); 4];
    let mut error = [0_f64; 4];
    let mut disconnect = 0.;
    let mut replace = 0.;
    let mut first = 0.;
    let mut qualifies = false;
    for k in 1..=48 * n {
        let mut incoming = [0_f64; 4];
        for (i, w) in worlds.iter_mut().enumerate() {
            let plane = w.step().unwrap();
            incoming[i] = plane.received.iter().copied().collect::<Sum>().get();
            let flux = free[i].receive(&plane, n).unwrap();
            let ideal = w.lab.world().lamp();
            free[i].check(ideal);
            if unloaded[i] == 0 && flux > 0. && free[i].accepts(flux, false).unwrap() {
                unloaded[i] = k
            }
            let t = lamp[i].step(&plane, n).unwrap();
            heat[i].add(t.heat);
            if let Some(hit) = t.impact {
                assert_eq!(landing[i].0, 0);
                if hit.heat > 0. {
                    landing[i] = (k, hit.at.word())
                }
            }
            assert_eq!(lamp[i].wheels.axial, ideal.axial);
            let port = lamp[i].energy() + heat[i].get();
            let delta = (port - ideal.energy()).abs();
            assert!(delta < 1e-11);
            error[i] = error[i].max(delta);
            if k % n == 0 || t.impact.is_some() || t.throw.is_some() {
                let a = w.lab.audit();
                let total = a.energy() - a.source.energy() + port;
                assert!((total - s.price()).abs() < 3e-11);
                error[i] = error[i].max((total - s.price()).abs());
            }
        }
        if incoming.iter().any(|&e| e > 0.) {
            write!(planes, "{case},{n},{k}").unwrap();
            for (i, &e) in incoming.iter().enumerate() {
                if changed[i] == 0 && e != incoming[3] {
                    changed[i] = k
                }
                write!(planes, ",{:016x}", e.to_bits()).unwrap();
            }
            planes.push('\n')
        }
        let w = &worlds[0];
        if k == 6 * n {
            first = w.lab.world().receiver_energy();
            disconnect = isolated(w.lab.branch(Intervention::Disconnect), n);
            replace = isolated(w.lab.branch(Intervention::Replace), n);
        }
        if k == 10 * n {
            let c = &w.lab.contacts;
            qualifies = c.len() == 2
                && c[0].end < 6 * n
                && c[1].start > 6 * n
                && c[1].end < k
                && first > 0.
                && w.lab.world().receiver_energy() > first
                && w.first.is_some_and(|u| u > c[1].start && u <= c[1].end)
                && disconnect < 0.024
                && replace < 0.024;
        }
    }
    let early = worlds[0].first.unwrap_or(0);
    let valid = qualifies
        && worlds[1].first == Some(early)
        && worlds[1].change.is_some_and(|k| k > early)
        && worlds[2].change.is_some_and(|k| k > 10 * n)
        && worlds[2].first.is_some_and(|k| k > 10 * n)
        && worlds[3].first.is_none();
    for (i, w) in worlds.iter_mut().enumerate() {
        let a = w.lab.audit();
        let (step, mark) = landing[i];
        let l = lamp[i];
        writeln!(roads,"{case},{n},{},{},{},{},{},{},{},{},{},{step},{mark},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e}",
            w.history.name(),s.dose,s.tap,s.gap.unwrap().0,u8::from(valid),w.first.unwrap_or(0),w.change.unwrap_or(0),changed[i],unloaded[i],
            disconnect,replace,a.light(),a.source.axial,l.wheels.reference,l.wheels.moving,l.load.energy(),heat[i].get(),
            error[i],w.lab.balance_error,w.lab.momentum_error,w.lab.work_error,w.lab.unresolved.get(),w.lab.received.get()).unwrap()
    }
}

fn main() {
    let mut args = env::args_os().skip(1);
    let arg = args
        .next()
        .expect("witness_roads [--sample|--reserve] NEW_DIRECTORY");
    let small = arg == "--sample";
    let reserve = arg == "--reserve";
    let dir = PathBuf::from(if small || reserve {
        args.next().unwrap()
    } else {
        arg
    });
    assert!(args.next().is_none());
    fs::create_dir(&dir).unwrap();
    let mut planes = String::from("case,n,k,live,once,late,bare\n");
    let mut roads=String::from("case,n,past,dose,tap,opening,valid,press,change,difference,free,impact,stop,disconnect,replace,light,axial,R,T,strain,heat,loaded_error,road_error,momentum_error,work_error,unresolved,absorbed\n");
    if reserve {
        for n in [264, 288, 320, 384] {
            test("fine", nominal(n), &mut roads, &mut planes)
        }
        for n in [96, 192] {
            for (label, bias) in [
                ("left10", -0.01),
                ("left1", -0.001),
                ("right1", 0.001),
                ("right10", 0.01),
            ] {
                test(
                    label,
                    Setup {
                        bias: Some(bias),
                        ..nominal(n)
                    },
                    &mut roads,
                    &mut planes,
                );
            }
        }
    } else {
        for n in (8..=256).step_by(8) {
            if small && n != 64 {
                continue;
            }
            let s = nominal(n);
            test("base", s, &mut roads, &mut planes);
            if small || !matches!(n, 32 | 64 | 128) {
                continue;
            }
            test(
                "narrow",
                Setup {
                    gap: Some((0.012, 0.002)),
                    ..s
                },
                &mut roads,
                &mut planes,
            );
            for (j, ratio) in [0.99, 0.999, 0.9999, 1.0001, 1.001, 1.01]
                .into_iter()
                .enumerate()
            {
                test(
                    &format!("dose{j}"),
                    Setup {
                        dose: s.dose * ratio,
                        ..s
                    },
                    &mut roads,
                    &mut planes,
                );
                test(
                    &format!("tap{j}"),
                    Setup {
                        tap: s.tap * ratio,
                        ..s
                    },
                    &mut roads,
                    &mut planes,
                );
            }
        }
    }
    fs::write(dir.join("roads.csv"), roads).unwrap();
    fs::write(dir.join("planes.csv"), planes).unwrap();
}
