use super::*;
use light::*;

struct Trial {
    lamps: Lamps,
    air: Medium,
    floor: f64,
    end: usize,
}

impl Trial {
    fn run(&self, label: &str, index: f64, trace: bool) {
        let mut account = Account::default();
        let mut s = Sheet::new(SAMPLES, self.air, Boundary::Open);
        let mut r = Counter {
            floor: self.floor,
            ..Counter::default()
        };
        let mut record = Record::new(SAMPLES);
        let lamp = &self.lamps;
        let last = lamp
            .pairs
            .iter()
            .map(|p| p.start + p.gap)
            .max()
            .unwrap_or(0);
        let sign = |k| match lamp.pairs.get(k) {
            Some(Pair {
                back_first: true, ..
            }) => -1,
            Some(_) => 1,
            None => 0,
        };
        let a = sign(0);
        let b = sign(1);
        let truth = if b == 0 {
            "neither"
        } else if a == b {
            "equal"
        } else {
            "opposite"
        };
        let mut peak = 0f64;
        let mut least = f64::INFINITY;
        let mut after = 0.;
        let mut lit = 0;
        let mut passage = 0;
        for t in 0..=self.end {
            let v = View::inspect(&s);
            record.observe(&s, v, t, last);
            let bill = account.step(&mut s, lamp.input(t, SAMPLES, Boundary::Open));
            let out = bill.transmitted;
            r.listen(out);
            if r.receiving {
                least = least.min(out);
                lit += 1;
            }
            if record.birth.is_some() {
                after += out;
                peak = peak.max(out);
                if r.receiving {
                    passage += 1;
                }
            }
            if trace {
                println!(
                    "{a},{b},{t},{},{},{},{},{out},{},{},{},{},{},{},{},{},{}",
                    v.open,
                    v.pieces,
                    v.total,
                    bill.input,
                    r.pulses,
                    bill.returned,
                    bill.heat,
                    bill.escaped,
                    s.energy(),
                    v.peak,
                    v.support,
                    u8::from(record.birth.is_some()),
                    account.peak
                );
            }
        }
        if !trace {
            let birth = record.birth.unwrap_or_default();
            let bill = account.bill;
            let valid = birth.distance > 0 && !r.receiving;
            let answer = r.answer();
            if !least.is_finite() {
                least = 0.;
            }
            let result = match answer {
                "abstain" => "abstain",
                _ if answer != truth => "wrong",
                _ if valid => "correct",
                _ => "unqualified",
            };
            println!("{label},{index},{a},{b},{truth},{},{},{},{},{},{},{},{},{},{lit},{passage},{least},{peak},{after},{answer},{result},{},{},{},{},{},{},{}",
                self.end,last,birth.contact,birth.gap,birth.distance,birth.pieces,r.pulses,u8::from(r.receiving),u8::from(valid),
                bill.input,bill.returned,bill.transmitted,bill.heat,bill.escaped,s.energy(),account.peak);
        }
    }
}

pub fn loaded() {
    println!("first,second,t,sites,pieces,capacity,input,output,pulses,reflected,heat,escaped,stored_after,peak,support,late,error");
    for a in [false, true] {
        for b in [false, true] {
            Trial {
                lamps: Lamps::standard(a, b),
                air: Medium::default(),
                floor: 0.,
                end: LAST,
            }
            .run("nominal", 0., true);
        }
    }
}

const RESULTS:&str="change,value,first,second,truth,horizon,last,birth,blackout,distance,pieces,pulses,on,valid,lit,late,weakest,peak,output,answer,result,dose,reflected,passed,heat,escaped,stored,error";
pub fn challenge() {
    println!("{RESULTS}");
    cases(|trial, label, value| trial.run(label, value, false));
}

pub fn buckets() {
    println!("change,value,first,second,through,raw,selected,spill,raw_first,selected_first,raw_last,selected_last,raw_on,selected_on,passed,total,pilot,refused,error");
    cases(|trial, label, value| {
        let src = trial.lamps.with_vertical_pilot();
        let sign = |k| match src.pairs.get(k) {
            Some(Pair {
                back_first: true, ..
            }) => -1,
            Some(_) => 1,
            None => 0,
        };
        let mut s = Sheet::new(SAMPLES, trial.air, Boundary::Open);
        let mut meters = [Counter {
            floor: trial.floor,
            ..Counter::default()
        }; 4];
        let mut first = [None; 4];
        let mut last = [None; 4];
        let mut sums = [0.; 4];
        let mut error = 0f64;
        for t in 0..=trial.end {
            let before = s.energy();
            let (l, b) = src.receive(&mut s, t);
            error = error.max((before + l.input - l.spent() - s.energy()).abs());
            assert!(b.total <= l.returned + l.transmitted + 1e-11);
            assert!(b.selected <= l.transmitted + 1e-11);
            for (k, y) in [
                l.transmitted,
                b.total,
                b.selected,
                b.selected + 1e-6 * (b.total - b.selected),
            ]
            .into_iter()
            .enumerate()
            {
                meters[k].listen(y);
                sums[k] += y;
                if meters[k].receiving {
                    first[k].get_or_insert(t);
                    last[k] = Some(t);
                }
            }
        }
        println!(
            "{label},{value},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{error}",
            sign(0),
            sign(1),
            meters[0].pulses,
            meters[1].pulses,
            meters[2].pulses,
            meters[3].pulses,
            first[1].unwrap_or(trial.end + 1),
            first[2].unwrap_or(trial.end + 1),
            last[1].unwrap_or(trial.end + 1),
            last[2].unwrap_or(trial.end + 1),
            u8::from(meters[1].receiving),
            u8::from(meters[2].receiving),
            sums[0],
            sums[1],
            sums[2],
            sums[1] - sums[2]
        );
    });
}

fn cases(mut visit: impl FnMut(&Trial, &str, f64)) {
    for a in [false, true] {
        for b in [false, true] {
            let base = || Trial {
                lamps: Lamps::standard(a, b),
                air: Medium::default(),
                floor: 0.,
                end: LAST,
            };
            visit(&base(), "nominal", 0.);
            for (feature, values) in [
                (
                    "delay",
                    &[
                        -20., -16., -12., -8., -6., -4., -3., -2., -1., 1., 2., 3., 4., 6., 8.,
                        12., 16., 20.,
                    ][..],
                ),
                (
                    "separation",
                    &[
                        24., 32., 40., 47., 48., 49., 55., 56., 57., 62., 63., 65., 66., 71., 72.,
                        80., 88., 96.,
                    ],
                ),
                ("shift", &[-80., -25., -1., 1., 25., 80.]),
                (
                    "second_amp",
                    &[
                        1.5, 1.75, 1.875, 1.9375, 1.96875, 2.03125, 2.0625, 2.125, 2.25, 2.5,
                    ],
                ),
                ("width", &[1., 3., 5., 9., 11., 13., 15.]),
                (
                    "gap",
                    &[
                        1., 2., 3., 4., 5., 6., 7., 9., 10., 11., 12., 13., 14., 15., 16.,
                    ],
                ),
                (
                    "spread",
                    &[
                        0., 0.03125, 0.0625, 0.09375, 0.15625, 0.1875, 0.25, 0.3125, 0.375, 0.5,
                    ],
                ),
                (
                    "yield",
                    &[
                        0.3, 0.375, 0.4375, 0.46875, 0.484375, 0.515625, 0.53125, 0.5625, 0.625,
                        0.75, 0.875, 0.95,
                    ],
                ),
                (
                    "pilot",
                    &[
                        0.,
                        1. / 256.,
                        1. / 128.,
                        1. / 64.,
                        1. / 48.,
                        1. / 24.,
                        1. / 16.,
                        1. / 12.,
                        1. / 8.,
                        1. / 4.,
                        0.5,
                        1.,
                    ],
                ),
                ("face", &[-1.]),
                ("leak", &[1e-12, 1e-8, 1e-4, 0.01, 0.1]),
                (
                    "detector",
                    &[
                        1e-8, 1e-6, 1e-5, 1e-4, 2e-4, 3e-4, 5e-4, 8e-4, 1e-3, 2e-3, 5e-3, 1e-2,
                    ],
                ),
            ] {
                for &value in values {
                    let mut u = base();
                    let p = &mut u.lamps.pairs;
                    match feature {
                        "delay" => p[usize::from(value > 0.)].start = f64::abs(value) as usize,
                        "separation" => {
                            p[1].site = p[0].site + value as usize;
                        }
                        "shift" => {
                            for k in p {
                                k.site = (k.site as isize + value as isize) as usize;
                            }
                        }
                        "second_amp" => p[1].amplitude = value,
                        "width" => {
                            for k in p {
                                k.radius = value as usize / 2;
                            }
                        }
                        "gap" => {
                            for k in p {
                                k.gap = value as usize;
                            }
                        }
                        "spread" => u.air.spread = value,
                        "yield" => u.air.yield_speed = value,
                        "pilot" => u.lamps.front.ray = H * value,
                        "face" => u.lamps.front.back = true,
                        "leak" => u.air.leak = value,
                        "detector" => u.floor = value,
                        _ => unreachable!(),
                    }
                    visit(&u, feature, value);
                }
            }
            if !b {
                let mut u = base();
                u.lamps.pairs.pop();
                visit(&u, "sources", 1.);
                if !a {
                    u.lamps.pairs.clear();
                    visit(&u, "sources", 0.);
                }
            }
        }
    }
}

/// Long runs keep the same source. A sheet can be opened by its own reader.
pub fn pilot() {
    println!("edge,sources,second,amplitude,t,first,pulses,on,answer,output,capacity,peak,dose,passed,reflected,heat,escaped,stored,error");
    for edge in [Boundary::Open, Boundary::Ring] {
        let name = if edge == Boundary::Open {
            "open"
        } else {
            "ring"
        };
        for b in [0, 1, -1] {
            for amp in [PILOT, 1. / 16., 1. / 8., 1. / 4.] {
                let mut s = Sheet::new(SAMPLES, Medium::default(), edge);
                let mut lamps = Lamps::standard(false, b < 0);
                if b == 0 {
                    lamps.pairs.clear();
                }
                lamps.front = Beam::new(H * amp, false);
                let mut r = Counter::default();
                let mut start = 0;
                let mut a = Account::default();
                for t in 0..=2304 {
                    let v = View::inspect(&s);
                    let out = a.step(&mut s, lamps.input(t, SAMPLES, edge)).transmitted;
                    let switched = r.receiving != (out > 0.);
                    r.listen(out);
                    if start == 0 && r.receiving {
                        start = t;
                    }
                    if switched || matches!(t, 0 | 52 | 128 | 256 | 512 | 1024 | 2048 | 2304) {
                        let l = a.bill;
                        println!("{name},{},{b},{amp},{t},{start},{},{},{},{out},{},{},{},{},{},{},{},{},{}",
                            lamps.pairs.len(),r.pulses,u8::from(r.receiving),r.answer(),v.total,v.peak,
                            l.input,l.transmitted,l.returned,l.heat,l.escaped,s.energy(),a.peak);
                    }
                }
            }
        }
    }
}

// Replacing the two sources by unrelated flashes tests the premise of
// the pulse counter. These are different physical trials with a common code.
pub fn impostors() {
    println!("case,flashes,sites,pulses,answer,onsets,contacts,output,peak,stored,error");
    for (case, times) in [
        ("single3", &[0, 8, 33][..]),
        ("single4", &[0, 8, 28, 38]),
        ("uneven", &[0, 11, 24, 40]),
        ("delayed", &[0, 15, 40]),
    ] {
        let mut r = Counter::default();
        let mut s = Sheet::new(SAMPLES, Medium::default(), Boundary::Open);
        let mut starts = Vec::new();
        let mut a = Account::default();
        let mut contacts = 0;
        let mut peak = 0f64;
        for t in 0..=LAST {
            let y = a
                .step(&mut s, |i| {
                    if times.contains(&t) && i.abs_diff(SAMPLES / 2) <= 3 {
                        Beam::new(H * 2., false)
                    } else {
                        Beam::new(H * PILOT, false)
                    }
                })
                .transmitted;
            if y > 0. && !r.receiving {
                starts.push(t.to_string());
            }
            contacts += usize::from(y > 0.);
            peak = peak.max(y);
            r.listen(y);
        }
        println!(
            "{case},{},1,{},{},{},{contacts},{},{peak},{},{}",
            times.len(),
            r.pulses,
            r.answer(),
            starts.join("+"),
            a.bill.transmitted,
            s.energy(),
            a.peak
        );
    }
}
