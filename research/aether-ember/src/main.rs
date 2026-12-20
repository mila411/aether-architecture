#![forbid(unsafe_code)]
//! Text-only instrument. No external clock enters the physics.
mod service;
use aether_ember::{
    bench::{Trial, SCENES},
    circuit::{Circuit, Inspection},
    duet::Duet,
    transport::UNIT,
};

fn run(args: &[String]) -> Result<(), String> {
    let Some(name) = args.first() else {
        return Err("choose an experiment".into());
    };
    match name.as_str() {
        "circuit" if args.len() <= 2 => circuit(args.get(1).map_or("base", String::as_str))?,
        "worker" => service::worker(&args[1..])?,
        "services" | "closed" if args.len() == 1 => service::run(true, false, name == "closed")?,
        "second" | "late" if args.len() == 1 => service::second(true, name == "late")?,
        "replay" | "late_local" if args.len() == 1 => service::second(false, name == "late_local")?,
        "local" | "closed_local" if args.len() == 1 => {
            service::run(false, false, name == "closed_local")?
        }
        "evidence" if args.len() == 1 => service::run(false, true, false)?,
        "duet" if args.len() == 1 => {
            println!("path,frequency_a,frequency_b,min_turns,max_turns,excursion,residual");
            for (label, t) in [("apart", 0.), ("contact", 0.5)] {
                let r = Duet::default().run(32768 * UNIT, |_, _| t)?;
                let p = r.phase(16384 * UNIT, 32768 * UNIT);
                println!(
                    "{label},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.5e}",
                    p.means[0],
                    p.means[1],
                    p.min,
                    p.max,
                    p.excursion(),
                    r.error()
                );
            }
        }
        "run" | "trace" if args.len() <= 2 => {
            let scene = args.get(1).map_or("natural", String::as_str);
            let s = Trial::scene(scene)?;
            let trace = name == "trace";
            if trace {
                println!("at,bright,dark,witness,load,work,pair_reserves,body_reserve,x0,x1,x2");
            }
            let r=s.run(180224*UNIT,|sample|{
                if trace{
                    let [a,b,c]=sample.reading.ports;
                    let g=sample.reading.glow;
                    println!("{},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{a:.12e},{b:.12e},{c:.12e}",
                        sample.at,sample.beams.bright,sample.beams.dark,g.field,g.load,g.work,sample.active,sample.reserve);
                }
            })?;
            if !trace {
                let time = |u| {
                    if u == 0 {
                        "none".to_string()
                    } else {
                        format!("{:.4}", u as f64 / UNIT as f64)
                    }
                };
                println!("Scene {scene} over 180224 nominal contacts");
                println!(
                    "Source A exhausted at {} and B at {}",
                    time(r.spent[0]),
                    time(r.spent[1])
                );
                println!(
                    "First lit at {}, last lit at {}, {} lit intervals",
                    time(r.first),
                    time(r.last),
                    r.spells
                );
                println!(
                    "Receiver used {:.7} work and exhausted at {}",
                    r.used,
                    time(r.depleted)
                );
                println!("After both sources plus 1024 contacts, input {:.8e}, receiver work {:.8e}, far output {:.8e}",r.after_input,r.after_work,r.after_glow);
                println!("Ring leader changes {} at width 240", r.turns);
                println!(
                    "Initial {:.12e}, exported {:.12e}, stored {:.12e}, residual {:.5e}",
                    r.initial, r.escaped, r.stored, r.error
                );
            }
        }
        _ => return Err("unknown experiment or wrong argument count".into()),
    }
    Ok(())
}
fn main() {
    if let Err(message) = run(&std::env::args().skip(1).collect::<Vec<_>>()) {
        eprintln!("{message}\nember circuit [base|cut|rest|weak] | duet | run [SCENE] | trace [SCENE] | services | local | evidence | second | replay | closed | late | closed_local | late_local\nScenes include {}",SCENES.join(", "));
        std::process::exit(1);
    }
}

fn circuit(name: &str) -> Result<(), String> {
    let mut c = Circuit::default();
    match name {
        "base" | "cut" => {}
        "rest" => c.speed = 0.,
        "weak" => c.speed *= 1e-4,
        _ => return Err("unknown circuit".into()),
    }
    let mut rig = c.build()?;
    let mut audit = Inspection::default();
    let mut arrival = [0; 2];
    let mut first = 0;
    let mut last = 0;
    let (mut power, mut paid, mut accepted) = (0., 0., 0.);
    for k in 1..=180224 {
        let read = rig.step(
            |c| {
                if name == "cut" && (4096 * UNIT..6144 * UNIT).contains(&c.end) {
                    0.
                } else {
                    1.
                }
            },
            |i, x, v| {
                if arrival[i] == 0 && v != 0. {
                    arrival[i] = x.at;
                }
                audit.observe(i, x);
            },
        )?;
        let g = read.reading.glow;
        if g.load >= aether_ember::device::LIT {
            if first == 0 {
                first = k;
            }
            last = k;
        }
        if rig
            .spent
            .iter()
            .all(|&t| t > 0 && t + 1024 * UNIT < read.at)
        {
            accepted += read.beams.dark.powi(2);
            power += g.field.powi(2);
            paid += g.work;
        }
    }
    let time = |u| {
        if u == 0 {
            "none".to_string()
        } else {
            format!("{:.4}", u as f64 / UNIT as f64)
        }
    };
    println!("Ember / {name} / 180224 nominal contacts");
    println!(
        "Initial endpoint speed {:.6}. Both emitters and the witness start still.",
        c.speed
    );
    println!(
        "First incident light      A {}    B {}",
        time(arrival[0]),
        time(arrival[1])
    );
    println!(
        "Visible far port          A {}    B {}",
        time(audit.first[0]),
        time(audit.first[1])
    );
    let p = audit.ports.phase(16384 * UNIT, 32768 * UNIT);
    if p.visible() {
        println!(
            "Relative phase spans {:.9} turn in the early test window.",
            p.excursion()
        );
    }
    println!(
        "Last source debit         A {}    B {}",
        time(rig.spent[0]),
        time(rig.spent[1])
    );
    if first != 0 {
        println!("Witness first lit at {first}, last lit at {last}.");
    } else {
        println!("The witness never lit.");
    }
    if rig.spent.iter().all(|&t| t != 0) {
        println!("Later than both depletions + 1024 contacts");
        println!("Received {accepted:.8e}    spent {paid:.8e}    radiated {power:.8e}");
    }
    println!(
        "Initial {:.9e}    exported {:.9e}    stored {:.9e}    residual {:.3e}",
        rig.initial,
        rig.exports,
        rig.stored(),
        rig.error()
    );
    Ok(())
}
