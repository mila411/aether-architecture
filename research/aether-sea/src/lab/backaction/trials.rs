//! Branches from one post-stroke state. Each row of the matrix counts a
//! world, even when neither detector opens.
use super::*;

const PASS: Action = Action::both(0.);
const QUARTER: Action = Action::both(0.25);
const HALF: Action = Action::both(0.5);
const TRAIN: Action = Action::repeat(0.5, Protocol::Train);
const BRIGHT: Action = Action::repeat(0.5, Protocol::Bright);
const ASK: Action = Action::repeat(0.5, Protocol::Ask);
const REPLY: Action = Action::repeat(0.5, Protocol::Reply);

pub(super) fn header(profiles: bool) {
    print!("code,law,side,dose,action,branch,t");
    if profiles {
        for symbol in ["a", "e"] {
            for i in 0..=60 {
                print!(",{symbol}{i}");
            }
        }
        println!();
    } else {
        println!(",regions,peaks,raw,maximum,axis,lit_regions,lit_peaks,lit_raw,brightest,light_axis,stored,mechanical,q_center,p_center,q_min,q_max,sites");
    }
}

pub(super) fn record(
    start: &Run,
    code: &str,
    name: &str,
    action: Action,
    stop: bool,
    profiles: bool,
) -> Result {
    let mut run = start.clone();
    let mut detector = Detector::default();
    if stop {
        run.stop();
    }
    let branch = if stop { "stop" } else { "free" };
    for k in READ..=END {
        run.to(k)?;
        detector.act(&mut run, action)?;
        if profiles && ((!k.is_multiple_of(5) && k != 213) || k > 320) {
            continue;
        }
        print!(
            "{code},{name},{},{},{},{branch},{}",
            action.side,
            action.fraction,
            action.protocol.name(),
            time(k)
        );
        let cells = run.sea.cells();
        if profiles {
            let n = cells.len();
            for getter in [Cell::density, Cell::intensity] {
                for i in 0..=60 {
                    let j = (3 * n / 4 + i * n / 120) % n;
                    print!(",{:.5}", getter(cells[j]));
                }
            }
            println!();
            continue;
        }
        let (a, e) = run.forms();
        let b = run.sea.budget();
        let origin = cells[0];
        let (lo, hi) = cells.iter().fold((origin.q, origin.q), |(lo, hi), v| {
            (lo.min(v.q), hi.max(v.q))
        });
        println!(
            ",{},{},{},{:.7},{:.7},{},{},{},{:.7},{:.7},{:.9},{:.9},{:.8},{:.8},{lo:.8},{hi:.8},{}",
            a.regions,
            a.peaks,
            a.raw,
            a.high,
            origin.density(),
            e.regions,
            e.peaks,
            e.raw,
            e.high,
            origin.intensity(),
            b.stored,
            b.mechanical,
            origin.q,
            origin.p,
            detector.sites
        );
    }
    Ok(())
}

pub(super) fn course(profiles: bool) -> Result {
    for name in LAWS {
        if name == LAWS[0] {
            header(profiles);
        }
        let start = Prep::new(law(name)?).start("+-")?;
        for action in [PASS, QUARTER, HALF, TRAIN, BRIGHT, ASK, REPLY] {
            record(&start, "+-", name, action, false, profiles)?;
        }
    }
    Ok(())
}

fn columns() {
    print!("law,n,rate,radius,lag,damping,ripple,coupling,code,branch,side,dose,action,gate,end,birth,pair,first,second,ready");
    for prefix in ["a", "e"] {
        for s in [
            "one",
            "two",
            "solo",
            "multi",
            "pairs",
            "singles",
            "bridges",
            "dim",
            "episodes",
            "last_pair",
        ] {
            print!(",{prefix}_{s}");
        }
    }
    println!(",charges,sites,taken,emitted,stored,light,activity,spring,work,heat,removed,limited,err_activity,err_light,err_spring,max_a,max_e");
}
fn events(e: Events) {
    print!(
        ",{},{},{},{},{},{},{},{},{},{}",
        instant(e.fused),
        instant(e.divided),
        instant(e.solo),
        instant(e.multi),
        e.pairs,
        e.singles,
        e.bridges,
        e.dim,
        e.episodes,
        instant(e.last_pair)
    );
}

struct World<'a> {
    start: &'a Run,
    name: &'a str,
    code: &'a str,
    ripple: f64,
    gate: f64,
}

impl<'a> World<'a> {
    fn new(start: &'a Run, name: &'a str, code: &'a str) -> Self {
        Self {
            start,
            name,
            code,
            ripple: 0.02,
            gate: GATE,
        }
    }
    fn trial(&self, action: Action, stop: bool, end: usize) -> Result {
        let mut run = self.start.clone();
        let l = run.sea.law();
        let mut detector = Detector::default();
        if stop {
            run.stop();
        }
        let pre = form(run.sea.cells(), Cell::density, self.gate);
        let mut a = Events::new(pre);
        let mut e = Events::new(form(run.sea.cells(), Cell::intensity, self.gate));
        for k in READ..=end {
            run.to(k)?;
            detector.act(&mut run, action)?;
            a.add(k, form(run.sea.cells(), Cell::density, self.gate));
            e.add(k, form(run.sea.cells(), Cell::intensity, self.gate));
        }
        let b = run.sea.budget();
        let (last, visible) = run.forms();
        let audit = run.audit;
        let [one, two] = run.at_stroke;
        print!(
            "{},{},{},{},{},{},{},{:?},{},{},{},{},{},{},{},{},{},{one},{two},{}",
            self.name,
            l.cells,
            l.rate,
            l.radius,
            l.lag,
            l.damping,
            self.ripple,
            l.coupling,
            self.code,
            if stop { "stop" } else { "free" },
            action.side,
            action.fraction,
            action.protocol.name(),
            self.gate,
            time(end),
            instant(run.birth),
            instant(run.pair),
            u8::from(a.start)
        );
        events(a);
        events(e);
        println!(",{},{},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{},{:.5e},{:.5e},{:.5e},{:.9},{:.9}",
            detector.reads,detector.sites,detector.gross,detector.emitted,b.stored,b.light,b.activity,b.mechanical,
            audit.work,audit.heat,audit.stopped,audit.limited,audit.activity_error,audit.light_error,audit.strain_error,
            last.high,visible.high);
        Ok(())
    }
}

pub(super) fn matrix() -> Result {
    columns();
    for name in LAWS {
        for code in ALL {
            let start = Prep::new(law(name)?).start(code)?;
            let world = World::new(&start, name, code);
            for stop in [false, true] {
                world.trial(PASS, stop, END)?;
                for side in ["a", "b", "both"] {
                    for fraction in [0.25, 0.5, 0.75, 1.] {
                        world.trial(
                            Action {
                                side,
                                ..Action::both(fraction)
                            },
                            stop,
                            END,
                        )?;
                    }
                }
            }
            for action in [
                TRAIN,
                BRIGHT,
                ASK,
                REPLY,
                Action::repeat(0.5, Protocol::Blind),
            ] {
                world.trial(action, false, END)?;
            }
        }
    }
    Ok(())
}

pub(super) fn controls() -> Result {
    columns();
    let base = Law::default();
    let sweep = |name: &str, prep: Prep, actions: &[Action]| -> Result {
        let start = prep.start("+-")?;
        let mut world = World::new(&start, name, "+-");
        world.ripple = prep.ripple;
        for &action in actions {
            world.trial(action, false, END)?;
        }
        Ok(())
    };
    // Change only lag at fixed cell size, duty cycle and response time.
    for lag in [0, 1, 2, 4, 8, 16] {
        sweep(
            "speed",
            Prep::new(Law {
                lag,
                rate: base.cells * 8,
                ..base
            }),
            &[PASS, QUARTER, TRAIN],
        )?;
    }
    for radius in [120, 117, 114, 105, 90, 60, 30] {
        sweep(
            "range",
            Prep::new(Law { radius, ..base }),
            &[PASS, QUARTER, TRAIN],
        )?;
    }
    for name in ["wave", "fast"] {
        let l = law(name)?;
        for coupling in [
            Coupling::Neither,
            Coupling::Drift,
            Coupling::Strain,
            Coupling::Both,
        ] {
            sweep(
                "channel",
                Prep::new(Law { coupling, ..l }),
                &[PASS, QUARTER, TRAIN],
            )?;
        }
        for damping in [0.025, 0.05, 0.075] {
            sweep(
                "damping",
                Prep::new(Law { damping, ..l }),
                &[PASS, QUARTER, TRAIN],
            )?;
        }
        for ripple in [0.018, 0.022] {
            sweep(
                "ripple",
                Prep {
                    ripple,
                    ..Prep::new(l)
                },
                &[PASS, QUARTER, TRAIN],
            )?;
        }
        // The threshold of the lab changes. The physical shutter does not.
        let start = Prep::new(l).start("+-")?;
        let mut world = World::new(&start, "gate", "+-");
        for gate in [2., 2.5, 3.] {
            world.gate = gate;
            for action in [PASS, QUARTER, TRAIN] {
                world.trial(action, false, END)?;
            }
        }
        for (n, factor) in [(160, 1), (240, 1), (240, 2), (480, 1), (480, 2)] {
            let rate = n * factor * l.rate / l.cells;
            sweep(
                "mesh",
                Prep::new(Law {
                    cells: n,
                    rate,
                    radius: n / 2,
                    lag: factor,
                    ..l
                }),
                &[PASS, QUARTER, TRAIN, BRIGHT],
            )?;
        }
    }
    Ok(())
}

pub(super) fn long() -> Result {
    columns();
    for name in ["wave", "fast"] {
        for code in ALL {
            let start = Prep::new(law(name)?).start(code)?;
            let world = World::new(&start, name, code);
            for action in [PASS, QUARTER, TRAIN, BRIGHT] {
                world.trial(action, false, 1280)?;
            }
            if code == "+-" {
                for action in [
                    HALF,
                    ASK,
                    REPLY,
                    Action::repeat(0.25, Protocol::Train),
                    Action::repeat(0.75, Protocol::Train),
                ] {
                    world.trial(action, false, 1280)?;
                }
            }
        }
    }
    Ok(())
}

// Repeat the opposed history without the 0.05 diagnostic stride. Except
// for the scheduled exposures the dense observations never open a shutter.
pub(super) fn dense() -> Result {
    println!("law,n,rate,code,dose,action,start,end,steps,stored,a_one,a_two,a_solo,a_multi,a_singles,a_dim,e_one,e_two,e_singles,e_dim,limited,err_activity,err_light,err_spring");
    for name in ["wave", "fast"] {
        let l = law(name)?;
        for n in [160, 240, 480] {
            let rate = n * l.rate / l.cells;
            let start = Prep::new(Law {
                cells: n,
                rate,
                radius: n / 2,
                ..l
            })
            .start("+-")?;
            for action in [PASS, QUARTER, TRAIN, BRIGHT] {
                let mut r = start.clone();
                let mut detector = Detector::default();
                let mut a = Events::new(r.forms().0);
                let mut e = Events::new(r.forms().1);
                let begin = READ * rate / 20;
                for tick in begin..=64 * rate {
                    if tick != begin {
                        r.tick(&[])?;
                    }
                    if tick.is_multiple_of(rate / 20) {
                        r.frame = tick / (rate / 20);
                        detector.act(&mut r, action)?;
                    }
                    let (physical, visible) = r.forms();
                    // Here the stored indices are ticks rather than frames.
                    a.add(tick, physical);
                    e.add(tick, visible);
                }
                let at = |k: Option<usize>| {
                    k.map(|i| format!("{:.10}", i as f64 / rate as f64))
                        .unwrap_or_default()
                };
                let u = r.audit;
                println!("{name},{n},{rate},+-,{},{},8.75,64,{},{:.12},{},{},{},{},{},{},{},{},{},{},{},{:.5e},{:.5e},{:.5e}",
                    action.fraction,action.protocol.name(),64*rate+1-begin,r.sea.budget().stored,
                    at(a.fused),at(a.divided),at(a.solo),at(a.multi),a.singles,a.dim,at(e.fused),at(e.divided),
                    e.singles,e.dim,u.limited,u.activity_error,u.light_error,u.strain_error);
            }
        }
    }
    Ok(())
}

// Narrow the receiving arc only at the intervention. Keep the current
// fields, rate and all still-relevant history from the original wide run.
pub(super) fn reach() -> Result {
    columns();
    let wide = law("wave")?;
    for code in ["+-", "00"] {
        let original = Prep::new(wide).start(code)?;
        for radius in [120, 114, 105, 90, 60, 48, 30, 15] {
            let mut start = original.clone();
            let mut state = start.sea.state();
            state.history.drain(..(wide.radius - radius) * wide.lag);
            start.sea = Medium::restore(Law { radius, ..wide }, state)?;
            let world = World::new(&start, "cut", code);
            for stop in [false, true] {
                for action in [PASS, QUARTER, TRAIN] {
                    world.trial(action, stop, END)?;
                }
            }
        }
    }
    Ok(())
}
