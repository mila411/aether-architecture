//! A separate laboratory check in an initially quiet gap. The same field
//! equations with and without a second, never actuated concentration.
use super::medium::{distance2, release, Field, Mesh, Point, Release};
use super::Result;
use aether_optics::matter::Site;

fn prepare(m: Mesh, d: f64, body: bool) -> Result<Field> {
    let mut f = Field::from_fn(m, |r| {
        let a = distance2(r, [0., -0.5 * d, 0.]);
        let b = distance2(r, [0., 0.5 * d, 0.]);
        let radius = if body { a.min(b) } else { a }.sqrt();
        let t = ((1.5 - radius) / 0.85).clamp(0., 1.);
        let q = 0.9 * t * t * (3. - 2. * t);
        let freq = (1. + m.law.binding * q * q * (3. * q * q - 4.)).sqrt();
        Site {
            q: [q, 0., 0.],
            p: [0., freq * q, 0.],
            ..Site::default()
        }
    })?;
    for _ in 0..2 * m.ticks {
        f.step(m.dt())?;
    }
    Ok(f)
}

#[derive(Default)]
struct Gate {
    incident: f64,
    returned: f64,
    first: Option<f64>,
    echo: Option<f64>,
    toward: f64,
    away: f64,
    internal: f64,
}

impl Gate {
    // The control shares the same source. Subtract the *signed fields*
    // before measuring flux. The result is not the difference of energies.
    fn record(&mut self, m: Mesh, row: usize, t: f64, lit: &Field, empty: &Field) {
        let a = lit.sites();
        let b = empty.sites();
        let n = m.n;
        let mut input = 0.;
        let mut back = 0.;
        let mut pulse = 0_f64;
        let mut echo = 0_f64;
        for i in row * n..(row + 1) * n {
            let scale = m.law.light_speed.powi(2) / (2. * m.h());
            let u = |s: Site| s.w - m.law.coupling * s.q[2] * (s.q[0].powi(2) + s.q[1].powi(2));
            let grad = |v: &[Site]| scale * (u(v[i + n]) - u(v[i - n]));
            let delta = a[i].rate - b[i].rate;
            input -= b[i].rate * grad(b);
            back -= delta * (grad(a) - grad(b));
            for k in [i - n, i, i + n] {
                self.internal = self
                    .internal
                    .max(a[k].amplitude2().sqrt())
                    .max(b[k].amplitude2().sqrt());
            }
            pulse = pulse.max(b[i].rate.abs());
            echo = echo.max(delta.abs());
        }
        if pulse >= 1e-7 {
            self.first.get_or_insert(t);
        }
        if echo >= 1e-7 {
            self.echo.get_or_insert(t);
        }
        let weight = m.h() * m.dt();
        self.incident += weight * input;
        self.returned -= weight * back;
        self.toward += weight * (-back).max(0.);
        self.away += weight * back.max(0.);
    }
}

fn time(x: Option<f64>) -> String {
    x.map_or(String::new(), |x| format!("{x:.9}"))
}

// The extended case is invariant along X. A dark, almost uniform
// rotating sheet first develops two bands. Compare it with a sheet
// prepared with the same source seed alone.
fn layers(m: Mesh, d: f64, body: bool) -> Result<Field> {
    let a = 0.55;
    let omega = (1. + m.law.binding * a * a * (3. * a * a - 4.)).sqrt();
    let bump = |x: f64| (-(x / (2.5 * m.law.bond_speed)).powi(2)).exp();
    let mut v = Field::from_fn(m, |[_, y, _]| {
        let local = bump(y + 0.5 * d) + if body { bump(y - 0.5 * d) } else { 0. };
        Site {
            q: [a, 0., 0.],
            p: [0., a * omega * (1. + 0.01 * local), 0.],
            ..Site::default()
        }
    })?;
    for _ in 0..super::medium::BIRTH * m.ticks {
        v.step(m.dt())?;
    }
    Ok(v)
}

fn pair(m: Mesh, d: usize, amp: f64, layer: bool) -> Result {
    let target = [0., 0.5 * d as f64, 0.];
    let origin: Point = [0., -target[1], 0.];
    let initial = if layer { layers } else { prepare };
    let mut lit = initial(m, d as f64, true)?;
    let mut empty = initial(m, d as f64, false)?;
    let spin = lit.read(target)?.spin;
    let before = lit.balance();
    for v in [&mut lit, &mut empty] {
        let action = Release {
            centre: origin,
            radius: 0.94,
            angle: amp,
        };
        if layer {
            v.kick(|[_, y, _], s| action.impulse([0., y, 0.], s))?;
        } else {
            release(v, &[action])?;
        }
    }
    let launch = lit.balance();
    if launch.light != 0. {
        return Err("optical injection");
    }
    let mut gates: [Gate; 3] = Default::default();
    let centre = m.n / 2;
    let offset = (1. / m.h()).round() as usize;
    let rows = [centre - offset, centre, centre + offset];
    let mut target_peak = 0_f64;
    let mut seen = None;
    let mut source_echo = None;
    let mut source_peak = 0_f64;
    for step in 1..=(2 * d + 3) * m.ticks {
        let t = step as f64 * m.dt();
        lit.step(m.dt())?;
        empty.step(m.dt())?;
        for (gate, &row) in gates.iter_mut().zip(&rows) {
            gate.record(m, row, t, &lit, &empty);
        }
        let tip = lit.read(target)?.q[2].abs();
        let change = (lit.read(origin)?.q[2] - empty.read(origin)?.q[2]).abs();
        target_peak = target_peak.max(tip);
        source_peak = source_peak.max(change);
        if tip >= 1e-7 {
            seen.get_or_insert(t);
        }
        if change >= 1e-7 {
            source_echo.get_or_insert(t);
        }
    }
    let end = lit.balance();
    for (g, row) in gates.iter().zip(rows) {
        println!(concat!("{},{},{},{},{},{},{},{},{},{},{},{},",
            "{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e}"),
            m.n,m.ticks,m.width,m.law.bond_speed,m.law.coupling,d,amp,(row as f64-centre as f64)*m.h(),
            time(g.first),time(seen),time(g.echo),time(source_echo),
            g.incident,g.returned,g.toward,g.away,g.internal,target_peak,source_peak,spin,launch.energy-before.energy,
            (end.energy-launch.energy)/launch.energy,(end.spin-launch.spin)/launch.spin);
    }
    Ok(())
}

pub fn run(trial: &str) -> Result {
    println!(concat!(
        "n,ticks,width,b,g,distance,tilt,y,first,target_tip,echo,source_tip,incident,returned,",
        "toward,away,gap_q,peak_target,peak_source,target_spin,work,energy_error,spin_error"
    ));
    let setup = |n, ticks| {
        let mut m = Mesh::sheet(n, ticks);
        m.law.bond_speed = 0.08;
        m
    };
    if trial.starts_with("band") {
        let mesh = |n, ticks| {
            let mut m = Mesh::sheet(n, ticks);
            m.width = 72.;
            m.law.bond_speed = 0.15;
            m
        };
        if trial == "band-check" {
            return pair(mesh(181, 9), 16, 0.12, true);
        }
        let m = mesh(361, 16);
        for d in [14, 16, 18] {
            pair(m, d, 0.12, true)?;
        }
        pair(mesh(481, 22), 16, 0.12, true)?;
        let mut free = m;
        free.law.coupling = 0.;
        return pair(free, 16, 0.12, true);
    }
    if trial == "echo-check" {
        return pair(setup(129, 8), 12, 0.12, false);
    }
    let m = setup(321, 20);
    for d in [10, 12, 14] {
        pair(m, d, 0.12, false)?;
    }
    pair(setup(241, 16), 12, 0.12, false)?;
    pair(setup(481, 32), 12, 0.12, false)?;
    pair(setup(321, 40), 12, 0.12, false)?;
    pair(m, 12, 0.06, false)?;
    pair(m, 12, 0., false)?;
    let mut free = m;
    free.law.coupling = 0.;
    pair(free, 12, 0.12, false)
}

/// Stokes's reversal thought experiment as a laboratory intervention.
/// Compare to the actual outgoing wave at age 6, then to the immediate
/// post-release state. No second operation at the source or the target.
pub fn reverse() -> Result {
    println!("n,ticks,turn,light_peak,light_error,rate_error,residual_light,axial_error,internal_error,energy_jump");
    for (n, ticks) in [(121, 8), (161, 12)] {
        let mut m = Mesh::sheet(n, ticks);
        m.law.bond_speed = 0.08;
        let source = [0., -6., 0.];
        let mut initial = prepare(m, 12., true)?;
        release(
            &mut initial,
            &[Release {
                centre: source,
                radius: 0.94,
                angle: 0.12,
            }],
        )?;
        let advance = |v: &mut Field, duration| -> Result {
            for _ in 0..ticks * duration {
                v.step(m.dt())?;
            }
            Ok(())
        };
        let mut outgoing = initial.clone();
        advance(&mut outgoing, 6)?;
        let mut late = outgoing.clone();
        advance(&mut late, 16)?;
        let peak = outgoing
            .sites()
            .iter()
            .map(|s| s.w.abs())
            .fold(0., f64::max);
        for turn in ["none", "light", "axial", "all"] {
            let mut back = late.copy_with(m, |_, mut s| {
                if turn != "none" {
                    s.rate = -s.rate;
                }
                if turn == "all" {
                    s.p = s.p.map(|v| -v);
                } else if turn == "axial" {
                    s.p[2] = -s.p[2];
                }
                s
            })?;
            let jump = back.balance().energy - late.balance().energy;
            advance(&mut back, 16)?;
            let mut w = 0_f64;
            let mut rate = 0_f64;
            for (x, y) in back.sites().iter().zip(outgoing.sites()) {
                w = w.max((x.w - y.w).abs());
                rate = rate.max((x.rate + y.rate).abs());
            }
            advance(&mut back, 6)?;
            let mut residual = 0_f64;
            let mut axial = 0_f64;
            let mut internal = 0_f64;
            for (x, y) in back.sites().iter().zip(initial.sites()) {
                residual = residual.max(x.w.abs()).max(x.rate.abs());
                axial = axial.max((x.p[2] + y.p[2]).abs());
                for k in 0..3 {
                    internal = internal
                        .max((x.q[k] - y.q[k]).abs())
                        .max((x.p[k] + y.p[k]).abs());
                }
            }
            println!("{n},{ticks},{turn},{peak:.12e},{w:.12e},{rate:.12e},{residual:.12e},{axial:.12e},{internal:.12e},{jump:.12e}");
        }
    }
    Ok(())
}
