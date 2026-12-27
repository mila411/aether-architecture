use super::{save, Path, Result};
use aether_yoke::blind::{decode, encode, prepare, read, smooth, Seed, SEEDS};
use std::fmt::Write;

pub fn run(out: &Path) -> Result<()> {
    let mut trials=String::from("plan,seed,n,pump,sub,pilot,preparation,pump_work,slide,bearing,light_l,light_r,reference,dump,residual,flight,ratio,angle,duration,bound,product,inferred,conversion,field_error,after_error,same\n");
    let mut teeth = String::from("seed,k,position,dose,pilot,pilot_dose\n");
    let mut plans = String::from("seed,k,q_start,width,power\n");
    for n in [64, 256, 1024, 4096] {
        let reference = encode(&prepare(Seed::Lock, n)?.replay(Seed::Lock, 1)?.teeth, false);
        for seed in SEEDS {
            let key = seed.name();
            for plan in ["fit", "smooth"] {
                if plan == "smooth" && matches!(seed, Seed::Lock | Seed::Fresh) {
                    continue;
                }
                let tape = if plan == "fit" {
                    prepare(seed, n)?
                } else {
                    smooth(seed, n)?
                };
                if plan == "fit" && n == 256 {
                    let mut q = 0.;
                    for (k, d) in tape.loads().iter().enumerate() {
                        writeln!(plans, "{key},{k},{q:.14},{:.14},{:.14}", d.width, d.pump)?;
                        q += d.width;
                    }
                }
                let mut trials_to_run = vec![(seed, 1, true), (seed, 4, true)];
                if plan == "fit" {
                    trials_to_run.push((seed, 1, false));
                    if seed == Seed::Plus {
                        trials_to_run.push((Seed::Minus, 1, true));
                    }
                    if seed == Seed::Minus {
                        trials_to_run.push((Seed::Plus, 1, true));
                    }
                }
                for (installed, sub, pilot) in trials_to_run {
                    let r = if pilot {
                        tape.replay(installed, sub)?
                    } else {
                        tape.unlit(installed, sub)?
                    };
                    let bare = encode(&r.teeth, false);
                    let visible = decode(&encode(&r.teeth, pilot))?;
                    let e = read(&visible)?;
                    if seed == installed && n == 256 && plan == "fit" && pilot && sub == 1 {
                        for (k, h) in visible.iter().enumerate() {
                            writeln!(
                                teeth,
                                "{key},{k},{:.10},{:.10},{:.10},{:.10}",
                                h.position, h.dose, h.pilot, h.pilot_dose
                            )?;
                        }
                    }
                    let columns = e
                        .separated
                        .map_or_else(|| "NA,NA".to_owned(), |(z, g)| format!("{z:.12},{g:.12}"));
                    write!(
                        trials,
                        "{plan},{},{n},{key},{sub},{pilot}",
                        installed.name()
                    )?;
                    for x in [
                        r.preparation,
                        r.pump,
                        r.slide,
                        r.bearing,
                        r.light[0],
                        r.light[1],
                        r.reference,
                        r.dump,
                    ] {
                        write!(trials, ",{x:.13}")?;
                    }
                    write!(trials, ",{:.6e}", r.residual)?;
                    for x in [
                        r.flight, r.outgoing, r.angle, r.duration, e.duration, e.product,
                    ] {
                        write!(trials, ",{x:.13}")?;
                    }
                    writeln!(
                        trials,
                        ",{columns},{:.8e},{:.11},{}",
                        r.field_error,
                        r.after_error,
                        bare == reference
                    )?;
                }
            }
        }
    }
    save(out, "optics", trials)?;
    save(out, "teeth", teeth)?;
    save(out, "pump", plans)
}
