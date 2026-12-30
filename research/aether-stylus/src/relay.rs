//! Two copies of one mechanical channel. A pulse can leave before
//! a local mark exists. Only the bench compares the two histories.
use crate::{
    bench::{rate, Fixture, Track, Watch, MARK},
    twins::fixture,
    wire::{even, Load, Pulse, Wire},
};
use aether_harp::{Result, Sum};
pub const MODES: [&str; 11] = [
    "short", "no_line", "no_jaw", "long", "rigid", "stiff", "reverse", "still", "single", "repay",
    "burden",
];
pub fn assembly(name: &str) -> Result<(Fixture, Load)> {
    let mut f = even();
    let mut l = Load {
        mu: 1. / 512.,
        spring: 1. / 16384.,
        drag: 1. / 8192.,
        impedance: 1. / 128.,
        matched: true,
        length: 32,
    };
    match name {
        "short" => (),
        "no_line" => l.impedance = 0.,
        "no_jaw" => f.material = f.material.free(),
        "long" => l.length = 256,
        "rigid" => l.matched = false,
        "stiff" => l.impedance = 0.125,
        "reverse" => f.reverse = true,
        "still" => f.drive = 0.,
        "single" => f = fixture("listen", "normal")?,
        "repay" | "burden" => {
            f = fixture("give", "normal")?;
            if name == "burden" {
                l.impedance = 8.;
                l.length = 128;
            }
        }
        _ => return Err("unknown transmission"),
    }
    Ok((f, l))
}
#[derive(Debug, Clone)]
pub struct Meter {
    pub near: Watch,
    pub far: Track,
    /// First nonzero emission, arrival, movement, return to source.
    pub dates: [usize; 4],
    /// Dry, numerical and slip losses at the far end.
    pub loss: [f64; 3],
    pub energy: [f64; 3],
    pub residual: f64,
    pub last: f64,
    pub margin: Option<[f64; 3]>,
    pub moved: usize,
}
#[derive(Debug, Clone)]
pub struct Pair {
    pub sides: [Meter; 2],
    /// Max deviations from equal g, opposite D, opposite far motion,
    /// opposite sent wave, and exchanged hand and ruler.
    pub errors: [f64; 5],
    pub last: usize,
}
impl Meter {
    fn new(w: &Wire) -> Self {
        Meter {
            near: Watch::start(w.instrument(), w.near()),
            far: Track::default(),
            dates: [0; 4],
            loss: [0.; 3],
            energy: [0.; 3],
            residual: 0.,
            last: 0.,
            margin: None,
            moved: 0,
        }
    }
    pub fn fixed(&self) -> bool {
        self.margin.is_some_and(|[a, b, _]| a.min(b) > 1e-14)
    }
    fn done(&mut self, w: &Wire) -> Result<()> {
        self.near.finish(w.instrument())?;
        self.energy = w.energies();
        self.last = w.far().y;
        self.margin = w.margins();
        let mut s = Sum::default();
        for x in self
            .energy
            .into_iter()
            .chain(self.loss)
            .chain(self.near.dry)
            .chain([self.near.numerical, self.near.slip, -self.near.e0])
        {
            s.add(x)
        }
        self.residual = s.get();
        if !(self.residual.is_finite()
            && self.residual.abs() < 1e-8 * MARK * MARK
            && self.near.residual[1].abs() < 1e-9 * MARK)
        {
            return Err("two-ended budget");
        }
        Ok(())
    }
}
pub fn compare(
    f: Fixture,
    l: Load,
    q: usize,
    until: usize,
    mut see: impl FnMut(usize, &[Wire; 2], &[Pulse; 2]),
) -> Result<Pair> {
    let mut w = [Wire::new(f, 0, l, q)?, Wire::new(f, 1, l, q)?];
    let mut m = w.each_ref().map(Meter::new);
    let mut errors = [0_f64; 5];
    let mut last = 0;
    let h = rate(q)?;
    if !(1..=512).contains(&until) {
        return Err("time window");
    }
    for i in 1..=h * until {
        let t = [w[0].advance()?, w[1].advance()?];
        for ((u, r), p) in w.iter().zip(m.iter_mut()).zip(t) {
            r.near.add(i, u.instrument(), u.near(), p.pay);
            r.far.see(i, u.far().y);
            if u.far().speed != 0. {
                r.moved = i
            }
            for (z, v) in
                r.dates
                    .iter_mut()
                    .zip([p.sent[0], p.incoming[1], u.far().speed, p.incoming[0]])
            {
                if *z == 0 && v != 0. {
                    *z = i
                }
            }
            for (s, x) in r.loss.iter_mut().zip([p.dry, p.numerical, p.slip]) {
                *s += x
            }
        }
        let [a, b] = w.each_ref().map(Wire::near);
        for (s, x) in errors.iter_mut().zip([
            a.gap() - b.gap(),
            a.y[2] + b.y[2],
            w[0].far().y + w[1].far().y,
            t[0].sent[0] + t[1].sent[0],
            (a.y[0] + b.y[1]).abs().max((b.y[0] + a.y[1]).abs()),
        ]) {
            *s = s.max(x.abs())
        }
        see(i, &w, &t);
        last = i;
        // Only truncate motionless copies with empty strands.
        if i % h == 0
            && w.iter().all(|z| {
                z.margins()
                    .is_some_and(|[a, b, p]| p == 0. && a.min(b) > 1e-14)
            })
        {
            break;
        }
    }
    for (m, w) in m.iter_mut().zip(&w) {
        m.done(w)?
    }
    Ok(Pair {
        sides: m,
        errors,
        last,
    })
}
