//! Two histories reflected across Z=0, without exchanging the named
//! ends of a ruler initially aligned with Y. Compare the pre-illumination
//! histories in the lab. No comparison enters either world's dynamics.
use super::{encode, number, Instrument, Output, Preparation, LIMIT};
use crate::{
    apparatus::{Point, Ruler},
    illumination::{Past, Probe},
    receiver::Receiver,
    record, Result,
};
use aether_optics::matter::{Clock, Volume, VolumeReading};

const LAB: &str = concat!(
    "side,width,ticks,offset,probe,pre_optical,pre_local_gap,pre_clock_gap,pre_length_gap,",
    "pre_current_gap,launch,post_clock_gap,post_length_gap,peak_tilt,unfinished"
);

fn distance(a: Point, b: Point) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1]).hypot(a[2] - b[2])
}

fn local(r: VolumeReading) -> [f64; 9] {
    let s = r.site;
    [
        s.q[0], s.q[1], s.q[2], s.p[0], s.p[1], s.p[2], s.w, s.rate, r.spin,
    ]
}

#[derive(Default)]
pub(super) struct Gaps {
    pub local: f64,
    pub clock: f64,
    pub length: f64,
    pub current: f64,
    pub position: f64,
    pub flux: f64,
}

#[derive(Clone)]
pub(super) struct Twin {
    pub world: Volume,
    pub body: Instrument,
    pub exchange_xy: bool,
    clocks: [Clock; 3],
}

impl Twin {
    fn prepare(world: Volume) -> Result<Self> {
        let ruler = Ruler::transverse(&world)?;
        Self::attach(world, ruler)
    }

    pub(super) fn attach(world: Volume, ruler: Ruler) -> Result<Self> {
        let body = Instrument::attach(&world, ruler)?;
        let [a, m, b] = ruler.sample(&world)?.map(|r| {
            let [x, y, _] = r.site.q;
            Clock::start([x, y])
        });
        Ok(Self {
            world,
            body,
            exchange_xy: false,
            clocks: [a?, m?, b?],
        })
    }

    fn launch(&mut self, weight: f64) -> Result<f64> {
        let before = self.body.ruler.sample(&self.world)?;
        Probe::TWO.weighted(&mut self.world, weight)?;
        let after = self.body.ruler.sample(&self.world)?;
        Ok(before
            .into_iter()
            .zip(after)
            .map(|(a, b)| (a.site.rate - b.site.rate).abs())
            .fold(0., f64::max))
    }
}

pub(super) fn follow(
    pair: &mut [Twin; 2],
    ticks: usize,
    start: usize,
    duration: usize,
) -> Result<Gaps> {
    let mut gaps = Gaps::default();
    let dt = 1. / ticks as f64;
    for i in 1..=duration * ticks {
        let age = start as f64 + i as f64 * dt;
        for twin in pair.iter_mut() {
            twin.body.ruler.step(&mut twin.world, dt)?;
            twin.body.observe(&twin.world, age)?;
            if start == 0 && super::plane_peak(&twin.world, twin.exchange_xy) != 0. {
                return Err("first light escaped cancellation");
            }
        }
        let [first, second] = &mut *pair;
        let a = first.body.ruler.sample(&first.world)?;
        let b = second.body.ruler.sample(&second.world)?;
        for j in 0..3 {
            for (x, y) in local(a[j]).into_iter().zip(local(b[j])) {
                gaps.local = gaps.local.max((x - y).abs());
            }
            let dial = |r: VolumeReading| [r.site.q[0], r.site.q[1]];
            let n1 = first.clocks[j].read(dial(a[j]))?;
            let n2 = second.clocks[j].read(dial(b[j]))?;
            gaps.clock = gaps.clock.max((n1 - n2).abs());
            gaps.current = gaps.current.max((a[j].current[2] - b[j].current[2]).abs());
            for (left, right) in a[j].current.into_iter().zip(b[j].current) {
                gaps.flux = gaps.flux.max((left - right).abs());
            }
            gaps.position = gaps
                .position
                .max(distance(first.body.ruler.0[j], second.body.ruler.0[j]));
            let length = |r: Ruler| distance(r.0[j], r.0[(j + 1) % 3]);
            gaps.length = gaps
                .length
                .max((length(first.body.ruler) - length(second.body.ruler)).abs());
        }
    }
    Ok(gaps)
}

pub fn run(prep: Preparation, output: Output) -> Result {
    output.write(&record::header(), LAB);
    let mesh = prep.setup.mesh;
    let one = Twin::prepare(prep.v)?;
    let mut pair = [one.clone(), one];
    let offsets = [2., -2.];
    for (twin, offset) in pair.iter_mut().zip(offsets) {
        Past {
            amplitude: 1.,
            offset,
            delay: 8,
        }
        .shine(&mut twin.world)?;
        if super::plane_peak(&twin.world, twin.exchange_xy) != 0. {
            return Err("early source overlaps a mark");
        }
    }
    let pre = follow(&mut pair, mesh.ticks, 0, 8)?;
    let peak = pair[0].body.peak.max(pair[1].body.peak);
    if peak != 0. {
        return Err("twins saw the early light");
    }
    for (name, weight) in [("even", 1.), ("odd", -1.), ("upper", 0.)] {
        let mut futures = pair.clone();
        let launch = futures[0].launch(weight)?.max(futures[1].launch(weight)?);
        if launch != 0. {
            return Err("source overlaps a mark");
        }
        // The far end needs extra time to finish its local record.
        let post = follow(&mut futures, mesh.ticks, 8, LIMIT + 4)?;
        for (twin, offset) in futures.into_iter().zip(offsets) {
            let data = [
                peak,
                pre.local,
                pre.clock,
                pre.length,
                pre.current,
                launch,
                post.clock,
                post.length,
                twin.body.middle,
            ]
            .map(number)
            .join(",");
            let unfinished = twin.body.eyes.iter().filter(|r| r.incomplete()).count();
            let lab = format!(
                "{},{},{},{offset},{name},{data},{unfinished}",
                mesh.n, mesh.width, mesh.ticks
            );
            output.write(&encode(twin.body.eyes.map(Receiver::trace)), &lab);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use aether_optics::matter::{Law, Site};

    #[test]
    fn matched_local_pasts_can_yield_equal_or_opposite_response() {
        let v = Volume::from_fn(13, 1., Law::default(), |[x, y, z]| Site {
            q: [1., 0., 0.],
            p: [0., 0.3 + 0.6 * (-(x * x + y * y + z * z) / 16.).exp(), 0.],
            ..Site::default()
        })
        .unwrap();
        let one = Twin::prepare(v).unwrap();
        let mut pair = [one.clone(), one];
        for (twin, offset) in pair.iter_mut().zip([2., -2.]) {
            Past {
                amplitude: 1.,
                offset,
                delay: 4,
            }
            .shine(&mut twin.world)
            .unwrap();
        }
        let before = follow(&mut pair, 5, 0, 4).unwrap();
        for diff in [before.local, before.clock, before.length] {
            assert!(diff < 1e-13);
        }
        assert!(before.current > 1e-7);
        for parity in [1., -1.] {
            let mut copies = pair.clone();
            for twin in &mut copies {
                twin.launch(parity).unwrap();
            }
            let later = follow(&mut copies, 5, 4, 6).unwrap();
            let [a, b] = copies
                .each_ref()
                .map(|t| t.body.ruler.sample(&t.world).unwrap());
            assert!(later.clock.max(later.length) < 1e-12);
            assert!(copies[0].body.middle > 1e-9);
            for (left, right) in a.into_iter().zip(b) {
                assert!((left.site.q[2] - parity * right.site.q[2]).abs() < 1e-13);
            }
        }
    }
}
