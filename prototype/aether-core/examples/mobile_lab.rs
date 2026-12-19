//! A single freely moving body, with no transport, route or reader.
//! Directional emission, absorption and purely mechanical slip controls.
#[allow(dead_code)]
#[path = "thermal/anneal.rs"]
mod anneal;
#[allow(dead_code)]
#[path = "thermal/medium.rs"]
mod medium;
#[path = "thermal/mobile.rs"]
mod mobile;
#[allow(dead_code)]
#[path = "thermal/phase.rs"]
mod phase;
#[allow(dead_code)]
#[path = "thermal/plastic.rs"]
mod plastic;

use mobile::Medium;
use plastic::Result;
use std::io::{self, Write};
const HELP: &str = "mobile_lab [--drive left|right|both|dark|flash] [--tilt X] [--speed V] \
[--impulse J] [--work W] [--duration T]";
const HEAD:&str="time,x,y,vx,vy,px,py,host_px,host_py,abs_x,abs_y,emit_x,emit_y,drag_x,drag_y,kinetic,loss,absorbed,slip,stored,released,host_heat,optical,host_mechanical,correction,bath,work,error,px_error,py_error,angular_error,left_dose,right_dose";

struct Trial {
    m: Medium,
    drive: String,
    tilt: f64,
    speed: f64,
    j: f64,
    work: f64,
    duration: f64,
}
impl Trial {
    fn parse(mut args: impl Iterator<Item = String>) -> Result<Self> {
        let mut settings = Vec::new();
        let mut drive = String::from("left");
        let (mut tilt, mut speed, mut j, mut work, mut duration) = (0.8, 0., 0.8, 0.12, 32.);
        while let Some(flag) = args.next() {
            let mut num = || -> Result<f64> {
                let v: f64 = args.next().ok_or(HELP)?.parse()?;
                if !v.is_finite() {
                    return Err(HELP.into());
                }
                Ok(v)
            };
            match flag.as_str() {
                "--drive" => drive = args.next().ok_or(HELP)?,
                "--tilt" => tilt = num()?,
                "--speed" => speed = num()?,
                "--impulse" => j = num()?,
                "--work" => work = num()?,
                "--duration" => duration = num()?,
                _ => settings.push(flag),
            }
        }
        if !matches!(drive.as_str(), "left" | "right" | "both" | "dark" | "flash")
            || j == 0.
            || work <= 0.
            || !(0.8..=128.).contains(&duration)
        {
            return Err(HELP.into());
        }
        let m = Medium::parse(settings.into_iter())?;
        Ok(Self {
            m,
            drive,
            tilt,
            speed,
            j,
            work,
            duration,
        })
    }
    fn run(&self, out: &mut impl Write) -> Result<()> {
        let t = self.m.setup();
        let s = t.scale as f64;
        let area = s * s;
        let end = t.ticks(self.duration)?;
        let mut sheet = self.m.sheet::<1>()?;
        let id = sheet.spawn_mobile(self.m.law, [12. * s, 7. * s], [self.speed, 0.])?;
        let zero = sheet.balance();
        let mut input = zero.energy() / area;
        match self.drive.as_str() {
            "dark" => {}
            "flash" => input += sheet.flash_mobile(id, [self.j * area], [self.tilt, 0.])? / area,
            _ => {
                let beam = |x: f64| {
                    if (0.0..6.).contains(&x) {
                        (std::f64::consts::PI * x / 6.).sin().powi(2)
                    } else {
                        0.
                    }
                };
                sheet.kick_with_work(0, self.work * area, |[x, y]| {
                    let (x, y) = (x as f64 / s, y as f64 / s);
                    let a = match self.drive.as_str() {
                        "left" => beam(x),
                        "right" => beam(24. - x),
                        _ => beam(x) + beam(24. - x),
                    };
                    a * (-0.5 * ((y - 7.) / 2.).powi(2)).exp()
                })?;
                input += self.work;
            }
        }
        let mut dose = [0.; 2];
        let mut prev = [0.; 2];
        writeln!(out, "{HEAD}")?;
        for k in 0..=end {
            if k > 0 {
                sheet.advance()?;
            }
            for (i, x) in [7., 17.].into_iter().enumerate() {
                let r = sheet
                    .at([x * s, 7. * s])
                    .ok_or("point outside sheet")?
                    .light_rate[0];
                if k > 0 {
                    dose[i] += 0.5 * t.dt * (prev[i] + r * r);
                }
                prev[i] = r * r;
            }
            if k % t.ticks(0.8)? != 0 && k != end {
                continue;
            }
            let a = sheet.balance();
            let b = sheet.mobile(id).ok_or("missing body")?;
            let [px, py] = b.momentum();
            let [x, y] = b.position;
            let [vx, vy] = b.velocity;
            write!(out, "{}", k as f64 * t.dt)?;
            for v in [
                x / s,
                y / s,
                vx,
                vy,
                px / area,
                py / area,
                (a.momentum[0] - px) / area,
                (a.momentum[1] - py) / area,
                b.absorption_impulse[0] / area,
                b.absorption_impulse[1] / area,
                b.emission_impulse[0] / area,
                b.emission_impulse[1] / area,
                b.drag_impulse[0] / area,
                b.drag_impulse[1] / area,
                b.kinetic() / area,
                b.light_loss / area,
                b.absorbed / area,
                b.drag_heat / area,
                b.thermal.energy / area,
                b.released / area,
                (a.thermal - a.body_thermal) / area,
                a.optical / area,
                (a.strain + a.kinetic - b.kinetic()) / area,
                (a.thermoelastic + a.phase_entropy) / area,
                a.exchange.net() / area,
                input,
                a.accounted_energy() / area - input,
                (a.momentum[0] - zero.momentum[0]) / area,
                (a.momentum[1] - zero.momentum[1]) / area,
                (a.angular_momentum - zero.angular_momentum) / (area * s),
                dose[0],
                dose[1],
            ] {
                write!(out, ",{v}")?;
            }
            writeln!(out)?;
        }
        Ok(())
    }
}
fn main() -> Result<()> {
    if std::env::args().any(|a| a == "--help") {
        println!("{HELP} {}", mobile::OPTIONS);
        return Ok(());
    }
    let mut out = io::BufWriter::new(io::stdout().lock());
    Trial::parse(std::env::args().skip(1))?.run(&mut out)?;
    Ok(out.flush()?)
}
