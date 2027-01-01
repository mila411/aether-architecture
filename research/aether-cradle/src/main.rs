#![forbid(unsafe_code)]
use aether_cradle::{lab::Source, sight::Reading, Bridge, Cradle, Flow, Setting, State, F, U, V};
use std::process::ExitCode;

const HELP: &str = "Cradle · 32 ticks per unit
  cradle run      blank|like|opposite|left|buried SEED [DOSE]
  cradle bridge   blank|like|opposite|left|buried SEED [DOSE]
  cradle unit     blank|like|opposite|left|buried SEED [DOSE]
  cradle exchange SEED
  cradle edge     SEED [RATE hand|probe]
  cradle gauge    SEED RATE QUANTUM
Bridge uses stiffness 1/2, unit keeps stiffness 1.
A whole equilibrium draw costs 20. A writing costs another 20 by default.
Buried keeps just the unit signal's interior at age 32 with a fixed boost.
Exchange interchanges two receivers in a copy of the unwritten chamber.";

fn compare(w: &Cradle, mut x: State, mut y: State, exchange: bool) {
    let mut a = Flow::default();
    let mut b = Flow::default();
    let mut local = 0.;
    let mut peak = 0_f64;
    let scale = w.scale();
    let e = w.received(&x);
    let start = x.clone();
    let rate = w.setting().rate;
    println!(
        "Observed chamber {:.9}, comparison {:.9}, initial receiver energy {:.9}",
        x.energy(),
        y.energy(),
        e
    );
    println!("At       W port     Out      Back    Local sum      U          V      Follower     Other W   Max gap");
    for i in 0..=128 * rate {
        if i > 0 {
            let r = Reading::at(&x);
            w.metered(&mut x, &mut a);
            w.metered(&mut y, &mut b);
            local += scale.infer(r, Reading::at(&x)).net();
        }
        peak = peak.max(Reading::at(&x).gap(Reading::at(&y)));
        if (i % rate == 0 && [0, 1, 2, 4, 8, 10, 16, 32, 64, 128].contains(&(i / rate)))
            || (i == 3142 && w.setting().bridge.is_some())
        {
            let delta = |j| x.pair(j) - start.pair(j);
            let z = if w.setting().bridge.is_some() {
                delta(F)
            } else {
                0.
            };
            println!(
                "{:8.4} {:+10.6} {:9.5} {:9.5} {:+10.6} {:+10.6} {:+10.6} {:+10.6} {:+10.6} {:9.2e}",
                i as f64 / rate as f64,
                a.net(),
                a.out,
                a.back,
                local,
                delta(U),
                delta(V),
                z,
                b.net(),
                peak
            );
        }
    }
    assert!((a.net() - local).abs() < 1e-8 && (w.received(&x) - e - a.net()).abs() < 1e-8);
    println!(
        "Positive W goes to the receiver side, including its links. U and V include their springs."
    );
    if exchange {
        println!("With the receivers exchanged, read the V column for the second world's U.");
    }
}

fn clock(value: &str) -> Result<usize, &'static str> {
    match value.parse::<usize>() {
        Ok(r) if [16, 32, 64, 128, 256, 512].contains(&r) => Ok(r),
        _ => Err("use a rate of 16, 32, 64, 128, 256 or 512"),
    }
}

fn edge(seed: &str, rate: &str, order: &str) -> Result<(), &'static str> {
    use aether_cradle::joint::{Joint, Jointed};
    let seed = seed.parse().map_err(|_| "invalid seed")?;
    let rate = clock(rate)?;
    let swapped = match order {
        "hand" => false,
        "probe" => true,
        _ => return Err("use hand or probe"),
    };
    let j = Joint::UPRIGHT;
    let w = Jointed::new(
        Setting {
            rate,
            swapped,
            ..Cradle::tuned().setting()
        },
        2,
        [j, j.turned()],
    )?;
    let z = w.warm(seed, 20.);
    let first = z.pair(F);
    let mut worlds = [
        z.clone(),
        w.write(&z, Source::Opposite, 20.),
        w.write(&z, Source::Like, 20.),
    ];
    println!("Turned joint, seed {seed}, {rate} ticks/unit, {order} first");
    println!("The mark is |scaled spring| >= 1. F includes the attachment.");
    let mut peaks = [0_f64; 3];
    let mut arrival = [None; 3];
    for i in 0..=128 * rate {
        for (k, x) in worlds.iter_mut().enumerate() {
            if i > 0 {
                w.step(x);
            }
            let f = x.spring(F);
            if f.abs() > peaks[k].abs() {
                peaks[k] = f;
            }
            if arrival[k].is_none() && f.abs() >= 1. {
                arrival[k] = Some(i);
            }
        }
        if arrival[0] == Some(i) {
            println!(
                "At the first blank mark, tick {i}, W at F is {:+.9} blank and {:+.9} opposite",
                worlds[0].pair(F) - first,
                worlds[1].pair(F) - first
            );
        }
    }
    for (k, name) in ["blank", "opposite", "like"].into_iter().enumerate() {
        println!(
            "{name:9} peak {:+.9}  first tick {:>6}  W at 128 {:+.9}",
            peaks[k],
            arrival[k].map_or_else(|| "none".to_owned(), |n| n.to_string()),
            worlds[k].pair(F) - first
        );
    }
    Ok(())
}

fn gauge(seed: &str, rate: &str, quantum: &str) -> Result<(), &'static str> {
    let rate = clock(rate)?;
    let seed = seed.parse().map_err(|_| "invalid seed")?;
    let q: f64 = quantum.parse().map_err(|_| "invalid quantum")?;
    if q != 0. && !(1e-10..=1.).contains(&q) {
        return Err("use zero or a quantum between 1e-10 and 1");
    }
    println!("Like launch, seed {seed}, {rate} ticks/unit, q = {q}");
    println!("Unknown order for the interval and sign. Point estimates know the order.");
    for swapped in [false, true] {
        let w = Cradle::new(Setting {
            rate,
            swapped,
            ..Setting::default()
        })?;
        let mut x = w.write(&w.warm(seed, 20.), Source::Like, 20., true);
        let scale = w.scale();
        let g = w.gauge();
        let (mut raw, mut midpoint, mut lo, mut hi) = (0., 0., 0., 0.);
        let (mut active, mut certain) = (0, 0);
        let e = w.received(&x);
        for _ in 0..128 * rate {
            let a = Reading::at(&x).round(q);
            let mut f = Flow::default();
            w.metered(&mut x, &mut f);
            let b = Reading::at(&x).round(q);
            raw += scale.infer(a, b).net();
            midpoint += g.estimate(a, b, swapped);
            let r = g.bound(a, b, q, None).ok_or("inconsistent readings")?;
            lo += r.low;
            hi += r.high;
            if f.net().abs() > 1e-9 {
                active += 1;
                certain += usize::from(r.sign().is_some());
            }
        }
        let which = if swapped { "probe" } else { "hand" };
        println!(
            "{which} first   actual {:+.9}   raw {raw:+.9}   midpoint {midpoint:+.9}",
            w.received(&x) - e
        );
        println!("  Enclosure [{lo:+.9}, {hi:+.9}]   forced signs {certain}/{active} active");
    }
    Ok(())
}

fn run() -> Result<(), &'static str> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let words = args.iter().map(String::as_str).collect::<Vec<_>>();
    let (k, source, seed, dose) = match words.as_slice() {
        [] | ["-h"] | ["--help"] => {
            println!("{HELP}");
            return Ok(());
        }
        ["edge", s] => return edge(s, "32", "hand"),
        ["edge", s, rate, order] => return edge(s, rate, order),
        ["gauge", s, rate, quant] => return gauge(s, rate, quant),
        ["exchange", s] => ("exchange", "blank", *s, "0"),
        [mode @ ("run" | "bridge" | "unit"), src, s] => (*mode, *src, *s, "20"),
        [mode @ ("run" | "bridge" | "unit"), src, s, cost] if *src != "blank" => {
            (*mode, *src, *s, *cost)
        }
        _ => return Err("invalid command or number of parameters"),
    };
    let seed = seed.parse().map_err(|_| "invalid seed")?;
    let dose: f64 = dose.parse().map_err(|_| "invalid dose")?;
    if !(0.0..=10000.).contains(&dose) {
        return Err("dose must be between 0 and 10000");
    }
    let w = if k == "bridge" {
        Cradle::tuned()
    } else {
        Cradle::new(Setting {
            bridge: (k == "unit").then(Bridge::default),
            ..Setting::default()
        })?
    };
    let mut old = w.warm(seed, 20.);
    let x = match source {
        "like" => w.write(&old, Source::Like, dose, true),
        "opposite" => w.write(&old, Source::Opposite, dose, true),
        "left" => w.write(&old, Source::Left, dose, true),
        "blank" => old.clone(),
        "buried" => {
            let signal = w.buried(Source::Like, 32 * 32);
            let mut whole = w.write(&old, Source::Like, dose, false);
            w.run(&mut whole, 32 * 32);
            w.run(&mut old, 32 * 32);
            let cut = w.add_signal(&old, &signal, (2. * dose).sqrt());
            println!(
                "Actual boost {:.9}   removed at cut {:.9}",
                whole.energy() - old.energy(),
                whole.energy() - cut.energy()
            );
            cut
        }
        _ => return Err("unknown preparation"),
    };
    let exchange = k == "exchange";
    compare(&w, x, if exchange { old.exchange() } else { old }, exchange);
    Ok(())
}
fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}\n{HELP}");
            ExitCode::FAILURE
        }
    }
}
