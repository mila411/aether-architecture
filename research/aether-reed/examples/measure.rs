#![forbid(unsafe_code)]
//! Short deterministic panels. The caller chooses an empty output
//! directory. Each group writes only new files.
use aether_reed::{
    contact::Return,
    devices::{named, CASES},
    line::Trace,
    Bench, Run,
};
use aether_shuttle::{
    bridge::Side,
    combined::GAIN,
    resolution::stable,
    thermal::{self, Sample},
};
use std::{env, fs::OpenOptions, io::Write, path::Path};
mod processes;
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
fn val(x: Option<f64>) -> String {
    x.map_or_else(
        || "NA".into(),
        |x| {
            assert!(x.is_finite());
            format!("{x:.11}")
        },
    )
}
fn answer(x: Option<bool>) -> &'static str {
    match x {
        Some(true) => "yes",
        Some(false) => "no",
        None => "open",
    }
}
fn save(out: &Path, key: &str, data: &str) -> Result<()> {
    let path = out.join(format!("{key}.csv"));
    let mut file = OpenOptions::new().write(true).create_new(true).open(path)?;
    file.write_all(data.as_bytes())?;
    println!("{key} {}", data.lines().count() - 1);
    Ok(())
}
macro_rules! row {
    ($table:expr, $($elem:expr),+ $(,)?) => {{
        let v=[$($elem.to_string()),+];
        let row=v.join(",");
        assert!(!row.contains("NaN") && !row.contains("inf,"));
        $table.push_str(&row);
        $table.push('\n');
    }}
}
fn side(i: usize) -> &'static str {
    ["left", "right"][i]
}

fn ledger(rows: &mut String, key: &str, n: usize, guide: &str, t: &Trace) {
    let a = t.ledger;
    row!(
        rows,
        key,
        n,
        guide,
        t.strips,
        t.minimum_gain,
        t.maximum_gain,
        t.peak_extension,
        t.clock_work,
        t.bills[0].exchange,
        t.bills[1].exchange,
        t.return_work,
        a.before,
        a.after,
        a.stored,
        a.heat,
        a.kinetic,
        a.contacts,
        a.kept,
        a.spring,
        a.collected,
        a.peak_exchange_error,
        a.error
    );
}

fn setup(out: &Path) -> Result<()> {
    let mut rows=String::from("case,mount,drift,clock_k,clock_drag,post_k,post_drag,skew,fee,rule,outlet,share,reflect,extra\n");
    for id in CASES {
        let b = named(id, 256)?;
        let m = b.meter;
        let outlet = match m.outlet {
            Return::Hold => "hold",
            Return::Witness => "witness",
            Return::Shaft(_) => "shaft",
        };
        assert_eq!(b.clock.skew, b.post.skew);
        row!(
            rows,
            id,
            format!("{:?}", b.mount),
            b.drift,
            b.clock.stiffness,
            b.clock.drag,
            b.post.stiffness,
            b.post.drag,
            b.post.skew,
            m.fee,
            format!("{:?}", m.rule),
            outlet,
            m.outlet.share(),
            m.reflect,
            b.extra
        );
    }
    save(out, "setups", &rows)
}

fn benchmark(out: &Path) -> Result<()> {
    setup(out)?;
    let mut trials=String::from("case,n,start_l,start_r,probe,left,right,lag,stroke_l,stroke_r,energy_r,charge_at_energy,travel_r,pitch_l,pitch_r,kept_l,kept_r,return_l,reused_l,surplus_r,reserve,overshoot,residual\n");
    let mut ends=String::from("case,n,hand,stroke,closed,energy,area_at_energy,travel,echo,paid,witness,caught,held,delivered,reused,fold,there,back,extension,word,stroke_y,close_y,travel_y,witness_y\n");
    let mut balances=String::from("case,n,guide,strips,min_gain,max_gain,max_delay,clock,report_l,report_r,return,upstream,downstream,elastic,heat,kinetic,contacts,kept,spring,meters,exchange_error,residual\n");
    let mut bills = String::from(
        "case,n,source,emitted,upstream,exchange,downstream,absorbed,area_flying,area,residual\n",
    );
    let mut film = String::from("case,t,work_l,energy_r,area_r,returned_l,guide_l,guide_r\n");
    let mut pressure = String::from("case,q,t,z,heat,stored,clock,report,reply,gain\n");
    for n in [256, 512, 1024, 2048] {
        for &id in CASES {
            let r = named(id, n)?.run()?;
            let [l, p] = r.catches;
            let a = r.log[0].last().unwrap();
            row!(
                trials,
                id,
                n,
                r.origins.0,
                r.origins.1,
                val(r.probe),
                val(l.own),
                val(p.own),
                val(r.lag()),
                answer(r.stroke(0, 1e-5)),
                answer(r.stroke(1, 1e-5)),
                val(p.energy),
                val(p.area_at_energy),
                val(p.remote),
                val(r.pitch(0, 3)),
                val(r.pitch(1, 3)),
                l.kept,
                p.kept,
                a.returned,
                l.recycled,
                p.caught,
                r.bridge_reserve,
                r.bridge_overshoot,
                r.residual()
            );
            for i in 0..2 {
                let m = r.local(i, 3)?;
                let x = r.catches[i];
                let s = *r.log[i].last().unwrap();
                let h = r.post.crossing[i];
                row!(
                    ends,
                    id,
                    n,
                    side(i),
                    val(x.own),
                    val(x.closed),
                    val(x.energy),
                    val(x.area_at_energy),
                    val(x.remote),
                    val(x.echo),
                    val(x.paid),
                    val(x.witness(s)),
                    x.caught,
                    x.held,
                    s.returned,
                    x.recycled,
                    val(h.map(|h| h.fold)),
                    val(h.map(|h| h.there)),
                    val(h.map(|h| h.back)),
                    val(h.map(|h| h.extension)),
                    m.word()?,
                    val(m.stroke),
                    val(m.closure),
                    val(m.travel),
                    val(m.witness)
                );
                let b = r.post.bills[i];
                row!(
                    bills,
                    id,
                    n,
                    side(i),
                    b.emitted,
                    b.upstream,
                    b.exchange,
                    b.downstream,
                    b.absorbed,
                    b.area_in_flight,
                    b.delivered_area,
                    b.residual()
                );
            }
            ledger(&mut balances, id, n, "post", &r.post);
            if let Some(c) = r.separate_clock.as_ref() {
                ledger(&mut balances, id, n, "clock", c);
            }
            if n == 1024
                && matches!(
                    id,
                    "held"
                        | "released"
                        | "empty"
                        | "loop"
                        | "quiet"
                        | "separate"
                        | "early"
                        | "short"
                        | "enough"
                )
            {
                for j in 0..=256 {
                    let a = r.log[0][j * 64];
                    let b = r.log[1][j * 64];
                    row!(
                        film,
                        id,
                        j as f64 / 16.,
                        a.kept,
                        b.other.energy,
                        b.other.travel,
                        a.returned,
                        a.dials.here,
                        b.dials.here
                    );
                }
                for knot in r.post.path.iter().step_by(4) {
                    row!(
                        pressure,
                        id,
                        knot.q,
                        knot.date,
                        knot.extension,
                        knot.heat,
                        knot.stored,
                        knot.clock,
                        knot.report,
                        knot.spring,
                        knot.gain
                    );
                }
            }
        }
    }
    for (key, rows) in [
        ("trials", trials),
        ("ends", ends),
        ("balances", balances),
        ("bills", bills),
        ("film", film),
        ("path", pressure),
    ] {
        save(out, key, &rows)?;
    }
    Ok(())
}

fn transfer(out: &Path) -> Result<()> {
    let mut rows = String::from("n,share,closure,return_l,reused,kept,stroke,travel,residual\n");
    for n in [256, 512, 1024, 2048, 4096] {
        for share in [
            0., 0.001, 0.003, 0.004, 0.00405, 0.00406, 0.00407, 0.00408, 0.0041, 0.0045, 0.005,
            0.01, 0.05, 0.25, 0.5, 1.,
        ] {
            let mut b = named("loop", n)?;
            b.meter.outlet = Return::Shaft(share);
            let r = b.run()?;
            let [a, z] = r.catches;
            row!(
                rows,
                n,
                share,
                val(z.closed),
                r.log[0].last().unwrap().returned,
                a.recycled,
                a.kept,
                val(a.own),
                val(z.remote),
                r.residual()
            );
        }
    }
    save(out, "transfer", &rows)
}

fn legacy(r: &Run, i: usize, m: usize) -> Option<f64> {
    let side = [Side::Left, Side::Right][i];
    Some(r.card(i, m)?.threshold(side, GAIN, [1., 0.][i])?.integrated)
}

fn optics(out: &Path) -> Result<()> {
    let mut rows=String::from("case,n,marks,hand,lag,legacy,echo_gap,arrival_reading,incident,corrected,thin,min_gain,max_gain,samples\n");
    let mut pressure =
        String::from("case,n,marks,hand,speed,linear_fit,z,leverage,mismatch,lag,prediction\n");
    let mut twins = String::from("case,n,hand,values,peak,different,lag,heat_delta\n");
    for n in [256, 512, 1024, 2048] {
        let base = named("glass", n)?.run()?;
        for id in [
            "fixed", "pinned", "split", "shared", "near", "late", "wrong", "released", "early",
            "empty", "loop", "quiet", "glass", "motion", "mask",
        ] {
            let mut b = named(id, n)?;
            b.meter.reflect = 0.5;
            let r = b.run()?;
            let wind = b.drift;
            for i in 0..2 {
                if matches!(id, "mask" | "motion") {
                    let x = base.window(i, 256).ok_or("no reference window")?;
                    let y = r.window(i, 256).ok_or("missing window")?;
                    assert_eq!(x.len(), y.len());
                    let mut peak = 0_f64;
                    let mut count = 0;
                    for (a, b) in x.iter().flatten().zip(y.iter().flatten()) {
                        peak = peak.max((a - b).abs());
                        count += usize::from(format!("{a:.10}") != format!("{b:.10}"));
                    }
                    let heat = |w: &Run| w.heat(512, 1.).unwrap().last().unwrap().heat;
                    row!(
                        twins,
                        id,
                        n,
                        side(i),
                        10 * x.len(),
                        peak,
                        count,
                        val(r.lag()),
                        heat(&r) - heat(&base)
                    );
                }
                for m in [32, 128, 512, 2048, 8192] {
                    let strip = r.strip(i, m);
                    let reading = strip.as_ref().and_then(|s| s.read(i));
                    let thin = strip.as_ref().and_then(|s| s.thin().read(i));
                    let gap = r.catches[i]
                        .remote
                        .zip(r.catches[i].echo)
                        .map(|(far, own)| if i == 0 { far - own } else { own - far });
                    row!(
                        rows,
                        id,
                        n,
                        m,
                        side(i),
                        val(r.lag()),
                        val(legacy(&r, i, m).map(|a| wind - a)),
                        val(gap),
                        val(reading.map(|x| x.apparent)),
                        val(reading.map(|x| x.incident)),
                        val(reading.and_then(|x| x.lag(wind))),
                        val(thin.and_then(|x| x.lag(wind))),
                        val(reading.map(|x| x.min_gain)),
                        val(reading.map(|x| x.max_gain)),
                        strip.as_ref().map_or(0, |s| s.samples.len())
                    );
                    if matches!(
                        id,
                        "glass" | "motion" | "mask" | "shared" | "split" | "fixed"
                    ) {
                        let fit = r
                            .pressure(i, m)
                            .and_then(|v| v.fit(i, b.post.stiffness, b.post.drag));
                        row!(
                            pressure,
                            id,
                            n,
                            m,
                            side(i),
                            wind,
                            val(fit.map(|f| f.drift)),
                            val(fit.map(|f| f.extension)),
                            val(fit.map(|f| f.leverage)),
                            val(fit.map(|f| f.mismatch)),
                            val(r.lag()),
                            val(reading.zip(fit).and_then(|(s, f)| s.lag(f.drift)))
                        );
                    }
                }
            }
        }
    }
    save(out, "optics", &rows)?;
    save(out, "pressure", &pressure)?;
    save(out, "copies", &twins)
}

#[derive(Clone, Copy)]
struct Wind {
    lit: Option<f64>,
    dark: Option<f64>,
    drift: Option<f64>,
}

fn wind(h: &[Sample], kept: f64) -> Wind {
    let c = thermal::calibrate(h, kept).filter(|x| x.fit.accepted());
    let dark = thermal::dark_check(h, kept);
    Wind {
        lit: c.map(|x| x.captured),
        dark,
        drift: c
            .zip(dark)
            .and_then(|(x, d)| ((d / x.captured - 1.).abs() < 0.03).then_some(x.fit.drift)),
    }
}

fn heat_fixture(id: &str, n: usize) -> Result<Bench> {
    let mut b = match id {
        "still" => Bench {
            drift: 0.,
            ..named("fixed", n)?
        },
        "probe" => Bench {
            meter: named("near", n)?.meter,
            ..named("shared", n)?
        },
        _ => named(id, n)?,
    };
    b.meter.reflect = 0.5;
    b.extra = true;
    Ok(b)
}

// Pair each thermal preparation with a physically unconnected lamp.
// The pitch still occurs on the control. Compare both hands before
// the trigger and keep the finite work bound in each run.
fn probe(out: &Path) -> Result<()> {
    let mut rows=String::from("case,n,extra,pitch,kept_at_pitch,left,right,travel_r,kept_l,reserve,verdict,lag,prefix,residual\n");
    for n in [1024, 2048, 4096] {
        for id in ["near", "late", "probe"] {
            let bench = heat_fixture(id, n)?;
            let control = Bench {
                extra: false,
                ..bench
            }
            .run()?;
            let active = bench.run()?;
            let trigger = active.probe.ok_or("missing probe")?;
            assert_eq!(Some(trigger), control.pitch(0, 3));
            assert_eq!(control.origins, active.origins);
            let last = (trigger * n as f64).floor() as usize;
            for i in 0..2 {
                assert_eq!(control.log[i][..=last], active.log[i][..=last]);
            }
            for r in [&control, &active] {
                let [l, p] = r.catches;
                row!(
                    rows,
                    id,
                    n,
                    r.bench.extra,
                    val(Some(trigger)),
                    r.at(0, trigger).unwrap().kept,
                    val(l.own),
                    val(p.own),
                    val(p.remote),
                    l.kept,
                    r.bridge_reserve,
                    answer(r.stroke(0, 1e-5)),
                    val(r.lag()),
                    last + 1,
                    r.residual()
                );
            }
        }
    }
    save(out, "probe", &rows)
}

fn thermometry(out: &Path) -> Result<()> {
    let mut rows=String::from("case,n,marks,true_drift,capture,nominal,lit,dark,drift,thin_drift,wind,lag,clock_lag,local_lag,thin_lag,order\n");
    for n in [1024, 2048, 4096] {
        for id in [
            "still", "near", "late", "wrong", "shared", "split", "glass", "motion", "mask", "probe",
        ] {
            let b = heat_fixture(id, n)?;
            let r = b.run()?;
            let kept = b.meter.kept();
            for m in [2048, 4096, 8192] {
                let strip = r.strip(0, m);
                let incident = strip.as_ref().and_then(|s| s.read(0));
                let half = strip.as_ref().and_then(|s| s.thin().read(0));
                let prior = legacy(&r, 0, m);
                for capture in [1., 0.9] {
                    let h = r.heat(m, capture).ok_or("incomplete heat strip")?;
                    let thin = h.iter().skip(1).step_by(2).copied().collect::<Vec<_>>();
                    let nominal = thermal::infer(&h, kept).map(|f| f.drift);
                    let w = wind(&h, kept);
                    let thin_drift = wind(&thin, kept).drift;
                    let new = incident.zip(w.drift).and_then(|(s, u)| s.lag(u));
                    let again = half.zip(thin_drift).and_then(|(s, u)| s.lag(u));
                    row!(
                        rows,
                        id,
                        n,
                        m,
                        b.drift,
                        capture,
                        val(nominal),
                        val(w.lit),
                        val(w.dark),
                        val(w.drift),
                        val(thin_drift),
                        stable(w.drift, thin_drift),
                        val(r.lag()),
                        val(prior.zip(w.drift).map(|(v, u)| u - v)),
                        val(new),
                        val(again),
                        stable(new, again)
                    );
                }
            }
        }
    }
    save(out, "heat", &rows)
}

fn aperture(out: &Path) -> Result<()> {
    use aether_reed::aperture::{supply, Aperture, Spot, FREQUENCIES};
    let mut screen=String::from("spot,gap,bands,n,angles,f,energy,dump,write,read,heat,stored,tail,residual,front,mean,peak_deg,asymmetry,power,erased\n");
    let mut pupils =
        String::from("spot,gap,y,delay,input,output,h_re,h_im,a_re,a_im,b_re,b_im,c_re,c_im\n");
    let mut measure = |a: Aperture, energy: f64, angles: usize, keep: bool| -> Result<()> {
        let name = format!("{:?}", a.spot);
        let s = a.project(energy)?;
        let front = s.openings.iter().map(|w| w.delay).fold(0., f64::max);
        for (i, f) in FREQUENCIES.iter().enumerate() {
            let d = s.direction(i, angles, false).ok_or("missing direction")?;
            let e = s
                .direction(i, angles, true)
                .ok_or("missing phase control")?;
            row!(
                screen,
                name,
                a.gap,
                a.strips,
                a.steps,
                angles,
                f,
                energy,
                s.dump,
                s.write,
                s.read,
                s.heat,
                s.stored,
                s.tail,
                s.residual,
                front,
                d.mean_sine,
                val(d.peak_angle.map(f64::to_degrees)),
                d.asymmetry,
                d.intensity,
                e.mean_sine
            );
        }
        if keep {
            for w in s.openings {
                let [h, x, y, z] = w.field;
                row!(
                    pupils, name, a.gap, w.y, w.delay, w.input, w.output, h.0, h.1, x.0, x.1, y.0,
                    y.1, z.0, z.1
                );
            }
        }
        Ok(())
    };
    let e = supply(1024)?;
    let main = Aperture {
        spot: Spot::Right,
        gap: 1.,
        steps: 256,
        strips: 65,
    };
    for spot in [
        Spot::Left,
        Spot::Right,
        Spot::Center,
        Spot::Clamp,
        Spot::Dump,
    ] {
        for gap in [0., 0.125, 0.25, 0.5, 1., 2., 4., 8., 16.] {
            let keep = [0., 0.5, 1., 4., 16.].contains(&gap);
            measure(Aperture { spot, gap, ..main }, e, 720, keep)?;
        }
    }
    for steps in [64, 128, 512, 1024] {
        measure(Aperture { steps, ..main }, e, 720, false)?;
    }
    for strips in [17, 33, 129] {
        measure(Aperture { strips, ..main }, e, 720, false)?;
    }
    for angles in [180, 360, 1440] {
        measure(main, e, angles, false)?;
    }
    save(out, "screen", &screen)?;
    save(out, "openings", &pupils)
}
fn main() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    let usage = "reed_measure bench|transfer|optics|heat|probe|processes|aperture OUTPUT_DIRECTORY";
    let [group, path] = args.as_slice() else {
        return Err(usage.into());
    };
    let out = Path::new(path);
    match group.as_str() {
        "aperture" => aperture(out),
        "bench" => benchmark(out),
        "transfer" => transfer(out),
        "optics" => optics(out),
        "heat" => thermometry(out),
        "probe" => probe(out),
        "processes" => processes::run(out),
        _ => Err(usage.into()),
    }
}
