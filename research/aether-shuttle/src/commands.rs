use super::{real, show, HELP};
use aether_selvage::{
    experiment::{horizon, rig},
    source::{Source, Stroke},
};
use aether_shuttle::thermal;
use aether_shuttle::{
    bridge::{dark::coast, Bridge, Feed, Installation},
    echo::{far_speed, TipReading},
    shuttle::{race, FEE, STROKE},
    Result,
};
use std::io::{self, BufRead};

fn integer(s: &str) -> Result<usize> {
    s.parse().map_err(|_| "expected a positive integer")
}

pub(super) fn bridge(a: &[String]) -> Result<()> {
    match a.first().map(String::as_str) {
        Some("meter") if a.len() == 6 => {
            let extra = match a[2].as_str() {
                "one" => false,
                "two" => true,
                _ => return Err(HELP),
            };
            let gain = real(&a[4])?;
            let bend = real(&a[5])?;
            if !(0.0..=1.).contains(&gain) || !(-0.05..=0.25).contains(&bend) {
                return Err("unsupported meter");
            }
            for z in thermal::sample(real(&a[1])?, 2048, integer(&a[3])?, extra)? {
                let [x, y, k, l, q, s, h, w] = z.values();
                println!(
                    "{x} {y} {k} {l} {q} {} {} {w}",
                    s * (1. + bend * s),
                    h * gain
                );
            }
        }
        Some("weigh") if a.len() == 1 => {
            let mut data = vec![];
            for line in io::stdin().lock().lines() {
                if data.len() >= 8192 {
                    return Err("too many angular marks");
                }
                let l = line.map_err(|_| "cannot read local record")?;
                let row = l.split_whitespace().map(real).collect::<Result<Vec<_>>>()?;
                data.push(thermal::Sample::new(
                    row.try_into()
                        .map_err(|_| "expected eight local observations")?,
                ));
            }
            let kept = STROKE / (STROKE + FEE);
            println!("{} samples", data.len());
            let log = |fit: Option<thermal::Fit>| {
                if let Some(v) = fit {
                    let status = if v.accepted() { "fit" } else { "rejected" };
                    println!(
                        "{status} lit={} dark={} estimate={:.9} spread={:.8}",
                        v.lit, v.dark, v.drift, v.spread
                    );
                } else {
                    println!("unresolved");
                }
            };
            print!("nominal ");
            log(thermal::infer(&data, kept));
            if let Some(c) = thermal::calibrate(&data, kept) {
                print!("gain={:.8} ", c.captured);
                log(Some(c.fit));
            } else {
                println!("gain unresolved")
            }
        }
        Some("span") if matches!(a.len(), 7 | 8) => {
            let m = rig(&a[1])?;
            let stroke = match a[2].as_str() {
                "level" => Stroke::Level,
                "reversed" => Stroke::Reversed,
                "clipped" => Stroke::Clipped,
                "closed" => Stroke::Closed,
                "crossed" => Stroke::Crossed,
                _ => return Err(HELP),
            };
            let device = match a[4].as_str() {
                "ports" => Installation::SEPARATE,
                "joined" => Installation::JOINED,
                _ => return Err(HELP),
            };
            let price = real(&a[5])?;
            let report = real(&a[6])?;
            let n = a.get(7).map(|x| integer(x)).transpose()?.unwrap_or(256);
            let s = Bridge::new(
                m,
                real(&a[3])?,
                Installation {
                    price,
                    report,
                    ..device
                },
            );
            let f = Feed::whorl(
                Source {
                    stroke,
                    ..Source::LEVEL
                },
                512,
            )?;
            let r = s.run(&f, n, horizon(stroke), false, |_| {})?;
            let p = r.end;
            let (l, b) = (p.left.shaft, p.right.shaft);
            println!(
                "work=({:.9},{:.9}) first=({},{}) receipt=({},{}) outcome={} reserve={:.4e}",
                l.work,
                b.work,
                show(l.first),
                show(b.first),
                show(l.receipt),
                show(b.receipt),
                r.outcome(0.00025)?,
                r.reserve
            );
            println!(
                "flights={:?} light={:.10} load={:.10} reports={:.10} balance={:.2e} gap={:.2e}",
                s.span.times()?,
                p.plus.light + p.minus.light,
                p.plus.load,
                p.plus.report + p.minus.report,
                r.peak,
                r.compatibility
            )
        }
        Some("race") if matches!(a.len(), 2 | 4 | 5) => {
            let price = a.get(2).map(|s| real(s)).transpose()?.unwrap_or(STROKE);
            let fee = a.get(3).map(|s| real(s)).transpose()?.unwrap_or(FEE);
            let n = a.get(4).map(|x| integer(x)).transpose()?.unwrap_or(256);
            let w = race(real(&a[1])?, price, fee, 3, n)?;
            let r = w.run;
            let (l, h) = (r.end.left.shaft, r.end.right.shaft);
            println!("audit launches=({:.9},{:.9}) first=({},{}) right_minus_left={} receipts=({},{}) outcome={}",
                r.rig.origins.0,r.rig.origins.1,show(l.first),show(h.first),show(h.first.zip(l.first).map(|(a,b)|a-b)),
                show(l.receipt),show(h.receipt),r.outcome(0.00025)?);
            for (name, m) in ["left", "right"].into_iter().zip(w.local) {
                println!(
                    "{name} own={} remote={} surplus={:.9} evidence={} order={}",
                    show(m.own),
                    show(m.notice),
                    m.catch,
                    show(m.evidence),
                    m.tokens
                )
            }
        }
        Some("end" | "stream") => {
            let stream = a[0] == "stream";
            let opt = usize::from(stream);
            if !(4..=5).contains(&(a.len() - opt)) {
                return Err(HELP);
            }
            let i = match a[1 + opt].as_str() {
                "left" => 0,
                "right" => 1,
                _ => return Err(HELP),
            };
            let fee = a.get(4 + opt).map(|s| real(s)).transpose()?.unwrap_or(FEE);
            let w = race(real(&a[2 + opt])?, STROKE, fee, integer(&a[3 + opt])?, 256)?;
            let m = &w.local[i];
            if stream {
                let reciprocal = match a[1].as_str() {
                    "raw" => false,
                    "return" => true,
                    _ => return Err(HELP),
                };
                for c in m.wire(reciprocal).chars() {
                    println!("{c}")
                }
            } else {
                for c in m.tokens.chars() {
                    match c {
                        'S' => println!("stroke {}", show(m.own)),
                        'R' => println!("report {} caught={:.9}", show(m.notice), m.catch),
                        'T' => println!("pitch {}", integer(&a[3])?),
                        'W' => println!("return {}", show(m.evidence)),
                        _ => return Err("unknown local event"),
                    }
                }
            }
        }
        Some("dark") if a.len() == 2 => {
            let (rev, relight) = match a[1].as_str() {
                "keep" => (false, false),
                "reverse" => (true, false),
                "relight" => (false, true),
                _ => return Err(HELP),
            };
            let r = coast(256, rev, relight, |_| {})?;
            let v = r.worst;
            println!("road=({:.10},{:.10}) differences left={:.7e} right={:.7e} work={:.7e} slide={:.7e} returned={:.7e}",
            r.carried.0,r.carried.1,v.left,v.right,v.work,v.slide,v.returned);
        }
        Some("tip") if a.len() == 2 => {
            use aether_shuttle::echo::{Mirror, Pulse, Train};
            let m = Mirror {
                reflection: 0.5,
                ..Mirror::named(&a[1])?
            };
            let mut t = Train::default();
            for (intensity, energy) in [(0.04, 0.01), (0.08, 0.01), (16. / 17., 1.)] {
                let z = m.send(&mut t, Pulse { intensity, energy }, 1. / 128.)?.tip;
                println!("{} {} {} {}", z.along, z.across, z.drag_work, z.absorbed);
            }
        }
        Some("far") if a.len() == 2 => {
            let r = real(&a[1])?;
            let mut history = vec![];
            for line in io::stdin().lock().lines() {
                if history.len() >= 64 {
                    return Err("too many observations");
                }
                let l = line.map_err(|_| "missing local record")?;
                let data = l.split_whitespace().map(real).collect::<Result<Vec<_>>>()?;
                let [along, across, drag_work, absorbed] = data
                    .try_into()
                    .map_err(|_| "expected four local readings")?;
                let z = TipReading {
                    along,
                    across,
                    drag_work,
                    absorbed,
                };
                history.push((z, r));
                println!(
                    "candidates={} consistent={}",
                    z.candidates(r).len(),
                    show(far_speed(&history))
                );
            }
        }
        _ => return Err(HELP),
    }
    Ok(())
}
