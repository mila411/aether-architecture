use super::*;
use light::*;

fn annals(p: Plan, delay: usize, amp: f64, detail: bool) {
    let mut lamps = Lamps::standard(p.left < 0, p.right < 0);
    lamps.pairs[0].site = SAMPLES / 2 - p.range;
    lamps.pairs[1].site = SAMPLES / 2 + p.range;
    lamps.pairs[1].start = delay;
    lamps.front = Beam::OFF;
    let last = delay + 8;
    let reveal = last + 6;
    let end = delay + p.range + 24;
    let mut s = Sheet::new(SAMPLES, p.air, Boundary::Open);
    let mut a = Account::default();
    let mut history = Record::new(SAMPLES);
    let mut unused = [true; SAMPLES];
    let mut virgin = 0;
    let mut first_clean = 0;
    let mut first_pos = Vec::new();
    let mut all_clean = true;
    let mut all_open = 0;
    let mut pulses = 0;
    let mut lit = false;
    let mut total = 0.;
    let mut high = 0f64;
    let mut start = 0;
    let mut first_dark = 0;
    let mut last_old = 0;
    let mut new_energy = 0.;
    for t in 0..=end {
        if t == reveal {
            lamps.front = Beam::new(V * amp, false);
        }
        let v = View::inspect(&s);
        history.observe(&s, v, t, last);
        if t < delay && v.open > 0 {
            last_old = t;
        }
        if t == delay && last_old > 0 {
            first_dark = t - last_old - 1;
        }
        let region = &s.field[SAMPLES / 2 - 8..=SAMPLES / 2 + 8];
        let e = region.iter().map(|m| m.energy()).sum::<f64>();
        if t <= reveal {
            for (was, m) in unused.iter_mut().zip(&s.field) {
                *was &= *m == Motion::default();
            }
        }
        if t == reveal {
            virgin = unused[SAMPLES / 2 - p.range..=SAMPLES / 2 + p.range]
                .iter()
                .filter(|x| **x)
                .count();
            new_energy = e;
        }
        if t >= reveal && v.open > 0 {
            for (i, &m) in s.field.iter().enumerate() {
                if s.air.transmission(m) > 0. {
                    all_clean &= unused[i];
                    all_open += 1;
                    if start == 0 {
                        first_clean += usize::from(unused[i]);
                        first_pos.push((i as isize - (SAMPLES / 2) as isize).to_string());
                    }
                }
            }
            if start == 0 {
                start = t;
            }
            pulses += usize::from(!lit);
            total += v.total;
            high = high.max(v.total);
        }
        lit = t >= reveal && v.open > 0;
        let (l, y) = lamps.receive(&mut s, t);
        a.peak = a
            .peak
            .max((v.energy + l.input - l.spent() - s.energy()).abs());
        a.bill.add(l);
        if detail {
            println!(
                "{},{},{amp},{t},{},{},{},{e},{},{},{},{},{},{},{},{},{},{}",
                p.left,
                p.right,
                v.open,
                v.pieces,
                v.total,
                v.peak,
                v.energy,
                y.selected,
                y.total,
                l.input,
                l.transmitted,
                l.returned,
                l.heat,
                l.escaped,
                a.peak
            );
        }
    }
    if !detail {
        let b = history.birth.unwrap_or_default();
        let pos = if first_pos.is_empty() {
            "none".to_string()
        } else {
            first_pos.join("/")
        };
        let l = a.bill;
        println!("{},{},{},{delay},{amp},{first_dark},{reveal},{virgin},{new_energy},{},{},{},{},{},{start},{pos},{first_clean},{all_open},{},{pulses},{total},{high},{},{},{},{},{},{},{}",
            p.range,p.left,p.right,b.contact,b.gap,b.distance,b.size,b.pieces,u8::from(all_clean && all_open>0),
            l.input,l.returned,l.transmitted,l.heat,l.escaped,s.energy(),a.peak);
    }
}
fn combined(detail: bool) {
    for range in [32, 40, 48, 64] {
        for left in [1, -1] {
            for right in [1, -1] {
                let p = Plan {
                    left,
                    right,
                    range,
                    ..Plan::plain(false, false)
                };
                for delay in [0, 1, 2, 4, 6, 8, 12, 14, 16, 20, 24, 32, 40, 48] {
                    if detail && (range != 40 || delay != 0) {
                        continue;
                    }
                    for amp in [0., PILOT] {
                        annals(p, delay, amp, detail);
                    }
                }
            }
        }
    }
}
pub fn stagger() {
    println!("range,first,second,delay,amplitude,prior_gap,reveal,untouched,core_energy,birth,blackout,distance,sites,pieces,start,positions,first_clean,contacts,all_clean,pulses,sum,peak,dose,reflected,passed,heat,escaped,stored,error");
    combined(false);
}
pub fn virgin() {
    println!("first,second,amplitude,t,sites,pieces,through,core_energy,peak,stored,selected,raw,dose,passed,reflected,heat,escaped,error");
    combined(true);
}

// Vary the return distance at fixed lattice spacing and also refine
// space and time together. The second family rescales diffusion to
// preserve its variance per original time, until the stencil limit.
fn circuit(n: usize, radius: usize, lag: usize, amp: f64, scale: usize, air: Medium, label: &str) {
    let mut s = Sheet::new(n, air, Boundary::Ring);
    let end = n + lag + 12 * scale;
    let mut r = Record::new(n);
    let mut a = Account::default();
    let mut pieces = 0;
    let mut distance = n;
    let mut pulses = 0;
    let mut peak = 0f64;
    let mut high = 0f64;
    let mut duration = 0;
    let mut last = 0;
    let mut dark = 0;
    let mut beyond = 0.;
    for t in 0..=end {
        let v = View::inspect(&s);
        r.observe(&s, v, t, lag);
        if t > lag {
            dark = dark.max(r.dark);
            if t >= lag + 4 * scale {
                high = high.max(v.peak);
            }
        }
        if r.birth.is_some() && v.open > 0 {
            if duration == 0 || t != last + 1 {
                pulses += 1;
            }
            if pulses == 1 {
                peak = peak.max(v.total);
                pieces = pieces.max(v.pieces);
                for (i, m) in s.field.iter().enumerate() {
                    if air.transmission(*m) > 0. {
                        for (j, _) in r.old.iter().enumerate().filter(|(_, x)| **x) {
                            distance = distance.min(bench::distance(i, j, n, s.edge));
                        }
                    }
                }
                beyond += v.total;
                duration += 1;
            }
            last = t;
        }
        if t < end {
            a.step(&mut s, |i| {
                if (t == 0 || t == lag) && i.abs_diff(n / 2) <= radius {
                    Beam::new(H * amp, t > 0)
                } else {
                    Beam::OFF
                }
            });
        }
    }
    if duration == 0 {
        distance = 0;
    }
    let b = r.birth.unwrap_or_default();
    let l = a.bill;
    println!("{label},{scale},{n},{},{lag},{amp},{},{},{end},{},{},{},{distance},{},{pieces},{duration},{pulses},{peak},{beyond},{high},{dark},{},{},{},{},{},{}",
        radius*2+1,air.yield_speed,air.spread,b.contact,b.gap,b.distance,b.size,l.input,l.returned,l.transmitted,l.heat,s.energy(),a.peak);
}
pub fn paths() {
    println!("case,scale,length,width,lag,amplitude,yield,spread,horizon,birth,blackout,distance,min_distance,sites,pieces,duration,pulses,peak,sum,late_speed,longest_gap,dose,reflected,passed,heat,stored,error");
    let m = Medium::default();
    for n in [
        15, 16, 23, 24, 31, 32, 33, 40, 47, 48, 49, 55, 56, 57, 61, 62, 63, 64, 65, 66, 67, 71, 72,
        73, 79, 80, 81, 95, 96, 97, 127, 128, 129, 159, 160, 192, 224, 256,
    ] {
        for spread in [0., 0.0625, 0.125, 0.1875, 0.25, 0.375] {
            circuit(n, 3, 8, 2., 1, Medium { spread, ..m }, "distance");
        }
    }
    for yield_speed in [
        0.25, 0.375, 0.4375, 0.46875, 0.50, 0.55, 0.625, 0.70, 0.72, 0.75, 0.875, 0.95,
    ] {
        for amp in [1., 1.5, 1.75, 2., 2.125, 2.25, 2.5, 3.] {
            circuit(64, 3, 8, amp, 1, Medium { yield_speed, ..m }, "dose");
        }
    }
    // Odd refinement keeps the centre and both edges of the footprint.
    for scale in [1, 3, 5, 7] {
        for spread in [0., 0.03125, 0.0625, 0.125] {
            let d = spread * scale as f64;
            if d <= 0.5 {
                circuit(
                    64 * scale,
                    7 * scale / 2,
                    8 * scale,
                    2.,
                    scale,
                    Medium { spread: d, ..m },
                    "mesh",
                );
            }
        }
    }
}
