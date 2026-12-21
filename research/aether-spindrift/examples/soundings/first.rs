use super::*;

pub fn flights() {
    println!("case,hops,t,mass,amp,distributed,input,active,offer,paid,here,far,jobs,work,immediate,received,kinetic_in,gain,waste,at_far,old_v,new_v,loose_source,loose_far,flying,loose,motion,kinetic,heat,light,reflected,dump,escape,momentum,drained,ceiling,error");
    for (name, hops, capture, dist, amp) in [
        ("unit", 2, Capture::Mix(0.5), true, 4.),
        ("free", 2, Capture::Pass, true, 4.),
        ("fast", 8, Capture::Mix(0.5), false, 4.),
        ("abundant", 8, Capture::Mix(0.5), true, 4.),
        ("cold", 8, Capture::Mix(0.5), false, 4.),
        ("dump", 8, Capture::Mix(0.), false, 4.),
        ("matched", 8, Capture::Matched(0.5), false, 4.),
        ("reverse", 8, Capture::Mix(-0.5), false, 4.),
        ("rear", 8, Capture::Mix(0.5), false, -4.),
        ("idle", 8, Capture::Mix(0.5), false, 4.),
        ("pass", 8, Capture::Pass, true, 4.),
        ("late", 7, Capture::Mix(0.5), false, 4.),
        ("foam", 2, Capture::Mix(0.5), true, 4.),
    ] {
        let mut law = Law {
            hops,
            capture,
            ..Law::default()
        };
        if name == "foam" {
            law.foam.restitution = 1.
        }
        let mut s = single(N, law, dist);
        let mut lab = Lab::new(&s);
        for t in 0..=80 {
            let removed = if t == 1 && name == "cold" {
                drain(&mut s)
            } else {
                0.
            };
            let (mut near, mut far, mut pay) = (false, Event::default(), Impact::default());
            let f = lab.tick(
                &mut s,
                |i| {
                    (
                        if t == 0 && i == 0 {
                            flash(amp)
                        } else {
                            Beam::OFF
                        },
                        t != 0 || name != "idle",
                    )
                },
                |i, e| {
                    if i == 0 {
                        near = e.paid()
                    }
                    if i == N / 2 {
                        far = e
                    }
                },
                |i, x| {
                    if i == N / 2 {
                        pay = x
                    }
                },
            );
            let z = f.end;
            println!("{name},{hops},{t},{},{amp},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{removed},{},{}",
              law.mass(),bit(dist),f.input,f.active,far.offer,f.paid,bit(near),bit(far.paid()),lab.jobs,f.work,f.immediate,
              f.landed,law.kinetic(f.landed),f.delta,f.waste,pay.amount,pay.prior.speed(),pay.after.speed(),
              s.sites[0].loose,s.sites[N/2].loose,z.flying,z.loose,z.motion,z.kinetic,z.heat,f.light,f.reflection,
              f.absorbed,lab.out,z.momentum,law.foam.ceiling(z.usable()),lab.error);
        }
    }
}

pub fn witness() {
    println!("case,t,sine,first,connected,jobs,control_jobs,impacts,flying,loose_diff,flight_diff,heat_diff,heat_gap,motion_diff,light_diff,response_diff,state_equal,heat_equal,active_equal,source_heat,control_heat,source_loose,far_loose,stored,control_stored,error");
    for (name, hops, capture) in [
        ("uniform", 2, Capture::Mix(0.)),
        ("weak", 2, Capture::Mix(0.)),
        ("slow", 1, Capture::Mix(0.)),
        ("holes", 2, Capture::Mix(0.)),
        ("missing", 2, Capture::Mix(0.)),
        ("coherent", 2, Capture::Mix(0.5)),
        ("cross", 2, Capture::Mix(320. / 1049.)),
        ("pass", 2, Capture::Pass),
        ("point", 2, Capture::Mix(0.)),
        ("point_mix", 2, Capture::Mix(0.5)),
    ] {
        let law = Law {
            hops,
            capture,
            ..Law::default()
        };
        let mut paid = Sheet::new(N, law, DOSE);
        let mut idle = paid.clone();
        let mut a = Lab::new(&paid);
        let mut b = Lab::new(&idle);
        for t in 0..=80 {
            let src = |i: usize| {
                if t == 0 && (!name.starts_with("point") || i == 0) {
                    flash(if name == "weak" { 2. } else { 4. })
                } else {
                    Beam::OFF
                }
            };
            let connected = |i: usize| {
                t > 0
                    || match name {
                        "holes" => i % 2 == 0,
                        "missing" => i != 0,
                        _ => true,
                    }
            };
            let mut record = [Event::default(); N];
            let f = a.tick(
                &mut paid,
                |i| (src(i), connected(i)),
                |i, y| record[i] = y,
                |_, _| {},
            );
            let (mut optical, mut acts) = (0f64, 0);
            let g = b.tick(
                &mut idle,
                |i| (src(i), t > 0),
                |i, y| {
                    let x = record[i];
                    for (j, k) in x
                        .reflected
                        .components()
                        .into_iter()
                        .zip(y.reflected.components())
                    {
                        optical = optical.max((j - k).abs());
                    }
                    optical = optical
                        .max((x.light.odd - y.light.odd).abs())
                        .max((x.light.even - y.light.even).abs());
                    acts += usize::from(x.paid() != y.paid());
                },
                |_, _| {},
            );
            let mut heat = 0f64;
            let mut motion = 0f64;
            let mut loose = 0;
            for (p, q) in paid.sites.iter().zip(&idle.sites) {
                heat = heat.max((p.heat - q.heat).abs());
                motion = motion
                    .max((p.motion.right - q.motion.right).abs())
                    .max((p.motion.left - q.motion.left).abs());
                loose += p.loose.abs_diff(q.loose);
            }
            let traffic = paid
                .stream
                .iter()
                .zip(&idle.stream)
                .filter(|(x, y)| x != y)
                .count();
            let sine = if let Capture::Mix(x) = capture { x } else { 0. };
            let full = paid == idle;
            let dyn_equal = motion == 0. && traffic == 0 && loose == 0;
            println!("{name},{t},{sine},{},{},{},{},{},{},{loose},{traffic},{heat},{},{motion},{optical},{acts},{},{},{},{},{},{},{},{},{},{}",
                f.input,(0..N).filter(|&i|connected(i)).count(),a.jobs,b.jobs,f.landed,f.end.flying,f.end.heat-g.end.heat,
                bit(full),bit(heat==0.),bit(dyn_equal),paid.sites[0].heat,idle.sites[0].heat,paid.sites[0].loose,paid.sites[N/2].loose,f.end.usable(),g.end.usable(),a.error.max(b.error));
        }
    }
}
