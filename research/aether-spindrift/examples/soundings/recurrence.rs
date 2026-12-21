use super::*;

// Counterfactual at the second impact, after identical earlier flights.
// Persist the prior motion unattenuated and put all of K into heat.
fn offer(law: Law, mut old: Motion) -> f64 {
    law.foam.encounter(&mut old, Beam::OFF, false).offer
}

pub fn returns() {
    println!("n,hops,spread,amp,mass,one,two,three,second_at,third_at,second_gap,third_gap,second_offer,third_offer,second_thermal,third_thermal,second_matched,third_matched,jobs,here,last,doses_landed,flying,loose_source,loose_far,heat,escape,ceiling,error");
    for n in [8, 12, 16, 24, 31, 32, 40, 48] {
        for hops in 1..=8 {
            for d in [
                0.,
                1. / 256.,
                1. / 128.,
                1. / 64.,
                1. / 32.,
                3. / 64.,
                1. / 16.,
                3. / 32.,
                1. / 8.,
                3. / 16.,
            ] {
                for amp in [3., 4., 6.] {
                    let mut law = Law {
                        hops,
                        ..Law::default()
                    };
                    law.foam.spread = d;
                    let mut s = single(n, law, false);
                    let mut lab = Lab::new(&s);
                    let mut launch = [-1i32; 3];
                    let mut place = [-1i32; 3];
                    let mut gap = [-1i32; 3];
                    let mut at = [0.; 3];
                    let mut thermal = [0.; 3];
                    let mut matched = [0.; 3];
                    let (mut here, mut last, mut hit, mut deposit) = (0, -1, -1, 0);
                    for t in 0..=128 {
                        let before = lab.jobs;
                        let f = lab.tick(
                            &mut s,
                            |i| {
                                (
                                    if t == 0 && i == 0 {
                                        flash(amp)
                                    } else {
                                        Beam::OFF
                                    },
                                    true,
                                )
                            },
                            |i, e| {
                                if e.paid() {
                                    if before < 3 {
                                        launch[before] = t;
                                        place[before] = i as i32;
                                        gap[before] = if hit >= 0 { t - hit } else { -1 };
                                        at[before] = e.offer;
                                    }
                                    last = t;
                                    here += usize::from(i == 0);
                                }
                            },
                            |i, k| {
                                if k.amount == DOSE {
                                    deposit += 1;
                                    if deposit < 3 {
                                        assert_eq!(i, if deposit == 1 { n / 2 } else { 0 });
                                        thermal[deposit] = offer(law, k.prior);
                                        let mut test = Site {
                                            motion: k.prior,
                                            ..Site::default()
                                        };
                                        test.settle(
                                            Law {
                                                capture: Capture::Matched(0.5),
                                                ..law
                                            },
                                            k.amount,
                                        );
                                        matched[deposit] = offer(law, test.motion);
                                    }
                                }
                            },
                        );
                        if f.landed > 0 {
                            hit = t + 1;
                        }
                        assert!(f.paid <= 1);
                    }
                    let z = s.state();
                    println!("{n},{hops},{d},{amp},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{here},{last},{},{},{},{},{},{},{},{}",
          law.mass(),launch[0],launch[1],launch[2],place[1],place[2],gap[1],gap[2],at[1],at[2],thermal[1],thermal[2],matched[1],matched[2],
          lab.jobs,lab.deposited/DOSE,z.flying,s.sites[0].loose,s.sites[n/2].loose,z.heat,lab.out,law.foam.ceiling(z.usable()),lab.error);
                }
            }
        }
    }
}

#[derive(Default)]
struct Test {
    time: i32,
    place: i32,
    crash: i32,
    gain: f64,
    here: f64,
    far: f64,
    peak: f64,
    jobs: usize,
    error: f64,
    ceiling: f64,
}
fn trial(hops: usize, spread: f64, amp: f64, capture: Capture, stock: u64) -> Test {
    let mut law = Law {
        hops,
        capture,
        ..Law::default()
    };
    law.foam.spread = spread;
    let mut s = single(N, law, false);
    s.sites[0].loose = stock * DOSE;
    let mut lab = Lab::new(&s);
    let mut r = Test {
        time: -1,
        place: -1,
        crash: -1,
        ..Test::default()
    };
    for t in 0..=96 {
        let f = lab.tick(
            &mut s,
            |i| {
                (
                    if i == 0 && t == 0 {
                        flash(amp)
                    } else {
                        Beam::OFF
                    },
                    true,
                )
            },
            |i, e| {
                if t > 0 && r.time < 0 {
                    if i == 0 && stock > 1 {
                        r.here = r.here.max(e.offer)
                    }
                    if i == N / 2 && r.crash >= 0 {
                        r.far = r.far.max(e.offer)
                    }
                    if e.paid() {
                        r.time = t;
                        r.place = i as i32;
                        r.peak = e.offer;
                    }
                }
            },
            |_, _| {},
        );
        if r.crash < 0 && f.landed > 0 {
            r.crash = t + 1;
            r.gain = f.delta;
        }
        if r.crash >= 0 && law.foam.ceiling(f.end.usable()) < law.foam.quantum {
            break;
        }
    }
    r.jobs = lab.jobs;
    r.error = lab.error;
    r.ceiling = law.foam.ceiling(s.state().usable());
    r
}
pub fn delayed() {
    println!("stock,hops,spread,amp,hit,gain,again,where,offer,jobs,thermal,thermal_jobs,thermal_peak,match,match_jobs,match_peak,reverse,reverse_jobs,reverse_peak,ceiling,error");
    for stock in [1, 2] {
        for hops in 2..=8 {
            for d in [
                0.,
                1. / 512.,
                1. / 256.,
                1. / 128.,
                1. / 64.,
                1. / 32.,
                1. / 16.,
                3. / 32.,
                1. / 8.,
                3. / 16.,
            ] {
                for j in 9..=24 {
                    let a = j as f64 / 4.;
                    let run = |c| trial(hops, d, a, c, stock);
                    let r = run(Capture::Mix(0.5));
                    let b = run(Capture::Mix(0.));
                    let c = run(Capture::Matched(0.5));
                    let z = run(Capture::Mix(-0.5));
                    println!(
                        "{stock},{hops},{d},{a},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
                        r.crash,
                        r.gain,
                        r.time,
                        r.place,
                        r.peak,
                        r.jobs,
                        b.time,
                        b.jobs,
                        b.here.max(b.far),
                        c.time,
                        c.jobs,
                        c.here.max(c.far),
                        z.time,
                        z.jobs,
                        z.here.max(z.far),
                        r.ceiling.max(b.ceiling).max(c.ceiling).max(z.ceiling),
                        r.error.max(b.error).max(c.error).max(z.error)
                    );
                }
            }
        }
    }
}
