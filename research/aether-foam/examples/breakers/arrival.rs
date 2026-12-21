use super::*;

/// The labels, interventions and fits below are entirely on the bench.
#[derive(Clone, Copy)]
struct Hit {
    time: usize,
    site: usize,
    amp: f64,
}
fn on(t: usize, a: f64) -> Hit {
    Hit {
        time: t,
        site: C + 2 * t,
        amp: a,
    }
}

pub(super) fn cut(s: &mut Water, name: &str) {
    let zero = Motion::default();
    match name {
        "erase" => s.field.fill(zero),
        "old" => s.field[C] = zero,
        "seat" => s.field[C + 16] = zero,
        "remove" => s.field[C + 4..=C + 12].fill(zero),
        "packet" => {
            let mut blank = Water::new(N, s.material, s.edge);
            blank.field[C + 4..=C + 12].copy_from_slice(&s.field[C + 4..=C + 12]);
            *s = blank;
        }
        "centre" => s.field[C + 8] = zero,
        "reverse" => s.field[C + 4..=C + 12]
            .iter_mut()
            .for_each(|m| *m = m.reversed()),
        "scatter" => s.field[C + 4..=C + 12]
            .iter_mut()
            .step_by(2)
            .for_each(|m| *m = m.reversed()),
        "turn" => s.field[C + 4..=C + 12]
            .iter_mut()
            .for_each(|m| *m = m.reflected()),
        "translate" | "follow" => s.field.rotate_right(4),
        _ => {}
    }
}

#[derive(Default)]
struct Sample {
    previous: usize,
    receptions: usize,
    starts: usize,
    active: bool,
    gap: usize,
    virgin: bool,
    motion: Motion,
    now: Event,
    actions: usize,
    other: usize,
    incident: f64,
    removed: f64,
    energy: f64,
    balance: f64,
    error: f64,
}
fn trial(name: &str, first: &[Hit], last: Hit, material: Material) -> Sample {
    let mut s = Water::new(N, material, Boundary::Open);
    let mut a = Record::new(N);
    let mut m = Sample::default();
    if name == "seed" {
        // No earlier lamp. One independently prepared travelling component.
        s.field[C].right = 1.6 * 0.5_f64.sqrt();
        a.removed -= s.energy();
    }
    let mut lit = false;
    let mut connected = false;
    for t in 0..=last.time + 16 {
        if t == 4 {
            let old = s.energy();
            cut(&mut s, name);
            a.removed += old - s.energy();
        }
        if (name == "clear_early" && t < last.time) || (name == "clear_now" && t == last.time) {
            a.removed += s.field[last.site].energy();
            s.field[last.site] = Motion::default();
        }
        s.material.conversion = if t == 0 && name.starts_with("mute") {
            0.
        } else {
            material.conversion
        };
        let hit = if t == last.time {
            Some(last)
        } else {
            first.iter().find(|p| p.time == t).copied()
        };
        if t == last.time {
            m.motion = s.field[last.site];
            m.virgin = !a.ever[last.site];
            m.gap = a.quiet;
            m.active = connected;
        }
        let bright = hit.is_some_and(|p| p.amp != 0.);
        if bright && !lit {
            m.starts += 1
        }
        lit = bright;
        let f = a.step(
            &mut s,
            |i| {
                (
                    hit.filter(|h| h.site == i)
                        .map_or(Beam::OFF, |h| flash(h.amp)),
                    true,
                )
            },
            |i, y| {
                if t == last.time && i == last.site {
                    m.now = y
                } else if y.paid() {
                    m.other += 1
                }
                if t < last.time && bright && hit.is_some_and(|h| h.site == i) {
                    m.previous += 1;
                    m.receptions += usize::from(y.active);
                }
            },
        );
        connected = f.active != 0;
    }
    m.incident = a.ledger.input;
    m.removed = a.removed;
    m.energy = s.energy();
    m.actions = a.actions;
    m.error = a.error;
    m.balance = (a.ledger.input - a.ledger.spent() - a.removed - m.energy).abs();
    m
}
fn report(name: &str, first: &[Hit], last: Hit) {
    let a = trial(name, first, last, Material::default());
    let y = a.now;
    println!(
        "{name},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
        last.time,
        last.site,
        last.amp,
        a.previous,
        a.receptions,
        a.starts,
        a.gap,
        bit(a.virgin),
        a.motion.right,
        a.motion.left,
        bit(y.active),
        y.light.even,
        y.light.odd,
        y.offer,
        bit(y.paid()),
        a.other,
        a.actions,
        a.incident,
        a.removed,
        a.energy,
        a.balance,
        a.error,
        y.reflected.energy(),
        bit(a.active),
        first.first().map_or(0., |h| h.amp),
        first.last().map_or(0., |h| h.amp)
    );
}

pub fn histories() {
    println!("case,t,site,amp,previous,receptions,starts,gap,virgin,right,left,active,even,odd,offer,paid,other,actions,input,removed,energy,balance,error,reflected,preceding,first_amp,last_prior_amp");
    let finish = on(8, 4.);
    let p = on(0, 4.);
    for name in [
        "base",
        "erase",
        "old",
        "seat",
        "remove",
        "packet",
        "centre",
        "turn",
        "reverse",
        "scatter",
        "translate",
        "mute",
    ] {
        report(name, &[p], finish);
    }
    report(
        "moved",
        &[p],
        Hit {
            site: finish.site + 4,
            ..finish
        },
    );
    report(
        "follow",
        &[p],
        Hit {
            site: finish.site + 4,
            ..finish
        },
    );
    report("cold", &[], finish);
    report("seed", &[], finish);
    report("clear_early", &[p], finish);
    report("clear_now", &[p], finish);
    report("empty", &[p], on(8, 0.));
    report(
        "mirror",
        &[p],
        Hit {
            site: C - 16,
            ..finish
        },
    );
    report("fixed", &[p], Hit { site: C, ..finish });
    report("cross", &[p], on(8, -4.));
    report("back", &[on(0, -4.)], on(8, -4.));
    report("weak", &[on(0, 2.)], finish);
    report("strong", &[on(0, 6.)], finish);
    report("single", &[], on(8, 32f64.sqrt()));
    report("touch", &[on(7, 4.)], finish);
    report(
        "touch_fixed",
        &[Hit {
            time: 7,
            site: finish.site,
            ..p
        }],
        finish,
    );
    let continuous: Vec<_> = (0..8).map(|t| on(t, 2f64.sqrt())).collect();
    report("continuous", &continuous, finish);
    let even: Vec<_> = (0..8).map(|t| on(t, (32. / 9.0_f64).sqrt())).collect();
    report("uniform", &even, on(8, (32. / 9.0_f64).sqrt()));
    let steps: Vec<_> = [0, 8, 16, 30].into_iter().map(|t| on(t, 4.)).collect();
    for (j, name) in ["first", "second", "third", "fourth"]
        .into_iter()
        .enumerate()
    {
        report(name, &steps[..j], steps[j]);
    }
    let far = Hit {
        time: 0,
        site: 32,
        amp: 4.,
    };
    report("outside", &[far], finish);
    report("outside_three", &[far, on(6, 4.)], on(14, 4.));
    report("outside_two", &[on(6, 4.)], on(14, 4.));
    // Match the surviving pressure by changing the incident dose in
    // a preparation that could not radiate. Invert K(E)=2aE/(1+a²E).
    let k = 3.2 * 0.5_f64.sqrt();
    report("mute_matched", &[on(0, inverse(k))], finish);
    // Now keep every material coefficient fixed. Pick the second of
    // two earlier drives in the same cone to match one earlier drive.
    let right = |x: &[Hit]| trial("", x, finish, Material::default()).motion.right;
    let target = right(&[p]);
    let (mut lo, mut hi) = (0., 4.);
    let early = on(0, 2.);
    assert!(right(&[early, on(3, lo)]) < target && right(&[early, on(3, hi)]) > target);
    for _ in 0..60 {
        let m = (lo + hi) / 2.;
        if right(&[early, on(3, m)]) < target {
            lo = m
        } else {
            hi = m
        }
    }
    for (name, x) in [("match_low", lo), ("match_high", hi)] {
        report(name, &[early, on(3, x)], finish);
    }
    // Also fix the total incident energy. Turn over the earlier face.
    let pair = |u: f64| [on(0, -u), on(3, (16. - u * u).sqrt())];
    let (mut lo, mut hi) = (0., 4.);
    assert!(right(&pair(lo)) > target && right(&pair(hi)) < target);
    for _ in 0..60 {
        let m = (lo + hi) / 2.;
        if right(&pair(m)) > target {
            lo = m
        } else {
            hi = m
        }
    }
    report("dose_low", &pair(lo), finish);
    report("dose_high", &pair(hi), finish);
}
pub fn timing() {
    println!(
        "stride,spread,t,offset,site,gap,virgin,right,left,even,odd,offer,paid,other,balance,error"
    );
    for (stride, spread) in [(2, 0.125), (2, 0.), (2, 0.0625), (2, 0.25), (1, 0.125)] {
        for t in 1..=32 {
            for offset in -8..=8 {
                let site = (C as isize + stride as isize * t as isize + offset) as usize;
                let x = trial(
                    "",
                    &[on(0, 4.)],
                    Hit {
                        time: t,
                        site,
                        amp: 4.,
                    },
                    Material {
                        stride,
                        spread,
                        ..Material::default()
                    },
                );
                println!(
                    "{stride},{spread},{t},{offset},{site},{},{},{},{},{},{},{},{},{},{},{}",
                    x.gap,
                    bit(x.virgin),
                    x.motion.right,
                    x.motion.left,
                    x.now.light.even,
                    x.now.light.odd,
                    x.now.offer,
                    bit(x.now.paid()),
                    x.other,
                    x.balance,
                    x.error
                );
            }
        }
    }
}

/// All subsets of the nine sites supporting the right packet at t=4.
/// The second intervention flips the omitted sites instead of deleting
/// them, retaining the energy of every site before subsequent mixing.
pub fn fragments() {
    println!("case,mask,kept,before,after,removed,right,predicted,even,odd,offer,paid,other,heat,energy,balance,error");
    let mut donor = Water::new(N, Material::default(), Boundary::Open);
    for t in 0..4 {
        donor.step(
            |i| {
                (
                    if t == 0 && i == C {
                        flash(4.)
                    } else {
                        Beam::OFF
                    },
                    true,
                )
            },
            |_, _| {},
        );
    }
    let before = donor.energy();
    let weights = &donor.field[C + 4..=C + 12];
    for name in ["keep", "sign"] {
        for mask in 0_u32..512 {
            let mut s = donor.clone();
            let mut a = Record::new(N);
            let mut predicted = 0.;
            for (k, m) in s.field[C + 4..=C + 12].iter_mut().enumerate() {
                if mask & (1 << k) == 0 {
                    m.right *= if name == "keep" { 0. } else { -1. };
                }
                predicted += m.right * weights[8 - k].right / (1.6 * 0.5_f64.sqrt());
            }
            let after = s.energy();
            let mut arriving = 0.;
            let mut y = Event::default();
            for t in 4..=24 {
                if t == 8 {
                    arriving = s.field[C + 16].right;
                }
                a.step(
                    &mut s,
                    |i| {
                        (
                            if t == 8 && i == C + 16 {
                                flash(4.)
                            } else {
                                Beam::OFF
                            },
                            true,
                        )
                    },
                    |i, x| {
                        if t == 8 && i == C + 16 {
                            y = x
                        }
                    },
                );
            }
            let balance = (after + a.ledger.input - a.ledger.spent() - s.energy()).abs();
            println!("{name},{mask},{},{before},{after},{},{arriving},{predicted},{},{},{},{},{},{},{},{balance},{}",
            mask.count_ones(),before-after,y.light.even,y.light.odd,y.offer,bit(y.paid()),a.actions-usize::from(y.paid()),a.ledger.heat,s.energy(),a.error);
        }
    }
}

/// Post hoc controls. The background is either initial motion or a
/// uniform continuous illumination. It contains no reference to an event.
pub fn background() {
    println!("case,size,first,test,initial,input,dark_input,gap,inactive,quietest,weakest,prior,local_active,right,left,even,odd,offer,paid,other,count,before_jobs,energy,spent,balance,error");
    for name in ["drift", "common", "opposed", "leak"] {
        for level in [
            0.,
            2f64.powi(-40),
            2f64.powi(-30),
            2f64.powi(-20),
            2f64.powi(-16),
            2f64.powi(-12),
            2f64.powi(-10),
            2f64.powi(-8),
            2f64.powi(-6),
            2f64.powi(-5),
            2f64.powi(-4),
            2f64.powi(-3),
            0.25,
            0.5,
            1.,
        ] {
            for (first, test) in [(false, false), (false, true), (true, false), (true, true)] {
                let mut s = Water::new(N, Material::default(), Boundary::Open);
                let m = level * std::f64::consts::FRAC_1_SQRT_2;
                let bias = match name {
                    "drift" => Motion {
                        right: level,
                        left: 0.,
                    },
                    "common" => Motion { right: m, left: m },
                    "opposed" => Motion { right: m, left: -m },
                    _ => Motion::default(),
                };
                s.field.fill(bias);
                let initial = s.energy();
                let mut a = Record::new(N);
                let mut hit = Event::default();
                let mut test_motion = Motion::default();
                let (mut gap, mut off, mut minimum, mut faintest, mut earlier, mut jobs, mut input) =
                    (0, 0, N, f64::INFINITY, false, 0, 0.);
                for t in 0..=24 {
                    if t == 8 {
                        gap = a.quiet;
                        test_motion = s.field[C + 16];
                        earlier = a.ever[C + 16];
                        jobs = a.actions;
                    }
                    let f = a.step(
                        &mut s,
                        |i| {
                            let x =
                                if (first && t == 0 && i == C) || (test && t == 8 && i == C + 16) {
                                    4.
                                } else if name == "leak" {
                                    level
                                } else {
                                    0.
                                };
                            (flash(x), true)
                        },
                        |i, y| {
                            if t == 8 && i == C + 16 {
                                hit = y
                            }
                        },
                    );
                    if (1..8).contains(&t) {
                        off += usize::from(f.active == 0);
                        minimum = minimum.min(f.active);
                        faintest = faintest.min(f.l.emitted);
                        input += f.l.input;
                    }
                }
                let balance = (a.ledger.input + initial - a.ledger.spent() - s.energy()).abs();
                println!("{name},{level},{},{},{initial},{},{input},{gap},{off},{minimum},{faintest},{},{},{},{},{},{},{},{},{},{},{jobs},{},{},{balance},{}",
                 bit(first),bit(test),a.ledger.input,bit(earlier),bit(hit.active),test_motion.right,test_motion.left,
                 hit.light.even,hit.light.odd,hit.offer,bit(hit.paid()),a.actions-usize::from(hit.paid()),a.actions,s.energy(),a.ledger.spent(),a.error);
            }
        }
    }
}
