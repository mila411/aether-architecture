use super::{f, n, save, verdict, Result, MESHES, ROUTES};
use aether_chime::{
    arm::{self, Arm, Light, Route, Strip},
    drive::Lamps,
    end::End,
    listen::{Calibration, Estimate, Reader},
    wire::{calibrate, prepare},
    COST, STROKE,
};
use aether_yoke::joint::Bearing;
use std::{fmt::Write as _, path::Path};

fn measure(
    plates: &mut String,
    trace: &mut String,
    lamps: &Lamps,
    name: &str,
    mode: &str,
    arm: Arm,
    reference: &[Light],
) -> Result<Vec<Strip>> {
    let mesh = lamps.mesh();
    let mut hist = Vec::with_capacity(16 * mesh);
    let p = arm.run(lamps, |_, s| hist.push(s))?;
    let a = p.hands;
    let common = hist
        .iter()
        .zip(reference)
        .take_while(|(l, r)| l.right.same(**r))
        .count();
    let absorbed = p.mufflers.iter().map(|v| v.removed()).sum::<f64>();
    let reversible = p.mufflers.iter().map(|v| v.stored()).sum::<f64>();
    writeln!(plates,"{mesh},{name},{mode},{},{},{},{},{},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.6e},{:.6e},{:.9e},{common},{},{},{}",
        f(a.closure),f(a.stroke[0]),f(a.stroke[1]),f(a.first_answer),f(a.first_read),
        p.input[0],p.input[1],p.reserve,a.shaft[0],a.shaft[1],a.bill[0],a.bill[1],
        a.caught,a.held,a.waste,a.dose[0],a.dose[1],
        a.spring_in,a.spring_back,a.spring_read,p.load.removed(),p.load.kinetic(),p.load.elastic(),
        a.report_back,absorbed,reversible,p.flight,p.stub,p.joint.heat(),p.joint.kinetic(),
        p.spent(),p.stored(),p.upper(),p.joint.angle(),p.residual(),p.peak,p.min_projection,p.blocked(),verdict(p.outcome()),hist.len())?;
    if mesh == 2048 && name == "tuned" {
        let mut seen = Reader::new(mesh, Calibration::default())?;
        let mut incoming = 0.;
        let mut outgoing = 0.;
        for (i, s) in hist.iter().enumerate() {
            let r = seen.hear(s.right)?;
            let a = s.hands;
            incoming += s.right.received[2].powi(2) / mesh as f64;
            outgoing += s.right.sent[2].powi(2) / mesh as f64;
            if (i + 1) % (mesh / 16) == 0 {
                writeln!(trace,"{mode},{:.5},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.8e}",
                    (i+1)as f64/mesh as f64,lamps.dial()[i+1],a.shaft[0],s.load.removed(),s.load.stored(),a.waste,
                    a.spring_in,a.spring_back,outgoing,incoming,a.dose[1],s.theta,s.load.position(),s.velocity,s.right.received[2],r.removed,r.bill.unwrap(),r.aligned,r.mismatch)?;
            }
        }
    }
    Ok(hist)
}

const READ:&str="n,case,mode,digits,trip_shift,inertia_scale,mass_scale,read,status,contact_error,angle_error,loss_error,bill_error,peak,discrepancy,reflected,loss,bill,mismatch,paid,need,budget,change,base,estimate,truth,control\n";
struct Perturb {
    digits: i32,
    shift: i32,
    inertia: f64,
    mass: f64,
}
const IDEAL: Perturb = Perturb {
    digits: 0,
    shift: 0,
    inertia: 1.,
    mass: 1.,
};
fn recover(
    table: &mut String,
    lamps: &Lamps,
    case: &str,
    mode: &str,
    hist: &[Strip],
    change: Perturb,
) -> Result<()> {
    let mesh = lamps.mesh();
    let Perturb {
        digits,
        shift,
        inertia,
        mass,
    } = change;
    let mut spec = calibrate(case)?;
    spec.right_trip += shift as f64 / mesh as f64;
    spec.inertia *= inertia;
    if let End::Moving(ref mut load) = spec.load {
        load.mass *= mass;
    }
    let mut reader = Reader::new(mesh, spec)?;
    let mut status = "ok";
    let (mut paid, mut need, mut budget, mut changed) = (None, None, None, None);
    let (mut base, mut estimate, mut truth, mut control) = (None, None, None, None);
    let mut r = Estimate::default();
    let mut read = 0;
    let (mut contact, mut angle, mut loss, mut billing) = (0_f64, 0_f64, 0_f64, 0_f64);
    let scale = 10f64.powi(digits);
    let round = |v: f64| {
        if digits == 0 {
            v
        } else {
            (v * scale).round() / scale
        }
    };
    for (i, s) in hist.iter().enumerate() {
        let wave = Light {
            sent: s.right.sent.map(round),
            received: s.right.received.map(round),
        };
        r = match reader.hear(wave) {
            Ok(r) => r,
            Err(message) => {
                status = message;
                break;
            }
        };
        read = i + 1;
        if i >= 5 * mesh / 8 {
            angle = angle.max((r.theta - hist[i - 5 * mesh / 8].theta).abs());
        }
        if i >= 5 * mesh / 4 {
            let y = hist[i - 5 * mesh / 4];
            contact = contact
                .max((y.left.received[2] - r.contact[0]).abs())
                .max((y.left.sent[2] - r.contact[1]).abs());
            loss = loss.max((y.load.removed() - r.removed).abs());
        }
        if let Some(v) = r.bill {
            if i >= 3 * mesh / 2 {
                billing = billing.max((v - hist[i - 3 * mesh / 2].hands.bill[0]).abs());
            }
        }
        if r.paid() {
            paid.get_or_insert(read);
        }
        if r.necessary() {
            need.get_or_insert(read);
        }
        if r.change() {
            changed.get_or_insert(read);
        }
        if r.budget() && budget.is_none() {
            budget = Some(read);
            base = r.without();
            estimate = r.bill.map(|b| b * STROKE / COST);
            let visible = read.checked_sub(3 * mesh / 2).ok_or("acausal inference")?;
            truth = Some(hist[visible - 1].hands.shaft[0]);
            control = Some(
                lamps.strips()[..visible].iter().map(|a| a[0]).sum::<f64>() * STROKE
                    / (STROKE + COST),
            );
        }
    }
    writeln!(table,"{mesh},{case},{mode},{digits},{shift},{inertia},{mass},{read},{status},{contact:.9e},{angle:.9e},{loss:.9e},{},{:.9e},{:.9e},{:.12},{:.12},{},{:.9e},{},{},{},{},{},{},{},{}",
        r.bill.map_or("-".into(),|_|format!("{billing:.9e}")),r.peak_defect,r.discrepancy,r.reflected,r.removed,f(r.bill),r.mismatch,
        n(paid),n(need),n(budget),n(changed),f(base),f(estimate),f(truth),f(control))?;
    Ok(())
}

pub fn run(dir: &Path) -> Result<()> {
    let mut table="n,case,mode,closure,stroke,right_stroke,answer,read_start,left_in,right_in,reserve,shaft,right_shaft,bill,right_bill,caught,held,waste,left_dose,right_dose,incident,reflected,seen,removed,kinetic,elastic,stub_back,stub_heat,stub_store,flight,stub,brake,spin,spent,stored,upper,angle,residual,peak,min_projection,prefix,blocked,outcome,rows\n".to_string();
    let mut trace="mode,t,dial,shaft,removed,stored,waste,incident,reflected,sent,received,dose,theta,x,v,light,loss,bill,aligned,mismatch\n".to_string();
    let mut read = READ.to_string();
    let mut errors = READ.to_string();
    let mut limit="n,pitch_left,pitch_right,closure,stroke,shaft,old_closure,old_stroke,old_shaft,source_max,simulation_error\n".to_string();
    for mesh in MESHES {
        let lamps = Lamps::new(mesh)?;
        for name in ["matched", "quiet", "sounding", "tuned"] {
            let spec = prepare(name, "shaft")?;
            let (p, reference) = spec.record(&lamps)?;
            if name == "matched" {
                let old = aether_yoke::isolation::experiment("light", 1., mesh)?.posts;
                writeln!(
                    limit,
                    "{mesh},{:.12},{:.12},{},{},{:.12},{},{},{:.12},{:.12},{:.9e}",
                    lamps.triggers[0],
                    lamps.triggers[1],
                    f(p.hands.closure),
                    f(p.hands.stroke[0]),
                    p.hands.shaft[0],
                    f(old.hands[1].closure),
                    f(old.hands[0].stroke),
                    old.hands[0].local.shaft,
                    lamps.energy[0] * STROKE / (STROKE + COST) + lamps.reserve,
                    lamps.error
                )?;
            }
            for mode in ROUTES {
                let hist = measure(
                    &mut table,
                    &mut trace,
                    &lamps,
                    name,
                    mode,
                    prepare(name, mode)?,
                    &reference,
                )?;
                recover(&mut read, &lamps, name, mode, &hist, IDEAL)?;
                if name == "tuned" && matches!(mesh, 512 | 2048 | 4096) {
                    for digits in [12, 10, 9, 8, 7, 6, 5, 4, 3] {
                        recover(
                            &mut errors,
                            &lamps,
                            name,
                            mode,
                            &hist,
                            Perturb { digits, ..IDEAL },
                        )?;
                    }
                    for shift in [-1, 1] {
                        recover(
                            &mut errors,
                            &lamps,
                            name,
                            mode,
                            &hist,
                            Perturb { shift, ..IDEAL },
                        )?;
                    }
                    for x in [0.95, 0.99, 1.01, 1.05] {
                        recover(
                            &mut errors,
                            &lamps,
                            name,
                            mode,
                            &hist,
                            Perturb {
                                inertia: x,
                                ..IDEAL
                            },
                        )?;
                        recover(
                            &mut errors,
                            &lamps,
                            name,
                            mode,
                            &hist,
                            Perturb { mass: x, ..IDEAL },
                        )?;
                    }
                }
            }
            if name == "quiet" || name == "sounding" {
                for (mode, load) in [
                    ("fixed", End::Fixed),
                    ("free", End::new(0.125, 0.25, 0.)),
                    ("mirror", End::new(0.125, 0.25, 2.)),
                ] {
                    if mode == "mirror" && name != "sounding" {
                        continue;
                    }
                    let a = if mode == "mirror" {
                        Arm {
                            muffler: End::new(0.0625, 1., 1.),
                            ..spec
                        }
                    } else {
                        Arm { load, ..spec }
                    };
                    measure(&mut table, &mut trace, &lamps, name, mode, a, &reference)?;
                }
            }
        }
    }
    save(dir, "posts", table)?;
    save(dir, "visible", read)?;
    save(dir, "perturb", errors)?;
    save(dir, "motion", trace)?;
    save(dir, "limit", limit)
}

pub fn materials(dir: &Path) -> Result<()> {
    let mut grid="n,case,m,k,d,closure,stroke,shaft,upper,incoming,reflected,removed,stored,residual,outcome\n".to_string();
    for mesh in [256, 512] {
        let lamps = Lamps::new(mesh)?;
        for name in ["quiet", "sounding"] {
            for m in [0.015625, 0.0625, 0.125, 0.5, 1.] {
                for k in [0.0625, 0.25, 1., 4., 16.] {
                    for d in [0., 0.0625, 0.25, 0.5, 1., 2., 4., 16.] {
                        let p = Arm {
                            load: End::new(m, k, d),
                            ..prepare(name, "shaft")?
                        }
                        .run(&lamps, |_, _| {})?;
                        let a = p.hands;
                        writeln!(grid,"{mesh},{name},{m},{k},{d},{},{},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.6e},{}",
                            f(a.closure),f(a.stroke[0]),a.shaft[0],p.upper(),a.spring_in,a.spring_back,p.load.removed(),p.load.stored(),p.residual(),verdict(p.outcome()))?;
                    }
                }
            }
        }
    }
    save(dir, "materials", grid)?;
    // Reproduce both exploratory grids, including settings with no payment.
    let lamps = Lamps::new(128)?;
    let mut pilot =
        "grid,m,k,d,inertia,drag,closure,stroke,outcome,minimum,clutch,score\n".to_string();
    let mut visit = |group: &str, m: f64, k: f64, d: f64, inertia: f64, drag: f64| -> Result<()> {
        let spec = Arm {
            muffler: End::new(m, k, d),
            bearing: Bearing::Free { inertia, drag },
            ..arm::quiet()
        };
        let p = spec.run(&lamps, |_, _| {})?;
        let clutch = if p.outcome() == Some(true) {
            Some(
                Arm {
                    route: Route::Clutch,
                    ..spec
                }
                .run(&lamps, |_, _| {})?
                .min_projection,
            )
        } else {
            None
        };
        writeln!(
            pilot,
            "{group},{m},{k},{d},{inertia},{drag},{},{},{},{:.12},{},{}",
            f(p.hands.closure),
            f(p.hands.stroke[0]),
            verdict(p.outcome()),
            p.min_projection,
            f(clutch),
            f(clutch.map(|v| v.min(p.min_projection)))
        )?;
        Ok(())
    };
    for m in [0.03125, 0.0625, 0.125, 0.25, 0.5] {
        for k in [0.03125, 0.125, 0.25, 0.5, 1., 2., 4.] {
            for d in [1., 1.125, 1.25, 1.5, 1.75, 2., 2.5, 3., 4., 6., 8., 12.] {
                visit("stub", m, k, d, 0.001, 0.001)?;
            }
        }
    }
    let range = [0.0005, 0.001, 0.002, 0.005, 0.01, 0.02, 0.05, 0.1, 0.2, 0.5];
    for i in range {
        for drag in range {
            for d in [1., 1.5, 2., 3., 4., 6., 8., 12., 16., 32.] {
                visit("joint", 0.125, 0.25, d, i, drag)?;
            }
        }
    }
    save(dir, "projection", pilot)
}
