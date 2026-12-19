//! An independent, finite-wave test. A central body and two free transponders
//! exchange pulses in ElasticSheet. No ray timers or scheduled reflections.
//! Two successive returns from Y are the ticks of a local light clock.

use aether_optics::{
    observer::{Bench, Ruler},
    Dissipation, ElasticSheet, Material, MobileBody, MobileId, Wind,
};
use std::io::{self, Write};

type Result<T> = std::result::Result<T, &'static str>;
const N: usize = 7;
type Sheet = ElasticSheet<N>;
const LENGTH: f64 = 7.;

#[derive(Clone, Copy)]
struct Setup {
    drift: [f64; 2],
    boost: [f64; 2],
    relaxed: bool,
    scale: usize,
    dt: f64,
    sensitivity: f64,
    radius: f64,
    drive: f64,
    shift: f64,
    margin: usize,
}

const BASE: Setup = Setup {
    drift: [0.5, 0.],
    boost: [0.; 2],
    relaxed: false,
    scale: 1,
    dt: 0.12,
    sensitivity: 0.004,
    radius: 1.8,
    drive: 0.01,
    shift: 0.,
    margin: 0,
};

/// These are the only registers at the central body. It knows the two
/// receiving ports and counts X returns on each Y tick and vice versa.
#[derive(Default, Debug, PartialEq, Eq)]
struct Local {
    seen: [usize; 2],
    at_tick: [usize; 2],
    at_x: [usize; 2],
}

impl Local {
    fn receive(&mut self, [x, y]: [bool; 2]) {
        if x {
            self.at_x[self.seen[0]] = self.seen[1] + usize::from(y);
            self.seen[0] += 1;
        }
        if y {
            self.at_tick[self.seen[1]] = self.seen[0];
            self.seen[1] += 1;
        }
    }
}

struct Audit {
    local: Local,
    echoes: [[f64; 2]; 2],
    heat: f64,
    work: f64,
    separation_change: f64,
    energy_error: f64,
    momentum_error: f64,
}

fn run(cfg: Setup) -> Result<Audit> {
    let u = cfg.scale as f64;
    let medium = Material::REFERENCE;
    let ruler = if cfg.relaxed {
        Bench::new(medium, Wind::STILL, cfg.drift, 0., LENGTH)?
            .relax(medium)?
            .ruler
    } else {
        Ruler::RIGID
    };
    // The supports are released at emission. After this, the three bodies
    // coast, exchange momentum with the sheet and can change separation.
    let size = cfg
        .drift
        .map(|v| ((32. + (v.abs() * 48.).ceil()) as usize + 2 * cfg.margin) * cfg.scale + 1);
    let origin = cfg
        .drift
        .map(|v| (12. + cfg.margin as f64 + (-v * 48.).max(0.).ceil()) * u + cfg.shift);
    let mut sheet = Sheet::uniform(size[0], size[1], medium, cfg.dt)?
        .with_dissipation(Dissipation::default())?;
    let body = MobileBody {
        mass: u * u,
        radius: cfg.radius * u,
        absorption: 2. * u,
        capacity: u * u,
        drag: 0.,
        conductance: 0.04 * u,
    };
    let mut place = |point| {
        let [x, y] = ruler.mark(point);
        let pos = [origin[0] + u * x, origin[1] + u * y];
        sheet.spawn_mobile(body, pos, cfg.drift)
    };
    let eye = place([0., 0.])?;
    let marks = [place([LENGTH, 0.])?, place([0., LENGTH])?];
    sheet.boost(Wind::new(cfg.boost[0], cfg.boost[1])?)?;
    let distances = |s: &Sheet| {
        let [x, y] = s.mobile(eye).unwrap().position;
        marks.map(|id| {
            let [a, b] = s.mobile(id).unwrap().position;
            (x - a).hypot(y - b) / u
        })
    };
    let before = distances(&sheet);
    let initial = sheet.balance();
    let flash = |s: &mut Sheet, id: MobileId, mode: usize| {
        let mut pulse = [0.; N];
        pulse[mode] = cfg.drive * u * u;
        s.flash_mobile(id, pulse, [0.; 2])
    };
    let mut work = flash(&mut sheet, eye, 0)?;
    let mut local = Local::default();
    let mut echoes = [[0.; 2]; 2];
    let mut replied = [0; 2];
    // This is an external abort limit. No reading is produced on timeout.
    for _ in 0..(48. * u / cfg.dt).ceil() as usize {
        sheet.advance()?;
        let signal = |id| sheet.mobile_rates(id).ok_or("body left the sheet");
        let seen = signal(eye)?;
        let remote = [signal(marks[0])?, signal(marks[1])?];
        let fired = |v: f64| v.abs() >= cfg.sensitivity * cfg.drive;
        // Send one common pulse (mode 0). Each path uses fresh modes
        // for the replies (1,2), second launches (3,4) and replies (5,6).
        // Sample all three apertures before applying any new drives.
        let mut hits = [false; 2];
        for i in 0..2 {
            let lap = replied[i];
            let listen = if lap == 0 { 0 } else { 3 + i };
            if lap < 2 && fired(remote[i][listen]) {
                work += flash(&mut sheet, marks[i], 1 + i + 4 * lap)?;
                replied[i] += 1;
            }
            let lap = local.seen[i];
            if lap < 2 && fired(seen[1 + i + 4 * lap]) {
                hits[i] = true;
                echoes[i][lap] = sheet.tick() as f64 * cfg.dt / u;
                if lap == 0 {
                    work += flash(&mut sheet, eye, 3 + i)?;
                }
            }
        }
        if hits != [false, false] {
            local.receive(hits);
        }
        if local.seen == [2, 2] {
            let end = sheet.balance();
            let after = distances(&sheet);
            let separation_change = (after[0] - before[0])
                .abs()
                .max((after[1] - before[1]).abs());
            let [px, py] = initial.momentum;
            return Ok(Audit {
                local,
                echoes,
                heat: sheet.mobile(eye).unwrap().absorbed / (u * u),
                work: work / (u * u),
                separation_change,
                energy_error: (end.energy() - initial.energy() - work) / (u * u),
                momentum_error: (end.momentum[0] - px).hypot(end.momentum[1] - py) / (u * u),
            });
        }
    }
    Err("incomplete echo sequence")
}

fn write_row(out: &mut impl Write, name: &str, cfg: Setup) -> io::Result<()> {
    let r = run(cfg).map_err(|e| io::Error::other(format!("{name}: {e}")))?;
    let [[a, b], [c, d]] = r.echoes;
    let [first, second] = r.local.at_tick;
    let [on_x1, on_x2] = r.local.at_x;
    writeln!(
        out,
        concat!(
            "{},{},{},{},{},{},{},{},{},{},{},{},{},",
            "{},{},{},{},{:.6},{:.6},{:.6},{:.6},",
            "{:.8e},{:.8e},{:.8e},{:.8e},{:.8e}"
        ),
        name,
        cfg.drift[0],
        cfg.drift[1],
        cfg.boost[0],
        cfg.boost[1],
        cfg.relaxed,
        cfg.scale,
        cfg.dt,
        cfg.sensitivity,
        cfg.radius,
        cfg.drive,
        cfg.shift,
        cfg.margin,
        first,
        second,
        on_x1,
        on_x2,
        a,
        b,
        c,
        d,
        r.heat,
        r.separation_change,
        r.work,
        r.energy_error,
        r.momentum_error
    )
}

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    writeln!(
        out,
        concat!(
            "case,vx,vy,boost_x,boost_y,relaxed,cells,dt,threshold,radius,impulse,shift,margin,",
            "x_at_tick_1,x_at_tick_2,y_at_x_1,y_at_x_2,x1,x2,y1,y2,",
            "eye_absorbed,end_gap_change,work,energy_error,momentum_error"
        )
    )?;
    let rest = Setup {
        drift: [0.; 2],
        ..BASE
    };
    let reverse = Setup {
        drift: [-0.5, 0.],
        ..BASE
    };
    let prepared = Setup {
        relaxed: true,
        ..BASE
    };
    let back = Setup {
        relaxed: true,
        ..reverse
    };
    let carry = [0.3, -0.1];
    let across = Setup {
        drift: [0., 0.5],
        ..BASE
    };
    let quick = [("rest", rest), ("forward", BASE), ("prepared", prepared)];
    let mesh = |s| Setup { scale: 2, ..s };
    let half_step = |s| Setup { dt: 0.06, ..s };
    let faint = |s| Setup {
        sensitivity: 0.002,
        ..s
    };
    let offset = |s| Setup { shift: 0.375, ..s };
    let width = |radius| Setup { radius, ..prepared };
    let boost = |s| Setup { boost: carry, ..s };
    let fine = |s| Setup { scale: 3, ..s };
    let finer = |s| Setup { scale: 4, ..s };
    let controls = [
        ("rest", rest),
        ("forward", BASE),
        ("reverse", reverse),
        ("across", across),
        ("carry", boost(rest)),
        ("boost", boost(BASE)),
        ("prepared", prepared),
        ("back_prepared", back),
        ("forward_step", half_step(BASE)),
        ("prepared_step", half_step(prepared)),
        ("forward_faint", faint(BASE)),
        ("prepared_faint", faint(prepared)),
        ("prepared_shift", offset(prepared)),
        (
            "prepared_margin",
            Setup {
                margin: 6,
                ..prepared
            },
        ),
        (
            "prepared_weak",
            Setup {
                drive: 0.001,
                ..prepared
            },
        ),
        ("rest_mesh", mesh(rest)),
        ("forward_mesh", mesh(BASE)),
        ("reverse_mesh", mesh(reverse)),
        ("prepared_mesh", mesh(prepared)),
        ("back_prepared_mesh", mesh(back)),
        ("prepared_mesh_faint", mesh(faint(prepared))),
        ("prepared_mesh_shift", mesh(offset(prepared))),
        ("prepared_mesh_narrow", mesh(width(1.2))),
        ("prepared_mesh_wide", mesh(width(2.4))),
        ("prepared_fine", fine(prepared)),
        ("prepared_fine_faint", fine(faint(prepared))),
    ];
    let refinement = [
        ("prepared_finer", finer(prepared)),
        ("prepared_finer_faint", finer(faint(prepared))),
        ("prepared_fine_narrow", fine(width(1.2))),
        ("prepared_fine_wide", fine(width(2.4))),
    ];
    let options: Vec<_> = std::env::args().skip(1).collect();
    let trials = match options.as_slice() {
        [] => &quick[..],
        [flag] if flag == "--controls" => &controls[..],
        [flag] if flag == "--fine" => &refinement[..],
        _ => return Err(io::Error::other("observer_sheet [--controls | --fine]")),
    };
    for &(name, cfg) in trials {
        write_row(&mut out, name, cfg)?;
    }
    out.flush()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn comparing_the_same_two_returns_in_the_point_and_sheet_experiments() -> Result<()> {
        let light = Material::REFERENCE;
        let lab = Bench::new(light, Wind::STILL, BASE.drift, 0., LENGTH)?;
        // The reference clock has half the length of the Y arm.
        let x_on_y = |shape| -> Result<[u16; 2]> {
            let run = lab.light(shape)?;
            Ok([run.expose(2)?.returns[0], run.expose(4)?.returns[0]])
        };
        assert_eq!(x_on_y(Ruler::RIGID)?, [0, 1]);
        assert_eq!(x_on_y(lab.relax(light)?.ruler)?, [1, 2]);
        let sheet = run(Setup {
            relaxed: true,
            ..BASE
        })?;
        assert_eq!(sheet.local.at_tick, [0, 1]);
        assert_eq!(sheet.local.at_x, [1, 2]);
        assert!(sheet.heat > 0. && sheet.separation_change > 0.);
        assert!(sheet.energy_error.abs() < 0.003 * sheet.work);
        assert!(sheet.momentum_error < 1e-10);
        Ok(())
    }

    #[test]
    fn only_port_order_and_coincidence_are_retained() {
        let mut eye = Local::default();
        eye.receive([true, true]);
        eye.receive([false, true]);
        eye.receive([true, false]);
        assert_eq!(eye.at_tick, [1, 1]);
        assert_eq!(eye.at_x, [1, 2]);
    }
}
