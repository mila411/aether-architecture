//! No station observes the other station. Only the recorder has access
//! to both locations. Each service can use only the jobs it decoded.
use super::{
    fixture, frames,
    medium::PROBE_WORK,
    mobile::Medium,
    plastic::{beam, Result},
    request, space, MobileId, Reader, SpatialAether, Wave,
};
use serde_json::json;
use std::io::Write;
use uuid::Uuid;

pub(super) const HELP: &str = "[--side left|right|both] [--gap L] [--work W] [--fraction F] \
[--impulse J] [--tilt X] [--quiet] [--idle T]";
const HEAD: &str = "phase,round,station,time,start_x,start_y,x,y,vx,vy,abs_x,emit_x,drag_x,absorbed,slip,stored,released,emitted,work,threshold,peak,total,usable,decoded,launched,returned,input,error,px_error,py_error,angular_error";
const NAMES: [&str; 2] = ["A", "B"];
const PERIOD: f64 = 32.;
const JOBS: usize = 5;
const TTL: u64 = 300_000;
// Five requests, at most two replies to each, one independent probe.
type Space = SpatialAether<{ 3 * JOBS + 1 }>;

struct Trial {
    medium: Medium,
    side: String,
    gap: f64,
    work: f64,
    fraction: f64,
    j: f64,
    tilt: f64,
    quiet: bool,
    idle: usize,
}
impl Trial {
    fn parse(mut args: impl Iterator<Item = String>) -> Result<Self> {
        let mut settings = Vec::new();
        let mut side = String::from("left");
        let (mut gap, mut work, mut fraction, mut j, mut tilt, mut idle) =
            (6., PROBE_WORK, 0.01, 0.04, 0., 64.);
        let mut quiet = false;
        while let Some(key) = args.next() {
            let mut v = || args.next().ok_or(HELP);
            match key.as_str() {
                "--side" => side = v()?,
                "--gap" => gap = v()?.parse()?,
                "--work" => work = v()?.parse()?,
                "--fraction" => fraction = v()?.parse()?,
                "--impulse" => j = v()?.parse()?,
                "--tilt" => tilt = v()?.parse()?,
                "--idle" => idle = v()?.parse()?,
                "--quiet" => quiet = true,
                _ => settings.push(key),
            }
        }
        if !matches!(side.as_str(), "left" | "right" | "both")
            || !(0.0..=18.).contains(&gap)
            || !(0.0..=1.).contains(&fraction)
            || !(0.0..=256.).contains(&idle)
            || !(work > 0. && f64::is_finite(work) && j > 0. && f64::is_finite(j))
            || !f64::is_finite(tilt)
        {
            return Err(HELP.into());
        }
        let medium = Medium::parse(settings.into_iter())?;
        let idle = medium.setup().ticks(idle)?;
        Ok(Self {
            medium,
            side,
            gap,
            work,
            fraction,
            j,
            tilt,
            quiet,
            idle,
        })
    }

    fn profile(&self, x: f64, y: f64) -> f64 {
        match self.side.as_str() {
            "left" => beam(x, y, None),
            "right" => beam(24. - x, y, None),
            _ => beam(x, y, None) + beam(24. - x, y, None),
        }
    }
}

// An answer is constructed entirely from the local observation and clock.
fn reply(s: &Space, observed: &Wave, i: usize) -> Result<Wave> {
    let n = observed.payload()["n"].as_u64().ok_or("missing job")?;
    fixture(
        Wave::builder(format!("reply.{n}.{}", NAMES[i]))
            .timestamp(s.now())
            .payload(json!({"request":observed.id(), "square":n*n, "site":NAMES[i]}))
            .build(),
        3 * n + i as u64 + 1,
    )
}

struct History<'a> {
    trial: &'a Trial,
    s: Space,
    ids: [MobileId; 2],
    pending: [Option<Wave>; 2],
    previous: Option<Uuid>,
    input: f64,
}

struct Window {
    phase: &'static str,
    round: usize,
    start: [[f64; 2]; 2],
    work: f64,
    readers: Vec<Reader>,
    launches: [Option<Uuid>; 2],
    returned: [f64; 2],
}

impl<'a> History<'a> {
    fn fresh(trial: &'a Trial, [a, b]: [[f64; 2]; 2]) -> Result<Self> {
        let mut s = space(&trial.medium, TTL)?;
        let ids = [
            s.spawn_mobile(trial.medium.law, a, [0.; 2])?,
            s.spawn_mobile(trial.medium.law, b, [0.; 2])?,
        ];
        let input = s.sheet().balance().energy();
        Ok(Self {
            trial,
            s,
            ids,
            pending: [None, None],
            previous: None,
            input,
        })
    }

    fn positions(&self) -> [[f64; 2]; 2] {
        self.ids
            .map(|id| self.s.sheet().mobile(id).expect("resident").position)
    }

    fn window(&self, phase: &'static str, round: usize, work: f64) -> Window {
        Window {
            phase,
            round,
            start: self.positions(),
            work,
            readers: Vec::new(),
            launches: [None; 2],
            returned: [-1.; 2],
        }
    }

    fn observe(&self, log: &Window, out: &mut impl Write) -> Result<()> {
        let t = self.trial.medium.setup();
        let u = t.scale as f64;
        let a = u * u;
        let b = self.s.sheet().balance();
        let time = self.s.sheet().tick() as f64 * t.dt;
        for (i, name) in NAMES.iter().enumerate() {
            let p = self.s.sheet().mobile(self.ids[i]).ok_or("lost body")?;
            let r = log.readers.get(i);
            let threshold = log.work * self.trial.fraction;
            if r.is_some_and(|r| r.decoded.is_some() != (r.live > threshold * a)) {
                return Err("decision differs from observed heat".into());
            }
            write!(out, "{},{},{name}", log.phase, log.round)?;
            for x in [
                time,
                log.start[i][0] / u,
                log.start[i][1] / u,
                p.position[0] / u,
                p.position[1] / u,
                p.velocity[0],
                p.velocity[1],
                p.absorption_impulse[0] / a,
                p.emission_impulse[0] / a,
                p.drag_impulse[0] / a,
                p.absorbed / a,
                p.drag_heat / a,
                p.thermal.energy / a,
                p.released / a,
                p.emitted_work / a,
                log.work,
                threshold,
                r.map_or(0., |r| r.peak),
                r.map_or(0., |r| r.total / a),
                r.map_or(0., |r| r.usable / a),
                r.and_then(|r| r.decoded).unwrap_or(-1.),
                u8::from(log.launches[i].is_some()) as f64,
                log.returned[i],
                self.input / a,
                (b.accounted_energy() - self.input) / a,
                b.momentum[0] / a,
                b.momentum[1] / a,
                b.angular_momentum / (a * u),
            ] {
                write!(out, ",{x}")?;
            }
            writeln!(out)?;
        }
        Ok(())
    }

    fn interval(
        &mut self,
        phase: &'static str,
        round: usize,
        work: f64,
        out: &mut impl Write,
    ) -> Result<()> {
        let t = self.trial.medium.setup();
        let u = t.scale as f64;
        let a = u * u;
        let mut log = self.window(phase, round, work);
        let s = &mut self.s;
        for (i, pending) in self.pending.iter_mut().enumerate() {
            if let Some(observed) = pending.take() {
                if self.trial.quiet {
                    continue;
                }
                let answer = reply(s, &observed, i)?;
                log.launches[i] = Some(*answer.id());
                let before = s.sheet().balance().energy();
                if !s.emit_mobile(self.ids[i], answer, self.trial.j * a, [self.trial.tilt, 0.])? {
                    return Err("reply drive suppressed".into());
                }
                self.input += s.sheet().balance().energy() - before;
            }
        }

        let signal = if work > 0. {
            let w = request(s, round)?;
            frames::emit_work(s, w.clone(), work * a, |[x, y]| {
                self.trial.profile(x as f64 / u, y as f64 / u)
            })?;
            self.input += work * a;
            for id in self.ids {
                log.readers
                    .push(Reader::new(s, id, &w, work * self.trial.fraction * a, TTL)?);
            }
            Some(w)
        } else {
            None
        };
        let client = if self.trial.side == "right" { 21. } else { 3. };
        let mut results = s.station([client * u, 7. * u], format!("reply.{}.*", round - 1))?;
        for k in 0..=t.ticks(PERIOD)? {
            if k > 0 {
                s.advance()?;
            }
            if let Some(original) = self.previous {
                while let Some(hit) = results.try_recv(s)? {
                    let i = log
                        .launches
                        .iter()
                        .position(|id| *id == Some(*hit.wave.id()))
                        .ok_or("unexpected result")?;
                    let expected =
                        json!({"request":original,"square":(round-1).pow(2),"site":NAMES[i]});
                    if hit.wave.payload() != &expected
                        || hit.wave.propagation_count() != 1
                        || hit.tick != s.sheet().tick()
                        || log.returned[i] >= 0.
                    {
                        return Err("incorrect or repeated result".into());
                    }
                    log.returned[i] = PERIOD + k as f64 * t.dt;
                }
            }
            if let Some(w) = &signal {
                for (i, r) in log.readers.iter_mut().enumerate() {
                    if let Some(local) = r.sample(s, w, k, t.dt)? {
                        self.pending[i] = Some(local);
                    }
                }
            }
        }
        self.previous = signal.map(|w| *w.id());
        self.observe(&log, out)
    }

    fn rest(&mut self, out: &mut impl Write) -> Result<()> {
        let stride = self.trial.medium.setup().ticks(16.)?;
        let mut log = self.window("idle", 0, 0.);
        for k in 1..=self.trial.idle {
            self.s.advance()?;
            if k % stride == 0 || k == self.trial.idle {
                self.observe(&log, out)?;
                log.start = self.positions();
            }
        }
        Ok(())
    }
}

pub(super) fn run(args: impl Iterator<Item = String>, out: &mut impl Write) -> Result<()> {
    let trial = Trial::parse(args)?;
    let u = trial.medium.setup().scale as f64;
    let start = [-0.5, 0.5].map(|d| [(12. + d * trial.gap) * u, 7. * u]);
    writeln!(out, "{HEAD}")?;
    let mut live = History::fresh(&trial, start)?;
    for round in 1..=JOBS {
        live.interval("job", round, trial.work, out)?;
    }
    live.interval("drain", JOBS + 1, 0., out)?;
    live.rest(out)?;
    // Nothing below can steer service or placement. The same test job
    // interrogates the final history, then two fresh sheets differing
    // only by the initial coordinates of their cold, stationary masses.
    let end = live.positions();
    live.interval("probe", JOBS + 2, PROBE_WORK, out)?;
    for (label, xy) in [("cold", start), ("placed", end)] {
        History::fresh(&trial, xy)?.interval(label, JOBS + 2, PROBE_WORK, out)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replies_depend_on_the_received_message() -> Result<()> {
        let trial = Trial::parse("--plain".split_whitespace().map(String::from))?;
        let s = space(&trial.medium, TTL)?;
        let a = request(&s, 4)?;
        let b = reply(&s, &a, 1)?;
        assert_eq!(
            b.payload(),
            &json!({"request":a.id(),"square":16,"site":"B"})
        );
        assert_ne!(b.id(), reply(&s, &a, 0)?.id());
        assert!(reply(&s, &Wave::builder("bad").build(), 0).is_err());
        Ok(())
    }

    #[test]
    fn bounds() {
        for bad in [
            "--gap -1",
            "--idle 0.018",
            "--side top",
            "--tilt NaN",
            "--work 0",
            "--fraction 1.1",
        ] {
            assert!(Trial::parse(bad.split_whitespace().map(String::from)).is_err());
        }
    }
}
