//! A second, more restrictive laboratory control. Block the load's
//! incident line between its first payment and the earliest fresh arrival.
//! Only the light emitted inside this interval can act on the joint.
use super::{f, n, save, Result, MESHES, SIGNS};
use aether_chime::{
    bench::Bench,
    duet,
    end::End,
    series::{Trial, Window},
    CATCH, MARGIN,
};
use std::{fmt::Write as _, path::Path};

#[derive(Clone, Copy)]
struct Setting {
    m: f64,
    k: f64,
    d: f64,
    flight: f64,
    gap: f64,
}
const FLIP: Setting = Setting {
    m: 0.0625,
    k: 1.,
    d: 0.75,
    flight: 0.75,
    gap: 2.125,
};
const SECOND: Setting = Setting {
    k: 2.,
    d: 1.,
    gap: 2.,
    ..FLIP
};
impl Setting {
    fn trial(self, mesh: usize, gain: f64, signs: &str, connected: bool) -> Result<Trial> {
        self.observe(mesh, gain, signs, connected, |_, _, _| {})
    }
    fn observe(
        self,
        mesh: usize,
        gain: f64,
        signs: &str,
        connected: bool,
        observe: impl FnMut(usize, [f64; 2], aether_chime::bench::Step),
    ) -> Result<Trial> {
        let mut p = duet::pair(signs, self.gap, 1.)?;
        p[2] = p[2].scaled(gain);
        p[3] = p[3].scaled(gain);
        let spec = Bench {
            material: End::new(self.m, self.k, self.d),
            flight: self.flight,
            connected,
        };
        Ok(spec.control(mesh, 12., &p, Window::Ring(1. + self.gap), observe)?)
    }
    fn scores(self, mesh: usize, gain: f64) -> Result<[Option<f64>; 2]> {
        let mut result = [None; 2];
        for (slot, signs) in result.iter_mut().zip(["++", "+-"]) {
            let connected = self.trial(mesh, gain, signs, true)?;
            let Some(ring) = connected.ring else {
                continue;
            };
            if ring.light < 1e-5
                || ring.start >= 1. + self.gap
                || ring.start >= 1.75 + 2. * self.flight
            {
                continue;
            }
            let diverted = self.trial(mesh, gain, signs, false)?;
            let a = connected.cut;
            let b = diverted.cut;
            let signed = match (a.count(MARGIN), b.count(MARGIN)) {
                (Some(2), Some(1)) => 1.,
                (Some(1), Some(2)) => -1.,
                _ => {
                    *slot = Some(0.);
                    continue;
                }
            };
            let distance = |x: aether_chime::bench::Reading, w: f64| {
                let v = x.load.removed();
                (v - w * CATCH).min((w + 1.) * CATCH - v - x.live())
            };
            *slot =
                Some(signed * distance(a, 1.5 + 0.5 * signed).min(distance(b, 1.5 - 0.5 * signed)));
        }
        Ok(result)
    }
}
pub fn run(dir: &Path) -> Result<()> {
    let mut trace = "mode,signs,t,work,incident,emitted,admitted\n".to_string();
    let mut table="n,case,mode,signs,gain,start,stop,kinetic,elastic,remaining,glow,work_in_dark,passed,shade,first,second,work,live,paid,bound,input,escape,dump,residual,ring_error\n".to_string();
    for mesh in MESHES {
        for (name, s, g) in [
            ("flip", FLIP, 1.),
            ("flip", FLIP, 1.28125),
            ("second", SECOND, 1.),
            ("second", SECOND, 1.21875),
        ] {
            for signs in SIGNS {
                for back in [false, true] {
                    let mode = if back { "back" } else { "dump" };
                    let plotting =
                        name == "flip" && g == 1.28125 && mesh == 2048 && signs.starts_with('+');
                    let mut bins = Vec::new();
                    let mut work = 0.;
                    let mut light = [0.; 3];
                    let x = s.observe(mesh, g, signs, back, |i, _, p| {
                        if !plotting {
                            return;
                        }
                        work += p.work;
                        for (v, b) in light.iter_mut().zip([p.arriving, p.answer, p.admitted]) {
                            *v += b * b / mesh as f64;
                        }
                        if (i + 1) % (mesh / 32) == 0 {
                            bins.push(((i + 1) as f64 / mesh as f64, work, light));
                            light = [0.; 3];
                        }
                    })?;
                    for (at, w, [i, e, a]) in bins {
                        writeln!(trace, "{mode},{signs},{at},{w:.12},{i:.12},{e:.12},{a:.12}")?;
                    }
                    let r = x.ring.ok_or("missing free return")?;
                    let q = x.cut;
                    let a = q.book;
                    writeln!(table,"{mesh},{name},{mode},{signs},{g},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{},{},{:.12},{:.12},{},{},{:.12},{:.12},{:.12},{:.6e},{:.6e}",
                        r.start,r.stop,r.kinetic,r.elastic,r.remaining,r.light,r.work,a.returns-a.diverted,a.shade,
                        f(x.crossings.first().copied()),f(x.crossings.get(1).copied()),q.load.removed(),q.live(),x.crossings.len(),n(q.count(MARGIN)),a.input,a.escaped,a.diverted,q.residual(),r.residual())?;
                }
            }
        }
    }
    save(dir, "afterglow", trace)?;
    save(dir, "dark", table)?;
    let mut grid = "m,k,d,flight,gap,same,different\n".to_string();
    for m in [0.03125, 0.0625, 0.125] {
        for k in [0.25, 0.5, 1., 2.] {
            for d in [0.375, 0.5, 0.75, 1., 1.5, 2.] {
                for flight in [0.5, 0.625, 0.75] {
                    for gap in [2., 2.125, 2.25, 2.375, 2.5, 2.625, 2.75, 3.] {
                        let [same, diff] = Setting {
                            m,
                            k,
                            d,
                            flight,
                            gap,
                        }
                        .scores(128, 1.)?;
                        writeln!(grid, "{m},{k},{d},{flight},{gap},{},{}", f(same), f(diff))?;
                    }
                }
            }
        }
    }
    save(dir, "dark-grid", grid)?;
    let mut gains = "case,gain,same,different,score\n".to_string();
    for (name, s) in [("flip", FLIP), ("second", SECOND)] {
        for i in 32..=96 {
            let gain = i as f64 / 64.;
            let [same, diff] = s.scores(512, gain)?;
            let score = same
                .zip(diff)
                .map(|(a, b)| a.min(-b))
                .filter(|x| *x > MARGIN);
            writeln!(gains, "{name},{gain},{},{},{}", f(same), f(diff), f(score))?;
        }
    }
    save(dir, "dark-gain", gains)
}
