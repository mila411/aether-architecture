use super::{number, save, Path, Result, GRIDS};
use aether_chime::{duet, rocker::Rocker};
use aether_toll::{
    contact::{Material, Motion},
    instrument::{alarm, repeat},
    lab::{self, run, Account, Pulse},
    loopback::{End, Mount},
    Line,
};
use std::fmt::Write;

fn returns(dir: &Path) -> Result<()> {
    let mut tab=String::from("n,case,length,count,first,seat,second,at_return,speed,road,input,front,die,base,far,blocked,spread,live,bound,defect,residual,cold_hits,replay_error\n");
    let mut trace = String::from("case,t,drive,echo,output,x,v,die,seat\n");
    for n in GRIDS {
        let base = repeat();
        let first = Pulse::new(0., 0.25, 1.);
        let whole = run(base, n, 8., &[first], |_, _| {})?;
        let crossing = (whole.strikes[0].time * n as f64).floor() as usize;
        for name in [
            "all", "dump", "reverse", "clamp", "free", "before", "impact", "after", "shut",
            "short", "long", "near", "absent", "veto", "early", "late", "wrong",
        ] {
            let mut mount = base;
            let mut lamps = vec![first];
            match name {
                "dump" => mount.end = End::DUMP,
                "reverse" => mount.end = End::Load(7.),
                "clamp" => mount.end = End::Clamp,
                "free" => mount.end = End::FREE,
                "short" => mount.length = 0.25,
                "long" => mount.length = 3.,
                "near" => lamps[0].value = 23. / 32.,
                "absent" | "veto" | "early" | "late" | "wrong" => {
                    mount = alarm();
                    lamps[0].value = 21. / 32.;
                    let t = match name {
                        "early" => 3.,
                        "late" => 4.25,
                        _ => 4.,
                    };
                    if name != "absent" {
                        lamps.push(Pulse::new(
                            t,
                            0.25,
                            if name == "wrong" { 0.25 } else { -0.25 },
                        ));
                    }
                }
                _ => {}
            }
            let pass = |t: f64| {
                let i = (t * n as f64) as usize;
                match name {
                    "before" => i < crossing,
                    "impact" => i == crossing,
                    "after" => i > crossing,
                    "shut" => false,
                    _ => true,
                }
            };
            let mut tape = vec![];
            let mut max_die = 0_f64;
            let mut max_seat = 0_f64;
            let film = n == 2048
                && matches!(
                    name,
                    "all"
                        | "dump"
                        | "before"
                        | "after"
                        | "absent"
                        | "veto"
                        | "early"
                        | "late"
                        | "wrong"
                );
            let r = lab::screened(mount, n, 32., &lamps, pass, |t, s| {
                if name == "all" && t >= 4. {
                    tape.push(s);
                }
                if film && t < 8. {
                    max_die += s.step.die.map_or(0., |b| b.energy);
                    max_seat += s.step.seat.map_or(0., |b| b.energy);
                    if (t * n as f64 + 1.) % 32. == 0. {
                        writeln!(
                            trace,
                            "{name},{:.8},{:.8},{:.8},{:.8},{:.8},{:.8},{max_die:.9},{max_seat:.9}",
                            t + 1. / n as f64,
                            s.incident[0],
                            s.incident[1],
                            s.step.out[0],
                            s.step.after.x,
                            s.step.after.v
                        )
                        .unwrap();
                        max_die = 0.;
                        max_seat = 0.;
                    }
                }
            })?;
            let mut count = 0;
            let mut error = 0_f64;
            let cold = mount.law.contact()?;
            let mut x = Motion::default();
            for s in tape {
                let y = cold.advance(x, s.incident, 1. / n as f64)?;
                x = y.after;
                count += usize::from(y.die.is_some());
                error = error
                    .max((x.x - s.step.after.x).abs())
                    .max((x.v - s.step.after.v).abs());
                for (a, b) in y.out.iter().zip(s.step.out) {
                    error = error.max((a - b).abs());
                }
            }
            let (body, e) = r.before_return.unwrap();
            let b = &r.book;
            let replay = if name == "all" {
                format!("{count},{error:.6e}")
            } else {
                "-,-".to_string()
            };
            writeln!(tab,"{n},{name},{},{},{},{},{},{:.12},{:.12},{e:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{},{:.5e},{:.5e},{replay}",
                mount.length,r.strikes.len(),number(r.strikes.first().map(|v|v.time)),number(r.seats.first().map(|v|v.time)),number(r.strikes.get(1).map(|v|v.time)),
                body.x,body.v,b.input,b.out,b.die,b.seat,b.far,b.screen,b.spread,r.live(),r.bounded(mount.law),b.defect,r.residual())?;
        }
    }
    save(dir, "returns", tab)?;
    save(dir, "motion", trace)
}

fn recovery(dir: &Path) -> Result<()> {
    let mut tab=String::from("n,spring,gap,second,x,v,stored,count,first,seat,next,next_energy,fresh,input,spent,escaped,live,residual\n");
    let rest = Material::default();
    for n in [256, 2048] {
        for (tag, law) in [
            ("preload", rest),
            (
                "linear",
                Material {
                    preload: 0.,
                    ..rest
                },
            ),
            (
                "free",
                Material {
                    preload: 0.,
                    stiffness: 0.,
                    ..rest
                },
            ),
        ] {
            let open = Mount {
                law,
                end: End::DUMP,
                length: 0.5,
            };
            for gain in [0.25, 0.5] {
                let cold = run(open, n, 6., &[Pulse::new(0., 0.25, gain)], |_, _| {})?;
                for i in (8..=48).chain([64, 96, 128, 256, 512]) {
                    let gap = i as f64 / 32.;
                    let mut x = Motion::default();
                    let r = run(
                        open,
                        n,
                        22.,
                        &[Pulse::new(0., 0.25, 0.5), Pulse::new(gap, 0.25, gain)],
                        |t, s| {
                            if t < gap {
                                x = s.step.after;
                            }
                        },
                    )?;
                    let b = &r.book;
                    writeln!(tab,"{n},{tag},{gap},{gain},{:.12e},{:.12e},{:.12e},{},{},{},{},{},{},{:.12},{:.12},{:.12},{:.12},{:.5e}",
                        x.x,x.v,law.energy(x),r.strikes.len(),number(r.strikes.first().map(|e|e.time)),number(r.seats.first().map(|e|e.time)),
                        number(r.strikes.get(1).map(|e|e.time)),number(r.strikes.get(1).map(|e|e.energy)),cold.strikes.len(),b.input,b.die+b.seat,b.out+b.far+b.spread,r.live(),r.residual())?;
                }
            }
        }
    }
    save(dir, "recovery", tab)
}

fn alarm_scan(dir: &Path) -> Result<()> {
    let mut csv = String::from("n,gap,amplitude,cost,count,blow,peak,live,bound,residual\n");
    for n in [256, 1024] {
        let spec = alarm();
        for i in 0..=32 {
            let gap = 3.5 + i as f64 / 32.;
            for j in -8..=4 {
                let a = j as f64 / 16.;
                let r = run(
                    spec,
                    n,
                    20.,
                    &[Pulse::new(0., 0.25, 21. / 32.), Pulse::new(gap, 0.25, a)],
                    |_, _| {},
                )?;
                writeln!(
                    csv,
                    "{n},{gap},{a},{:.12},{},{},{:.12},{:.12},{},{:.5e}",
                    r.book.input,
                    r.strikes.len(),
                    number(r.strikes.first().map(|e| e.time)),
                    r.book.peak,
                    r.live(),
                    r.bounded(spec.law),
                    r.residual()
                )?;
            }
        }
    }
    save(dir, "alarm", csv)
}

fn chime(dir: &Path) -> Result<()> {
    let mut tab=String::from("n,cut,signs,path,facing,old_count,old_work,hits,peak,input,escape,drag,impact,seat,spread,live,lower,bounded,residual\n");
    for n in [256, 1024, 2048] {
        let h = 1. / n as f64;
        for word in ["++", "+-", "-+", "--"] {
            let pulses = duet::pair(word, duet::GAP, 1.)?;
            let old = duet::drive(n, word, duet::GAP, 1., |_, _| Ok(()))?;
            for (j, item) in old.into_iter().enumerate() {
                for facing in [-1., 1.] {
                    let law = Material {
                        mass: 0.125,
                        throw: 1. / 16.,
                        preload: 15. / 128.,
                        stiffness: 0.25,
                        drag: 2.,
                        side: 0.,
                    };
                    assert_eq!(law.lift(), aether_chime::CATCH);
                    let load = law.contact()?;
                    let mut state = Motion::default();
                    let mut shaft = Rocker::default();
                    let mut a = Line::new(n, duet::PATHS[j])?;
                    let mut b = Line::new(n, duet::PATHS[j])?;
                    let mut log = Account::default();
                    let (mut input, mut escape, mut hits) = (0., 0., 0);
                    for i in 0..1536 * n {
                        let t = i as f64 * h;
                        let source = pulses
                            .iter()
                            .find(|p| (p.at..p.at + 0.5).contains(&t))
                            .map_or([0., 0.], |p| p.wave);
                        let rotor = shaft.step(source, b.arriving()[0], h)?;
                        let inc = [facing * a.arriving()[0], 0.];
                        let strip = load.advance(state, inc, h)?;
                        a.send([rotor.sent]);
                        b.send([facing * strip.out[0]]);
                        state = strip.after;
                        input += h * aether_chime::line::power(source);
                        escape += h * aether_chime::line::power(rotor.out);
                        log.see(h, inc, strip);
                        hits += usize::from(strip.die.is_some());
                        let cut = (i + 1) / n;
                        if (i + 1) % n != 0
                            || !matches!(cut, 12 | 24 | 48 | 96 | 192 | 384 | 768 | 1536)
                        {
                            continue;
                        }
                        let live = shaft.stored() + a.energy() + b.energy() + law.energy(state);
                        let residual =
                            input - escape - live - log.drag - log.die - log.seat - log.spread;
                        assert!(residual.abs() < 1e-10);
                        writeln!(tab,"{n},{cut},{word},{},{facing},{},{:.12},{hits},{:.12},{input:.12},{escape:.12},{:.12},{:.12},{:.12},{:.12},{live:.12},{:.12},{},{residual:.5e}",
                        duet::NAMES[j],item.count(1e-5).ok_or("old count open")?,item.load.removed(),log.peak,log.drag,log.die,log.seat,log.spread,law.lift(),live+1e-10<law.lift())?;
                        if live + 1e-10 < law.lift() {
                            break;
                        }
                    }
                }
            }
        }
    }
    save(dir, "chime", tab)
}
pub fn gather(dir: &Path) -> Result<()> {
    returns(dir)?;
    recovery(dir)?;
    chime(dir)?;
    alarm_scan(dir)
}
