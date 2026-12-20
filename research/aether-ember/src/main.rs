#![forbid(unsafe_code)]
//! Text-only instrument. No external clock enters the physics.
mod service;
use aether_ember::{
    bench::{Trial, SCENES},
    duet::Duet,
    transport::UNIT,
};

fn run(args: &[String]) -> Result<(), String> {
    let Some(name) = args.first() else {
        return Err("choose an experiment".into());
    };
    match name.as_str() {
        "worker" => service::worker(&args[1..])?,
        "services" if args.len() == 1 => service::run(true, false)?,
        "second" if args.len() == 1 => service::second(true)?,
        "replay" if args.len() == 1 => service::second(false)?,
        "local" if args.len() == 1 => service::run(false, false)?,
        "evidence" if args.len() == 1 => service::run(false, true)?,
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
        eprintln!("{message}\nember duet | run [SCENE] | trace [SCENE] | services | local | evidence | second | replay\nScenes include {}",SCENES.join(", "));
        std::process::exit(1);
    }
}
