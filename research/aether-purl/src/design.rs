//! The twelve pairs chosen by the search. No selection is made here.
use crate::{
    lab::{thermal, Ring},
    press::{turn, Mode},
};

#[derive(Clone, Copy, Debug)]
pub struct Setting {
    pub seed: u64,
    pub i: usize,
    pub j: usize,
    pub side: i8,
    pub direction: i8,
    pub mode: Mode,
    pub turns: usize,
}
impl Setting {
    const fn new(
        seed: u64,
        i: usize,
        j: usize,
        side: i8,
        direction: i8,
        mode: Mode,
        turns: usize,
    ) -> Self {
        Self {
            seed,
            i,
            j,
            side,
            direction,
            mode,
            turns,
        }
    }
    pub fn for_seed(seed: u64) -> Option<Self> {
        SETTINGS.into_iter().find(|x| x.seed == seed)
    }
    pub fn prepare(self, extra: u64, bits: u32) -> (Self, [Ring; 2]) {
        self.scaled(extra, bits, 1.)
    }
    /// Change only the amplitude of a fixed disturbance before turning.
    pub fn scaled(self, extra: u64, bits: u32, amplitude: f64) -> (Self, [Ring; 2]) {
        assert!(bits <= 24 && (0.0..=1.).contains(&amplitude));
        let mut w = thermal::<16>(self.seed, 1.);
        let n = if bits == 0 { 0 } else { (extra % 16) as usize };
        if bits != 0 {
            let h = thermal::<16>(extra, 1. / (1u64 << bits) as f64);
            for i in 0..16 {
                let (p, q) = (&mut w.line.0[i], h.line.0[i]);
                p.x += amplitude * q.x;
                p.y += amplitude * q.y;
                p.a += amplitude * q.a;
                p.b += amplitude * q.b;
                w.wave[i].r += amplitude * h.wave[i].r;
                w.wave[i].p += amplitude * h.wave[i].p;
            }
        }
        let b = turn(w, self.i, self.mode, self.turns);
        assert_eq!(w.local(self.j), b.local(self.j));
        assert!((w.energy() - b.energy()).abs() < 1e-11);
        (
            Self {
                i: (self.i + n) % 16,
                j: (self.j + n) % 16,
                ..self
            },
            [w.rotated(n), b.rotated(n)],
        )
    }
}
pub const SETTINGS: [Setting; 12] = [
    Setting::new(915, 4, 9, -1, 1, Mode::Axial, 6),
    Setting::new(18, 12, 4, -1, 1, Mode::Axial, 28),
    Setting::new(514, 4, 1, 1, 1, Mode::Axial, 5),
    Setting::new(976, 9, 1, 1, 1, Mode::Axial, 13),
    Setting::new(140, 14, 2, -1, 1, Mode::Axial, 1),
    Setting::new(677, 2, 5, 1, 1, Mode::Light, 29),
    Setting::new(1118, 2, 14, -1, -1, Mode::Third, 6),
    Setting::new(1815, 6, 2, -1, -1, Mode::Light, 14),
    Setting::new(91, 1, 10, -1, -1, Mode::Light, 19),
    Setting::new(898, 11, 0, 1, -1, Mode::Axial, 19),
    Setting::new(1015, 6, 3, -1, -1, Mode::Axial, 26),
    Setting::new(80, 2, 6, 1, -1, Mode::Axial, 1),
];
