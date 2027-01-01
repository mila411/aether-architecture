#![forbid(unsafe_code)]
use aether_cradle::{lab::Source, sight::Reading, Bridge, Cradle, Flow, Setting, State, F, U, V};
use std::process::ExitCode;

const HELP: &str = "Cradle · 32 ticks per unit
  cradle run      blank|like|opposite|left|buried SEED [DOSE]
  cradle bridge   blank|like|opposite|left|buried SEED [DOSE]
  cradle unit     blank|like|opposite|left|buried SEED [DOSE]
  cradle exchange SEED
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
fn run() -> Result<(), &'static str> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let words = args.iter().map(String::as_str).collect::<Vec<_>>();
    let (k, source, seed, dose) = match words.as_slice() {
        [] | ["-h"] | ["--help"] => {
            println!("{HELP}");
            return Ok(());
        }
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
