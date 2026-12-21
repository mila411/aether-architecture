use super::*;
const MID: usize = 96;
const SIZE: usize = 2 * MID;

// There is no other stock. At pitch 2, inward halves can share a ray.
// A charge is free to fire early if unaided local motion can pay.
pub fn focus() {
    println!("case,m,sine,pitch,planned,lit,paid,early,prepaid,prior_impacts,flying_before,removed,dose,landed,other,old_v,prior,gain,thermal,motion,formula,incremental,incremental_paid,offer,paid_here,other_jobs,loose_after,flying_after,input,escape,heat,error");
    for (name, pitch) in [
        ("cold", 2),
        ("intact", 2),
        ("missing", 2),
        ("wide", 3),
        ("tight", 1),
        ("short", 2),
    ] {
        for z in [0., 0.25, 0.5, 0.75, 1., -0.5, -1.] {
            for m in 1..=20 {
                let law = Law {
                    hops: 8,
                    capture: Capture::Mix(z),
                    ..Law::default()
                };
                let mut s = Sheet::new(SIZE, law, 0);
                for d in 1..=m {
                    s.sites[MID - pitch * d].loose = DOSE;
                    s.sites[MID + pitch * d].loose = DOSE;
                }
                let mut lab = Lab::new(&s);
                let (
                    mut paid,
                    mut early,
                    mut lit,
                    mut incident,
                    mut pre,
                    mut other,
                    mut sink,
                    mut before,
                ) = (0, 0, 0, Impact::default(), 0, 0, 0., 0);
                for t in 0..m {
                    let east = MID + pitch * (m - t);
                    let west = 2 * MID - east;
                    let source = |i: usize| i == west || i == east;
                    let front = |i| {
                        let last = i == east && t + 1 == m;
                        (
                            if source(i) && !(last && name == "short") {
                                flash(4.)
                            } else {
                                Beam::OFF
                            },
                            !(last && name == "missing"),
                        )
                    };
                    lit += 1 + usize::from(front(east).0.ray.energy() > 0.);
                    lab.quench = t + 1 == m && name != "intact";
                    let f = lab.tick(
                        &mut s,
                        front,
                        |i, e| {
                            if e.paid() {
                                if source(i) {
                                    paid += 1
                                } else {
                                    early += 1
                                }
                            }
                        },
                        |i, k| {
                            if i == MID {
                                incident = k
                            }
                        },
                    );
                    if t + 1 == m {
                        sink = f.removed;
                        before = f.start.flying + DOSE * f.paid as u64;
                        other = f.landed - incident.amount;
                    } else {
                        pre += f.landed
                    }
                }
                let dose = s.sites[MID].loose;
                let at = s.sites[MID].motion.energy();
                let prepaid = lab.jobs;
                let mut x = Event::default();
                lab.quench = false;
                let f = lab.tick(
                    &mut s,
                    |_| (Beam::OFF, true),
                    |i, e| {
                        if i == MID {
                            x = e
                        }
                    },
                    |_, _| {},
                );
                let prediction = 0.25 * z * z * incident.incident;
                // Test the earlier increment formula on exactly the same incoming state.
                let mut old = incident.prior;
                let v = old.speed();
                let dv = 0.5 * ((1. - z * z).sqrt() * v + z * incident.incident.sqrt() - v);
                old.right += dv;
                old.left += dv;
                let inc = law.foam.encounter(&mut old, Beam::OFF, dose >= DOSE);
                if name != "intact" {
                    assert!((x.offer - prediction).abs() < 1e-13);
                }
                println!("{name},{m},{z},{pitch},{},{lit},{paid},{early},{prepaid},{pre},{before},{sink},{dose},{},{other},{},{},{},{},{at},{prediction},{},{},{},{},{},{},{},{},{},{},{}",
        2*m,incident.amount,incident.prior.speed(),incident.prior.energy(),incident.gain(),incident.heat,inc.offer,bit(inc.paid()),x.offer,bit(x.paid()),f.paid-usize::from(x.paid()),s.sites[MID].loose,f.end.flying,lab.input,lab.out,f.end.heat,lab.error);
            }
        }
    }
}
