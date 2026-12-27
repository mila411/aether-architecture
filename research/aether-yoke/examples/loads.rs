use super::{save, t, Path, Result};
use aether_yoke::{
    joint::{power, Bearing},
    order::{self, Source, Trial, PROGRAMS},
};
use std::{
    f64::consts::{FRAC_PI_2, FRAC_PI_4, FRAC_PI_8},
    fmt::Write,
};

fn table(header: &str) -> String {
    format!("{header},n,in_l,in_r,out_l,out_r,angle,slider,spin,line,flight,received,position,caught,waste,paid_at,dark_spin,dark_light,dark_line,error\n")
}
fn row(out: &mut String, label: &str, n: usize, r: &Trial) -> Result<()> {
    let p = r.last;
    let y = p.delivered;
    let d = r.when_dark;
    write!(out, "{label},{n}")?;
    for x in [
        p.incident[0],
        p.incident[1],
        p.outgoing[0],
        p.outgoing[1],
        p.angle,
        p.slider,
        p.kinetic,
        p.emitted,
        p.in_flight,
        y.energy,
        y.position,
        y.held(),
        y.waste(),
    ] {
        write!(out, ",{x:.13}")?;
    }
    let tail = p.outgoing[0] + p.outgoing[1] - d.outgoing[0] - d.outgoing[1];
    writeln!(
        out,
        ",{},{:.13},{tail:.13},{:.13},{:.6e}",
        t(r.paid_at),
        d.kinetic,
        p.emitted - d.emitted,
        r.peak_error
    )?;
    Ok(())
}

pub fn run(out: &Path) -> Result<()> {
    let mut orders = table("program");
    let mut shifts = table("lag");
    let mut arms = table("lag,opposed");
    let mut turn = table("fraction_pi");
    let mut film = String::from(
        "program,t,left,right,slider,angle,speed,spin,line,flight,velocity,received,position\n",
    );
    for n in [64, 256, 1024, 2048] {
        for key in PROGRAMS {
            let r = order::run(Source::Named(key), n, |_, _| {})?;
            row(&mut orders, key, n, &r)?;
            if n == 1024 {
                for p in r.points {
                    let a = p.at;
                    write!(film, "{key},{},{},{}", p.end, p.drive[0], p.drive[1])?;
                    for x in [
                        a.slider,
                        a.angle,
                        a.speed,
                        a.kinetic,
                        a.emitted,
                        a.in_flight,
                        p.velocity,
                        a.delivered.energy,
                        a.delivered.position,
                    ] {
                        write!(film, ",{x:.10}")?;
                    }
                    film.push('\n');
                }
            }
        }
        for k in -16..=16 {
            let lag = k as f64 / 16.;
            let r = order::run(Source::Lag(lag), n, |_, _| {})?;
            row(&mut shifts, &lag.to_string(), n, &r)?;
            for opposed in [false, true] {
                let r = order::run(Source::Arms { lag, opposed }, n, |_, _| {})?;
                row(&mut arms, &format!("{lag},{opposed}"), n, &r)?;
            }
            let r = order::run(Source::Angle(lag * FRAC_PI_2), n, |_, _| {})?;
            row(&mut turn, &(lag * 0.5).to_string(), n, &r)?;
        }
    }
    let mut clamp =
        String::from("angle,side,returned,through,expected_return,expected_through,residual\n");
    for theta in [0., FRAC_PI_8 / 2., FRAC_PI_8, FRAC_PI_4, FRAC_PI_2] {
        for i in 0..2 {
            let mut j = Bearing::Locked(theta).start()?;
            let mut a = [[0.; 3]; 2];
            a[i][0] = 1.;
            let r = j.scatter(a, 0.0625)?;
            writeln!(
                clamp,
                "{theta:.11},{},{:.13},{:.13},{:.13},{:.13},{:.6e}",
                super::side(i),
                power(r.out[i]),
                power(r.out[1 - i]),
                (2. * theta).cos().powi(2),
                (2. * theta).sin().powi(2),
                r.residual
            )?;
        }
    }
    for (k, v) in [
        ("orders", orders),
        ("lags", shifts),
        ("arms", arms),
        ("turn", turn),
        ("motion", film),
        ("clamp", clamp),
    ] {
        save(out, k, v)?;
    }
    Ok(())
}
