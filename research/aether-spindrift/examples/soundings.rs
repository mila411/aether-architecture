#![forbid(unsafe_code)]
//! Laboratory records. No tracking variable here is accessible to a site.
use aether_spindrift::*;
const N: usize = 32;
fn flash(a: f64) -> Beam {
    Beam::new(H * a.abs(), a < 0.)
}
fn bit(b: bool) -> u8 {
    u8::from(b)
}

#[derive(Default)]
struct Frame {
    start: State,
    end: State,
    input: f64,
    light: f64,
    reflection: f64,
    absorbed: f64,
    work: f64,
    immediate: f64,
    paid: usize,
    active: usize,
    peak: f64,
    landed: u64,
    delta: f64,
    waste: f64,
    drift: f64,
    removed: f64,
}
struct Lab {
    initial: State,
    input: f64,
    out: f64,
    jobs: usize,
    deposited: u64,
    error: f64,
    quench: bool,
}
impl Lab {
    fn new(s: &Sheet) -> Self {
        Self {
            initial: s.state(),
            input: 0.,
            out: 0.,
            jobs: 0,
            deposited: 0,
            error: 0.,
            quench: false,
        }
    }
    fn tick(
        &mut self,
        s: &mut Sheet,
        front: impl Fn(usize) -> (Beam, bool),
        mut watch: impl FnMut(usize, Event),
        mut read: impl FnMut(usize, Impact),
    ) -> Frame {
        let mut f = Frame {
            start: s.state(),
            ..Frame::default()
        };
        s.illuminate(&front, |i, e| {
            f.input += front(i).0.ray.energy();
            f.light += e.light.power();
            f.reflection += e.reflected.energy();
            f.absorbed += e.dump;
            f.work += e.work;
            f.immediate += e.recoil;
            f.peak = f.peak.max(e.offer);
            f.paid += usize::from(e.paid());
            f.active += usize::from(e.active);
            watch(i, e)
        });
        if self.quench {
            f.removed = drain(s);
        }
        s.transport(|i, k| {
            f.landed += k.amount;
            f.delta += k.gain();
            f.waste += k.heat;
            read(i, k)
        });
        f.end = s.state();
        self.jobs += f.paid;
        self.input += f.input;
        self.out += f.reflection + f.light;
        self.deposited += f.landed;
        let global = (self.initial.energy() + self.input - self.out - f.end.energy()).abs();
        f.drift = (f.start.energy() + f.input - f.light - f.reflection - f.end.energy()).abs();
        self.error = self.error.max(global).max(f.drift);
        assert!(self.error <= 1e-10 * (1. + self.input + self.initial.energy()));
        assert_eq!(f.end.amount(), self.initial.amount());
        assert_eq!(f.end.momentum, self.initial.momentum);
        assert_eq!(
            f.start.flying + DOSE * f.paid as u64,
            f.end.flying + f.landed
        );
        assert!((f.delta + f.waste - s.law().kinetic(f.landed)).abs() <= 1e-10 * (1. + f.waste));
        f
    }
}
fn single(n: usize, law: Law, distributed: bool) -> Sheet {
    let mut s = Sheet::new(n, law, if distributed { DOSE } else { 0 });
    s.sites[0].loose = DOSE;
    s
}
fn drain(s: &mut Sheet) -> f64 {
    let value = s.state().motion;
    for v in &mut s.sites {
        v.heat += v.motion.energy();
        v.motion = Motion::default();
    }
    value
}

#[path = "soundings/comb.rs"]
mod comb;
#[path = "soundings/first.rs"]
mod first;
#[path = "soundings/focus.rs"]
mod focus;
#[path = "soundings/lag.rs"]
mod lag;
#[path = "soundings/late.rs"]
mod late;
#[path = "soundings/pair.rs"]
mod pair;
#[path = "soundings/recurrence.rs"]
mod recurrence;
#[path = "soundings/tracks.rs"]
mod tracks;
fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("flights") => first::flights(),
        Some("witness") => first::witness(),
        Some("returns") => recurrence::returns(),
        Some("delayed") => recurrence::delayed(),
        Some("focus") => focus::focus(),
        Some("meetings") => pair::meetings(),
        Some("swaps") => pair::swaps(),
        Some("masks") => comb::masks(),
        Some("blind") => lag::blind(),
        Some("separation") => lag::separation(),
        Some("tracks") => tracks::tracks(),
        Some("visibility") => lag::visibility(),
        Some("remains") => lag::remains(),
        Some("reread") => late::reread(),
        Some("horizon") => lag::horizon(),
        _ => {
            eprintln!("choose a record from docs/spindrift");
            std::process::exit(2)
        }
    }
}
