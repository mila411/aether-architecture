//! Exterior measurements. A preparation is consumed by free streaming.
//! Only the two outlet energies go to the order reader.
use crate::{
    drum::{Bridge, Drum, Profile, Slice, Stores},
    field::{prepare, Charge, Field, Grid, Spot},
    Result, Sum, C,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Audit {
    EveryStep,
    Final,
}

#[derive(Clone, Debug)]
pub struct Run {
    pub medium: Drum,
    pub charge: Charge,
    pub ports: [f64; 2],
    pub light_map: Vec<f64>,
    pub work_map: Vec<f64>,
    pub impulse_map: Vec<f64>,
    pub peak_speed: Vec<f64>,
    pub work: f64,
    pub first_work: Option<usize>,
    pub last_light: Option<usize>,
    pub stores: Stores,
    pub de: f64,
    pub dp: f64,
}
impl Run {
    pub fn contrast(&self) -> f64 {
        self.ports[0] - self.ports[1]
    }
    pub fn centre(&self) -> Option<f64> {
        let mut moment = Sum::default();
        for (i, &w) in self.work_map.iter().enumerate() {
            moment.add(self.medium.grid().x(i) * w)
        }
        (self.work > 0.).then(|| moment.get() / self.work)
    }
}

pub fn follow(
    mut medium: Drum,
    field: Field,
    cut: f64,
    audit: Audit,
    mut watch: impl FnMut(usize, &Slice<'_>),
) -> Result<Run> {
    let grid = medium.grid();
    if grid != field.grid || !medium.dark() {
        return Err("incompatible or occupied initial section");
    }
    let steps = grid.steps(cut)?;
    if steps < field.planes.len() {
        return Err("unarrived light at the cut");
    }
    let n = grid.len_x();
    let h = grid.h();
    let charge = field.charge();
    let initial = medium.balances();
    let mut light_map = vec![0.; n];
    let mut work_map = vec![0.; n];
    let mut impulse_map = vec![0.; n];
    let mut peak_speed = vec![0_f64; n];
    let (mut first_work, mut last_light) = (None, None);
    let (mut received, mut output, mut load) = (Sum::default(), Sum::default(), Sum::default());
    let (mut de, mut dp) = (0_f64, 0_f64);
    for j in 0..steps {
        let incoming = field.planes.get(j).map_or(&[][..], Vec::as_slice);
        for s in incoming {
            received.add(s.a * s.a * h)
        }
        let s = medium.step(incoming)?;
        if !s.emitted.is_empty() {
            last_light = Some(j)
        }
        for ray in s.emitted {
            let e = ray.a * ray.a * h;
            light_map[ray.i] += e;
            output.add(e);
        }
        for i in 0..n {
            let w = s.transfer[i] * h;
            if w > 0. {
                first_work.get_or_insert(j);
                work_map[i] += w;
                load.add(w);
            }
            impulse_map[i] += s.push[i] * h;
            peak_speed[i] = peak_speed[i].max(s.surface[i].abs());
        }
        watch(j, &s);
        if audit == Audit::EveryStep || j + 1 == steps {
            let a = medium.balances();
            let energy = a.energy() + output.get() + load.get() - received.get() - initial.energy();
            let momentum = a.momentum - (output.get() + received.get()) / C - initial.momentum;
            if !energy.is_finite() || !momentum.is_finite() {
                return Err("non-finite balance");
            }
            de = de.max(energy.abs());
            dp = dp.max(momentum.abs());
        }
    }
    if !medium.dark() {
        return Err("unfinished optical contact");
    }
    let stores = medium.balances();
    let mut ports = [Sum::default(); 2];
    for (i, &e) in light_map.iter().enumerate() {
        ports[usize::from(i >= n / 2)].add(e)
    }
    if de.max(dp) > 2e-11 * (1. + charge.light + initial.energy()) {
        return Err("balance failed");
    }
    Ok(Run {
        medium,
        charge,
        ports: ports.map(Sum::get),
        light_map,
        work_map,
        impulse_map,
        peak_speed,
        work: load.get(),
        first_work,
        last_light,
        stores,
        de,
        dp,
    })
}

/// A named spot is a preparation aid. Both spots enter the same surface.
pub fn pair(grid: Grid, half: f64, delay: f64, dose: f64, sign: f64) -> Result<Field> {
    if !(dose >= 0. && sign.abs() == 1.) {
        return Err("invalid illumination");
    }
    let a = dose.sqrt();
    prepare(
        grid,
        0.5 + delay.abs(),
        &[
            Spot::new(-half, (-delay).max(0.), a),
            Spot::new(half, delay.max(0.), sign * a),
        ],
    )
}
pub fn trial(field: Field, profile: Profile, bridge: Bridge, cut: f64) -> Result<Run> {
    follow(
        Drum::new(field.grid, profile, bridge)?,
        field,
        cut,
        Audit::Final,
        |_, _| {},
    )
}

/// Exact comparison of the two rounded energy bins. A tie says nothing
/// about whether the input ever reached the same place at the same time.
pub fn read([l, r]: [f64; 2], bin: f64) -> Result<&'static str> {
    if !(bin > 0.
        && l >= 0.
        && r >= 0.
        && (bin + l + r).is_finite()
        && l.max(r) / bin < 2_f64.powi(52))
    {
        return Err("invalid light or resolving power");
    }
    let [l, r] = [l, r].map(|e| (e / bin).round());
    Ok(if l > r {
        "L"
    } else if r > l {
        "R"
    } else {
        "tie"
    })
}
