use super::*;

fn read(name: &str, line: usize, h: &[Field], trace: bool) {
    let taps: Vec<_> = h
        .chunks_exact(WIDTH)
        .map(|b| TAP * b.iter().map(energy).sum::<f64>())
        .collect();
    let on = |i: usize| taps[i] >= FLOOR;
    let accepted = |i: usize| on(i) && ((i != 0 && on(i - 1)) || (i + 1 < taps.len() && on(i + 1)));
    let totals: Field = std::array::from_fn(|j| h.iter().map(|y| y[j] * y[j]).sum::<f64>());
    let max = totals.iter().copied().fold(0., f64::max);
    let peak = totals.iter().position(|&x| x == max).unwrap();
    if trace {
        for (i, r) in h.iter().enumerate() {
            let v = r[peak];
            println!(
                "{name},{line},{},{peak},{v:.12e},{:.12e},{}",
                i + 1,
                TAP * energy(r),
                accepted(i / WIDTH)
            );
        }
        return;
    }
    for (j, &s) in totals.iter().enumerate() {
        for level in [1e-5, 1e-4, 1e-3] {
            let (mut sign, mut flips, mut turns, mut first, mut last) = (0, 0, 0, 0, 0);
            let (mut plus, mut minus) = (0., 0.);
            let mut half = false;
            for (i, values) in h.iter().enumerate() {
                let f = values[j];
                if f > 0. {
                    plus += f * f;
                } else {
                    minus += f * f;
                }
                if !accepted(i / WIDTH) {
                    half = false;
                    sign = 0;
                    continue;
                }
                if f.abs() < level {
                    continue;
                }
                let now = if f > 0. { 1 } else { -1 };
                if sign != 0 && now != sign {
                    flips += 1;
                    if first == 0 {
                        first = i + 1;
                    }
                    last = i + 1;
                    turns += usize::from(half);
                    half = !half;
                }
                sign = now;
            }
            println!("{name},{line},{j},{},{},{s:.12e},{plus:.12e},{minus:.12e},{level},{flips},{turns},{first},{last}",j==peak,s==max);
        }
    }
}

pub fn run(trace: bool) {
    if trace {
        println!("case,line,contact,bond,field,tap,visible");
    } else {
        println!("case,line,bond,selected,maximum,energy,positive,negative,level,flips,turns,first_flip,last_flip");
    }
    for name in [
        "solo",
        "no_gain",
        "no_pressure",
        "no_spring",
        "uniform",
        "first",
        "relay",
        "balanced",
        "loss",
        "brief",
        "fork",
        "next",
    ] {
        let base = Law::default();
        let law = match name {
            "solo" | "uniform" | "first" => base,
            "no_gain" => Law { gain: 0., ..base },
            "no_pressure" => Law {
                pressure: 0.,
                ..base
            },
            "no_spring" => Law { link: 0., ..base },
            _ => relay(),
        };
        let mut rows: [Vec<Field>; 3] = std::array::from_fn(|_| Vec::new());
        if matches!(name, "first" | "relay" | "balanced" | "loss" | "brief") {
            let paired = matches!(name, "balanced" | "loss" | "brief");
            let (route, input) = if paired {
                (Route::Comb, twins())
            } else {
                (Route::Forward, flash())
            };
            let mut a = World::new(law, route, FLIGHT, input);
            for i in 0..1024 {
                let cut = match name {
                    "loss" => i >= 256,
                    "brief" => (256..268).contains(&i),
                    _ => false,
                };
                let r = a.expose([!cut, true, true]);
                for (h, out) in rows.iter_mut().zip(r.output) {
                    h.push(out.field);
                }
            }
            for (i, h) in rows.iter().enumerate() {
                read(name, i, h, trace);
            }
        } else {
            let mut a = World::new(law, Route::Forward, FLIGHT, flash());
            let (line, wait) = match name {
                "fork" => (1, 416),
                "next" => (2, 584),
                _ => (0, 0),
            };
            for _ in 0..wait {
                a.step();
            }
            let first = if wait > 0 {
                DARK
            } else if name == "uniform" {
                [(1. / N as f64).sqrt(); N]
            } else {
                flash()[0]
            };
            for i in 0..1024 {
                rows[line].push(
                    a.sheets[line]
                        .step(if i == 0 { &first } else { &DARK })
                        .field,
                );
            }
            read(name, line, &rows[line], trace);
        }
    }
}
