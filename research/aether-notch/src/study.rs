//! Outside the apparatus. A report can be thrown away after each
//! tick. No comparison, label or score is part of a force.
use super::{Design, Machine, Observed, Transfer, World, END};
use aether_cradle::lab::Source;

pub fn write(w: &Machine, z: &World, name: &str) -> World {
    match name {
        "blank" => z.clone(),
        "opposite" => w.write(z, Source::Opposite, 20.),
        "like" => w.write(z, Source::Like, 20.),
        "left" => w.write(z, Source::Left, 20.),
        _ => panic!("unknown preparation"),
    }
}
pub fn old(w: &Machine, seed: u64, phase: i32) -> World {
    if phase < 0 {
        w.old(seed, Default::default())
    } else {
        w.phase(seed, phase as f64 / 16.)
    }
}
fn stock(w: &Machine, x: &World) -> [f64; 4] {
    let pen = x.record_energy(w.design()) + x.output.energy();
    [w.receive(x), x.follower() + pen, pen, x.output.energy()]
}
#[derive(Clone, Default, Debug)]
pub struct Watch {
    pub tick: usize,
    pub peak: f64,
    pub signed: f64,
    pub when: usize,
    pub swept: f64,
    pub first: Option<usize>,
    pub last: Option<usize>,
    /// Most recent tick containing a visit anywhere on its split path.
    pub last_swept: Option<usize>,
    pub visits: usize,
    pub energy_peak: f64,
    pub first_ridge: Option<usize>,
    pub crossings: usize,
    pub first_side: i8,
    pub first_outer: Option<usize>,
    pub first_held: Option<usize>,
    pub shifts: usize,
    pub hold: usize,
    pub longest: usize,
    pub stable: usize,
    pub reader_peak: f64,
    pub reader_hit: Option<usize>,
    pub port: Transfer,
    pub tip: Transfer,
    pub pen: Transfer,
    pub load: Transfer,
    pub error: f64,
    pub initial_f: f64,
    start: [f64; 4],
    energy: f64,
    side: i8,
    active: bool,
}
impl Watch {
    fn inspect(&mut self, d: Design, x: &World) {
        let i = self.tick;
        if x.f().abs() > self.peak {
            self.peak = x.f().abs();
            self.signed = x.f();
            self.when = i;
        }
        let present = x.f().abs() >= 1.;
        if present {
            self.first.get_or_insert(i);
            self.last = Some(i);
            self.last_swept = Some(i);
            self.visits += usize::from(!self.active);
        }
        self.active = present;
        let side = x.side(d);
        if side != self.side {
            self.shifts += 1;
            self.hold = 0;
            self.stable = 0;
        }
        if side != 0 {
            self.first_outer.get_or_insert(i);
            self.hold += 1;
            self.longest = self.longest.max(self.hold);
            if x.confined(d) {
                self.first_held.get_or_insert(i);
                self.stable += 1;
            } else {
                self.stable = 0;
            }
        }
        self.side = side;
        if let Some(reader) = d.reader {
            let p = x.output_position(d);
            if p.abs() > self.reader_peak.abs() {
                self.reader_peak = p;
            }
            if reader.ratio > 0. && p.abs() >= reader.ratio * d.ridge {
                self.reader_hit.get_or_insert(i);
            }
        }
    }
    pub fn start(w: &Machine, x: &World) -> Self {
        let mut now = Self {
            start: stock(w, x),
            energy: x.energy(w.design()),
            side: x.side(w.design()),
            initial_f: x.follower(),
            swept: x.f().abs(),
            energy_peak: x.follower(),
            ..Self::default()
        };
        now.inspect(w.design(), x);
        now
    }
    pub fn advance(&mut self, w: &Machine, x: &mut World) {
        let Observed {
            port,
            tip,
            pen,
            load,
            peak,
            highest,
            crossings,
            first,
        } = w.measure(x);
        self.tick += 1;
        if peak >= 1. {
            self.last_swept = Some(self.tick);
        }
        for (sum, r) in [&mut self.port, &mut self.tip, &mut self.pen, &mut self.load]
            .into_iter()
            .zip([port, tip, pen, load])
        {
            sum.sent += r.sent;
            sum.back += r.back;
        }
        if crossings > 0 {
            self.first_ridge.get_or_insert(self.tick);
        }
        if self.first_side == 0 {
            self.first_side = first;
        }
        self.crossings += crossings;
        self.swept = self.swept.max(peak);
        self.energy_peak = self.energy_peak.max(highest);
        self.inspect(w.design(), x);
        self.check(w, x);
    }
    fn check(&mut self, w: &Machine, x: &World) {
        for ((before, after), work) in self
            .start
            .into_iter()
            .zip(stock(w, x))
            .zip([self.port, self.tip, self.pen, self.load])
        {
            self.error = self.error.max((after - before - work.net()).abs());
        }
        if self.tick % w.design().rate == 0 {
            self.error = self.error.max((x.energy(w.design()) - self.energy).abs());
        }
        assert!(
            self.error < 1e-8 && x.f().is_finite() && x.ink.q.is_finite() && x.output.q.is_finite()
        );
    }
    pub fn work(&self, x: &World) -> f64 {
        x.follower() - self.initial_f
    }
    pub fn max_work(&self) -> f64 {
        self.energy_peak - self.initial_f
    }
    pub fn stored(&self) -> bool {
        self.stable > 0
    }
    pub fn clean_gap(&self) -> bool {
        self.swept < 1. && self.max_work() < 0.5
    }
    pub fn finish(w: &Machine, x: &mut World) -> Self {
        let mut r = Self::start(w, x);
        for _ in 0..END * w.design().rate {
            r.advance(w, x);
        }
        r
    }
}
pub fn tick(t: Option<usize>) -> i64 {
    t.map_or(-1, |i| i as i64)
}
