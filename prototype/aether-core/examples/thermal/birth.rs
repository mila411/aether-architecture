//! Same messages and first poll. Either introduce the physical detector
//! now, or start listening on a body that has been there all along.
use super::{
    frames,
    medium::PROBE_WORK,
    mobile::Medium,
    plastic::{beam, Result},
    request, space, MobileId, Reader, SpatialAether, Wave,
};
use std::io::Write;

pub(super) const HELP: &str =
    "[--ages 0,4,8,12,16,24,32] [--x X] [--speed V] [--period T] [--ttl-ms MS] \
[--fraction F] [--clear] [--train] [--beam]";
const HEAD:&str="history,delay,job,emitted,departed,joined,window,born,ttl_ms,work,threshold,prior_heat,prior_absorbed,start_x,end_x,peak,total,usable,unexpired,decoded,frame_age,entry_optical,cleared,error";
type Space = SpatialAether<3>;

struct Trial {
    medium: Medium,
    ages: Vec<usize>,
    x: f64,
    speed: f64,
    window: usize,
    ttl: u64,
    fraction: f64,
    clear: bool,
    train: bool,
    beam: bool,
}
impl Trial {
    fn parse(mut args: impl Iterator<Item = String>) -> Result<Self> {
        let mut settings = Vec::new();
        let mut list = String::from("0,4,8,12,16,24,32");
        let (mut x, mut speed, mut period, mut ttl, mut fraction) = (12., 0., 32., 300_000, 0.01);
        let (mut clear, mut train, mut beam) = (false, false, false);
        while let Some(key) = args.next() {
            let mut arg = || args.next().ok_or(HELP);
            match key.as_str() {
                "--ages" => list = arg()?,
                "--x" => x = arg()?.parse()?,
                "--speed" => speed = arg()?.parse()?,
                "--period" => period = arg()?.parse()?,
                "--ttl-ms" => ttl = arg()?.parse()?,
                "--fraction" => fraction = arg()?.parse()?,
                "--clear" => clear = true,
                "--train" => train = true,
                "--beam" => beam = true,
                _ => settings.push(key),
            }
        }
        let medium = Medium::parse(settings.into_iter())?;
        let t = medium.setup();
        let ages = list
            .split(',')
            .map(|n| t.ticks(n.parse()?))
            .collect::<Result<Vec<_>>>()?;
        if ages.is_empty()
            || ages.len() > 20
            || !ages.windows(2).all(|w| w[0] < w[1])
            || ages.last().copied().unwrap() > t.ticks(384.)?
            || !(0.8..=96.).contains(&period)
            || !(0.0..=1.).contains(&fraction)
            || !(0.0..=24.).contains(&x)
            || !(-1.0..=1.).contains(&speed)
            || ttl == 0
        {
            return Err(HELP.into());
        }
        Ok(Self {
            medium,
            ages,
            x,
            speed,
            window: t.ticks(period)?,
            ttl,
            fraction,
            clear,
            train,
            beam,
        })
    }

    fn introduce(&self, s: &mut Space) -> Result<MobileId> {
        let scale = self.medium.setup().scale as f64;
        let old = s.sheet().balance();
        let rank = s.rank();
        let id = s.spawn_mobile(
            self.medium.law,
            [self.x * scale, 7. * scale],
            [self.speed, 0.],
        )?;
        let now = s.sheet().balance();
        if old.optical != now.optical
            || old.thermal != now.thermal
            || s.rank() != rank
            || s.sheet().mobile(id).unwrap().absorbed != 0.
        {
            return Err("birth copied or altered the past".into());
        }
        Ok(id)
    }

    fn measure(
        &self,
        base: &Space,
        resident: Option<MobileId>,
        sent: &[(Wave, f64)],
        ledger: f64,
        delay: usize,
        out: &mut impl Write,
    ) -> Result<()> {
        let t = self.medium.setup();
        let scale = t.scale as f64;
        let area = scale * scale;
        let mut s = base.fork_simulation()?;
        let cleared = if self.clear { s.absorb()? } else { 0. };
        let id = if let Some(id) = resident {
            id
        } else {
            self.introduce(&mut s)?
        };
        let before = *s.sheet().mobile(id).unwrap();
        let incoming = if resident.is_some() {
            0.
        } else {
            before.kinetic()
        };
        let threshold = self.fraction * PROBE_WORK * area;
        let mut readers = sent
            .iter()
            .map(|(w, _)| Reader::new(&s, id, w, threshold, self.ttl))
            .collect::<Result<Vec<_>>>()?;
        let start = s.now();
        let optical = s.sheet().balance().optical;
        for k in 0..=self.window {
            if k > 0 {
                s.advance()?;
            }
            for (r, (w, _)) in readers.iter_mut().zip(sent) {
                r.sample(&s, w, k, t.dt)?;
            }
        }
        let error = (s.sheet().balance().accounted_energy() + cleared - ledger - incoming) / area;
        let end = s.sheet().mobile(id).unwrap();
        let measured: f64 = readers.iter().map(|r| r.total).sum();
        if (end.absorbed - before.absorbed - measured).abs() > 1e-10 * area {
            return Err("wrong band heat budget".into());
        }
        for (index, (r, (wave, work))) in readers.iter().zip(sent).enumerate() {
            if r.decoded.is_some() != (r.live > threshold) {
                return Err("decision differs from exposure and expiry".into());
            }
            let age = (start - *wave.timestamp()).num_milliseconds() as f64 / 1000.;
            let left = if self.beam {
                -1.
            } else {
                sent.last().unwrap().0.timestamp().timestamp_millis() as f64 / 1000.
            };
            let history = if resident.is_some() {
                "resident"
            } else {
                "new"
            };
            write!(out, "{history}")?;
            for v in [
                delay as f64 * t.dt,
                (index + 1) as f64,
                wave.timestamp().timestamp_millis() as f64 / 1000.,
                left,
                start.timestamp_millis() as f64 / 1000.,
                self.window as f64 * t.dt,
                before.born as f64 * t.dt,
                self.ttl as f64,
                *work / area,
                threshold / area,
                before.thermal.energy / area,
                before.absorbed / area,
                before.position[0] / scale,
                end.position[0] / scale,
                r.peak,
                r.total / area,
                r.usable / area,
                r.live / area,
                r.decoded.unwrap_or(-1.),
                r.decoded.map_or(-1., |at| at + age),
                optical / area,
                cleared / area,
                error,
            ] {
                write!(out, ",{v}")?;
            }
            writeln!(out)?;
        }
        Ok(())
    }

    fn branch(&self, existing: bool, out: &mut impl Write) -> Result<()> {
        let t = self.medium.setup();
        let unit = t.scale as f64;
        let area = unit * unit;
        let mut s = space::<3>(&self.medium, self.ttl)?;
        let resident = if existing {
            Some(self.introduce(&mut s)?)
        } else {
            None
        };
        let sender = if self.beam {
            None
        } else {
            Some(s.spawn_mobile(self.medium.law, [3. * unit, 7. * unit], [0.; 2])?)
        };
        let mut ledger = s.sheet().balance().energy();
        let mut sent = Vec::new();
        for job in 1..=if self.train { 3 } else { 1 } {
            if job > 1 {
                for _ in 0..t.ticks(8.)? {
                    s.advance()?;
                }
            }
            let w = request(&s, job)?;
            let before = s.sheet().balance().energy();
            if let Some(tx) = sender {
                if !s.emit_mobile(tx, w.clone(), 0.04 * area, [0.8, 0.])? {
                    return Err("missing incident flash".into());
                }
            } else {
                frames::emit_work(&mut s, w.clone(), PROBE_WORK * area, |[x, y]| {
                    beam(x as f64 / unit, y as f64 / unit, None)
                })?;
            }
            let work = s.sheet().balance().energy() - before;
            ledger += work;
            sent.push((w, work));
        }
        if let Some(tx) = sender {
            ledger -= s.remove_mobile(tx)?.energy();
        }
        let mut last = 0;
        for &age in &self.ages {
            for _ in last..age {
                s.advance()?;
            }
            self.measure(&s, resident, &sent, ledger, age, out)?;
            last = age;
        }
        Ok(())
    }
}

pub(super) fn run(args: impl Iterator<Item = String>, out: &mut impl Write) -> Result<()> {
    let trial = Trial::parse(args)?;
    writeln!(out, "{HEAD}")?;
    for resident in [false, true] {
        trial.branch(resident, out)?;
    }
    Ok(())
}
