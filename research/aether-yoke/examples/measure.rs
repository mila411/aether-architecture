#![forbid(unsafe_code)]
//! Bounded, independently replayable groups of numerical experiments.
use aether_yoke::{
    cases::{named, CASES},
    joint::Bearing,
    Run,
};
use std::{env, f64::consts::FRAC_PI_2, fmt::Write as _, fs, path::Path};
mod loads;
mod optical;
mod processes;
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const MESHES: [usize; 6] = [128, 256, 512, 1024, 2048, 4096];
fn save(dir: &Path, name: &str, table: String) -> Result<()> {
    let mut rows = table.lines();
    let width = rows.next().ok_or("missing header")?.split(',').count();
    for row in rows {
        if row.split(',').count() != width
            || row
                .split(',')
                .any(|v| v.is_empty() || matches!(v, "NaN" | "inf" | "-inf"))
        {
            return Err(format!("invalid row in {name}   {row}").into());
        }
    }
    fs::write(dir.join(format!("{name}.csv")), table)?;
    Ok(())
}
fn t(x: Option<f64>) -> String {
    x.map_or_else(|| "NA".into(), |a| format!("{a:.11}"))
}
fn verdict(r: &Run, i: usize) -> &'static str {
    match r.verdict(i, 1e-5) {
        Some(true) => "yes",
        Some(false) => "no",
        None => "open",
    }
}
fn side(i: usize) -> &'static str {
    ["left", "right"][i]
}

fn loops(out: &Path) -> Result<()> {
    let mut setups =
        String::from("case,locked,inertia,drag,flight,shutter,feed_l,feed_r,release_l,release_r\n");
    let mut trials=String::from("case,n,close_l,close_r,stroke_l,stroke_r,return_r,retained,back_l,back_r,angle,brake,spring_work,verdict\n");
    let mut hands=String::from("case,n,side,lamp,stroke,closure,position_at_closure,energy_mark,travel_mark,return_mark,drive,sent,caught,held,recycled,shaft,dose,travel,other_component,reply,dial,mass,verdict\n");
    let mut costs=String::from("case,n,injected,upstream,in_spur,downstream,extension,strain,slide_heat,spin,brake,clock,clock_heat,shaft,springs,absorbed,slide_clock,slide_bills,slide_reply,joint_first,joint_second,joint_reply,reserve,overshoot,bridge_error,chord_error,work_error,iterations,error\n");
    let mut fronts =
        String::from("case,n,at,in_l,in_r,out_l,out_r,spring_work,report_work,brake,spin\n");
    let mut film=String::from("case,q,turn,at,z,gain,angle,speed,spin,brake,report_work,spring_work,in_l,in_r,bill_l,bill_r,out_l,out_r\n");
    let mut samples = String::from(
        "case,t,dial_l,dial_r,shaft_l,shaft_r,dose_l,dose_r,pos_l,pos_r,reply_l,reply_r\n",
    );
    for &key in CASES {
        let spec = named(key, 128)?;
        let [locked, m, d] = match spec.bearing {
            Bearing::Locked(_) => [1., 0., 0.],
            Bearing::Free { inertia, drag } => [0., inertia, drag],
        };
        writeln!(
            setups,
            "{key},{locked},{m},{d},{},{:?},{},{},{},{}",
            if spec.slide.is_some() {
                "soft"
            } else {
                "fixed"
            },
            spec.rule,
            spec.feed[0],
            spec.feed[1],
            spec.release[0],
            spec.release[1]
        )?;
        for n in MESHES {
            let r = named(key, n)?.run()?;
            let a = r.account;
            let [l, p] = r.hands;
            writeln!(
                trials,
                "{key},{n},{},{},{},{},{},{:.11},{:.11},{:.11},{:.11},{:.11},{:.11},{}",
                t(l.closure),
                t(p.closure),
                t(l.stroke),
                t(p.stroke),
                t(p.first_return),
                l.local.shaft,
                l.local.reply,
                p.local.reply,
                r.joint.angle(),
                a.brake,
                a.joint_work[2],
                verdict(&r, 0)
            )?;
            for (i, h) in r.hands.iter().enumerate() {
                let y = h.local;
                writeln!(hands,"{key},{n},{},{:.11},{},{},{},{},{},{},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{}",
                    side(i),r.triggers()?[i],t(h.stroke),t(h.closure),t(h.position_at_closure),t(h.energy),t(h.displacement),t(h.first_return),
                    a.lamp_inputs[i],h.sent,h.caught,h.held,h.recycled,y.shaft,y.dose,y.travel[0],y.travel[1],y.reply,y.dial,y.mass,verdict(&r,i))?;
            }
            write!(costs, "{key},{n}")?;
            for x in [
                a.injected,
                a.upstream,
                a.in_spur,
                a.downstream,
                a.extension,
                a.strain,
                a.slide_heat,
                a.spin,
                a.brake,
                a.clock,
                a.clock_heat,
                a.shaft,
                a.springs,
                a.absorbed,
                a.slide_work[0],
                a.slide_work[1],
                a.slide_work[2],
                a.joint_work[0],
                a.joint_work[1],
                a.joint_work[2],
                a.reserve,
            ] {
                write!(costs, ",{x:.13}")?;
            }
            writeln!(
                costs,
                ",{:.6e},{:.6e},{:.6e},{:.6e},{},{:.6e}",
                a.overshoot, a.bridge_error, a.peak_chord, a.peak_work, a.peak_iterations, a.error
            )?;
            if let Some(x) = r.at_stroke[0] {
                writeln!(
                    fronts,
                    "{key},{n},{},{:.13},{:.13},{:.13},{:.13},{:.13},{:.13},{:.13},{:.13}",
                    t(l.stroke),
                    x.incident[0],
                    x.incident[1],
                    x.outgoing[0],
                    x.outgoing[1],
                    x.spring_work(),
                    x.report_work,
                    x.brake,
                    x.spin()
                )?;
            }
            if n == 2048
                && [
                    "reed",
                    "reed-empty",
                    "empty",
                    "held",
                    "one-percent",
                    "full",
                    "loop",
                    "travel",
                    "heavier",
                ]
                .contains(&key)
            {
                for x in r.film.iter().skip(7).step_by(8) {
                    write!(film, "{key}")?;
                    for v in [
                        x.q,
                        x.turn,
                        x.at,
                        x.z,
                        x.gain,
                        x.angle,
                        x.speed,
                        x.kinetic,
                        x.brake,
                        x.work[0] + x.work[1],
                        x.work[2],
                        x.back[0],
                        x.back[1],
                        x.report[0],
                        x.report[1],
                        x.spring[0],
                        x.spring[1],
                    ] {
                        write!(film, ",{v:.9}")?;
                    }
                    film.push('\n');
                }
                for (j, (a, b)) in r.log[0].iter().zip(&r.log[1]).enumerate().step_by(n / 16) {
                    write!(samples, "{key},{:.5}", j as f64 / n as f64)?;
                    for v in [
                        a.dial,
                        b.dial,
                        a.shaft,
                        b.shaft,
                        a.dose,
                        b.dose,
                        a.travel[0],
                        b.travel[0],
                        a.reply,
                        b.reply,
                    ] {
                        write!(samples, ",{v:.10}")?;
                    }
                    samples.push('\n');
                }
            }
        }
    }
    for (name, table) in [
        ("setups", setups),
        ("trials", trials),
        ("hands", hands),
        ("costs", costs),
        ("fronts", fronts),
        ("film", film),
        ("samples", samples),
    ] {
        save(out, name, table)?;
    }
    Ok(())
}

fn controls(out: &Path) -> Result<()> {
    let mut pairs = String::from(
        "n,first,second,common,first_difference,common_pitch,return_r,stroke_first,stroke_second\n",
    );
    let mut mirror = String::from("case,n,angle,speed,local,dates,work,reverse\n");
    let mut transfer = String::from(
        "joint,n,share,close_r,stroke_l,return_r,kept,back_l,back_r,spring_work,brake,verdict\n",
    );
    for n in MESHES {
        let keys = ["empty", "one-percent", "full"];
        let runs = keys.map(|k| named(k, n).unwrap().run().unwrap());
        for (i, j) in [(0, 1), (0, 2), (1, 2)] {
            let (x, y) = (&runs[i], &runs[j]);
            let k = x.prefix(y, 1)?;
            assert!(
                k > 0 && k < x.log[1].len() && x.hands[1].first_return == y.hands[1].first_return
            );
            writeln!(
                pairs,
                "{n},{},{},{k},{:.11},{:.11},{},{},{}",
                keys[i],
                keys[j],
                k as f64 / n as f64,
                x.log[1][k - 1].dial,
                t(x.hands[1].first_return),
                t(x.hands[0].stroke),
                t(y.hands[0].stroke)
            )?;
        }
    }
    for n in [128, 512, 2048] {
        for key in [
            "one-percent",
            "empty",
            "held",
            "loop",
            "travel",
            "fixed-flight",
        ] {
            let spec = named(key, n)?;
            let a = spec.run()?;
            let b = spec.mirrored().run()?;
            let mut rev = spec;
            rev.reverse = true;
            let c = rev.run()?;
            let mut local = 0_f64;
            let mut dates = 0_f64;
            for i in 0..2 {
                let x = a.hands[i];
                let y = b.hands[1 - i];
                for (s, v) in [
                    (x.closure, y.closure),
                    (x.stroke, y.stroke),
                    (x.first_return, y.first_return),
                ] {
                    dates = dates.max((s.unwrap_or(-1.) - v.unwrap_or(-1.)).abs());
                }
                for (v, w) in a.log[i].iter().zip(&b.log[1 - i]) {
                    for (s, t) in [
                        (v.mass, w.mass),
                        (v.dial, w.dial),
                        (v.shaft, w.shaft),
                        (v.dose, w.dose),
                        (v.travel[0], w.travel[0]),
                        (v.travel[1], w.travel[1]),
                        (v.reply, w.reply),
                    ] {
                        local = local.max((s - t).abs());
                    }
                }
            }
            let same = a.log == c.log && a.account == c.account && a.hands == c.hands;
            writeln!(
                mirror,
                "{key},{n},{:.6e},{:.6e},{local:.6e},{dates:.6e},{:.6e},{same}",
                (a.joint.angle() + b.joint.angle() - FRAC_PI_2).abs(),
                (a.joint.speed() + b.joint.speed()).abs(),
                (a.account.brake - b.account.brake).abs()
            )?;
        }
        for (name, key) in [("locked", "reed"), ("free", "loop")] {
            for share in [
                0., 0.003, 0.004, 0.005, 0.0075, 0.009, 0.0091, 0.00915, 0.00916, 0.0092, 0.00925,
                0.0095, 0.01, 0.012, 0.02, 0.05, 0.1, 1.,
            ] {
                let mut spec = named(key, n)?;
                spec.feed = [share, 0.];
                let r = spec.run()?;
                let [l, p] = r.hands;
                writeln!(
                    transfer,
                    "{name},{n},{share},{},{},{},{:.12},{:.12},{:.12},{:.12},{:.12},{}",
                    t(p.closure),
                    t(l.stroke),
                    t(p.first_return),
                    l.local.shaft,
                    l.local.reply,
                    p.local.reply,
                    r.account.joint_work[2],
                    r.account.brake,
                    verdict(&r, 0)
                )?;
            }
        }
    }
    for (name, table) in [
        ("prefix", pairs),
        ("mirror", mirror),
        ("transfer", transfer),
    ] {
        save(out, name, table)?;
    }
    Ok(())
}

fn isolation(out: &Path) -> Result<()> {
    use aether_yoke::isolation::{experiment, SETUPS};
    let mut rows=String::from("case,n,share,lamp_l,lamp_r,drive_l,drive_r,stroke_l,close_l,close_r,travel_r,return_r,kept,bill_l,bill_r,terminated,dose_l,dose_r,held_l,released_l,released_r,back_l,back_r,joint_reply,brake,front_payment,upstream,spur,downstream,strain,spin,springs,reserve,available,bound,first_blocked,left_blocked,verdict,common,clock_error,post_error\n");
    for n in [128, 512, 2048, 4096] {
        for &key in SETUPS {
            let off = experiment(key, 0., n)?;
            let on = experiment(key, 1., n)?;
            let common = on.right_prefix(&off)?;
            for x in [&off, &on] {
                let r = &x.posts;
                let [l, p] = r.hands;
                let a = r.account;
                let [u, v] = x.clock.triggers()?;
                let state = match x.verdict(1e-5) {
                    Some(true) => "yes",
                    Some(false) => "no",
                    None => "open",
                };
                write!(
                    rows,
                    "{key},{n},{},{u:.12},{v:.12},{:.12},{:.12},{},{},{},{},{}",
                    r.rig.feed[0],
                    a.lamp_inputs[0],
                    a.lamp_inputs[1],
                    t(l.stroke),
                    t(l.closure),
                    t(p.closure),
                    t(p.displacement),
                    t(p.first_return)
                )?;
                for y in [
                    l.local.shaft,
                    l.sent,
                    p.sent,
                    a.terminated,
                    l.local.dose,
                    p.local.dose,
                    l.held,
                    l.caught - l.held,
                    p.caught - p.held,
                    l.local.reply,
                    p.local.reply,
                    a.joint_work[2],
                    a.brake,
                ] {
                    write!(rows, ",{y:.13}")?;
                }
                write!(rows, ",{}", t(r.at_stroke[0].map(|f| f.spring_work())))?;
                for y in [
                    a.upstream,
                    a.in_spur,
                    a.downstream,
                    a.strain,
                    a.spin,
                    a.springs,
                    a.reserve,
                    x.available(),
                    x.reachable(1e-5),
                ] {
                    write!(rows, ",{y:.13}")?;
                }
                writeln!(
                    rows,
                    ",{},{},{state},{common},{:.6e},{:.6e}",
                    x.first_blocked(1e-5),
                    x.left_cannot_close(1e-5),
                    x.clock.account.error,
                    a.error
                )?;
            }
        }
    }
    save(out, "isolation", rows)
}

// Vary only the two constitutive constants on the silent-arm bench.
fn bearings(out: &Path) -> Result<()> {
    use aether_yoke::isolation::bearing_pair;
    let mut table = String::from("n,inertia,drag,share,close_l,close_r,stroke_l,return_r,kept,dose_l,dose_r,back_l,back_r,terminated,bill_r,drive_l,drive_r,kept_r,caught,spring_work,brake,spin,held,upstream,downstream,reserve,available,bound,first_blocked,verdict,front_payment,common,error\n");
    for n in [512, 2048, 4096] {
        for inertia in [0.01, 0.001, 0.0001] {
            for drag in [0.01, 0.001, 0.0001] {
                let [off, on] = bearing_pair(inertia, drag, n)?;
                let common = on.right_prefix(&off)?;
                for x in [&off, &on] {
                    let r = &x.posts;
                    let [l, p] = r.hands;
                    let a = r.account;
                    let state = match x.verdict(1e-5) {
                        Some(true) => "yes",
                        Some(false) => "no",
                        None => "open",
                    };
                    write!(
                        table,
                        "{n},{inertia},{drag},{},{},{},{},{}",
                        r.rig.feed[0],
                        t(l.closure),
                        t(p.closure),
                        t(l.stroke),
                        t(p.first_return)
                    )?;
                    for v in [
                        l.local.shaft,
                        l.local.dose,
                        p.local.dose,
                        l.local.reply,
                        p.local.reply,
                        a.terminated,
                        p.sent,
                        a.lamp_inputs[0],
                        a.lamp_inputs[1],
                        p.local.shaft,
                        l.caught + p.caught,
                        a.joint_work[2],
                        a.brake,
                        a.spin,
                        a.springs,
                        a.upstream,
                        a.downstream,
                        a.reserve,
                        x.available(),
                        x.reachable(1e-5),
                    ] {
                        write!(table, ",{v:.13}")?;
                    }
                    writeln!(
                        table,
                        ",{},{state},{},{common},{:.6e}",
                        x.first_blocked(1e-5),
                        t(r.at_stroke[0].map(|q| q.spring_work())),
                        a.error
                    )?;
                }
            }
        }
    }
    save(out, "bearings", table)
}

fn main() -> Result<()> {
    let mut args = env::args().skip(1);
    let group = args
        .next()
        .ok_or("choose loops, controls, optics, loads, isolation, bearings or processes")?;
    let dest = args.next().ok_or("supply an output directory")?;
    if args.next().is_some() {
        return Err("unexpected argument".into());
    }
    let out = Path::new(&dest);
    fs::create_dir_all(out)?;
    match group.as_str() {
        "loops" => loops(out),
        "isolation" => isolation(out),
        "bearings" => bearings(out),
        "controls" => controls(out),
        "optics" => optical::run(out),
        "loads" => loads::run(out),
        "processes" => processes::run(out),
        _ => Err("unknown group".into()),
    }
}
