//! A retrospective score. A living apparatus never calls this module.
//! Positions, spring extensions and speeds in World are all that move.
use crate::{study::Watch, Design, Machine, Reader, World, END, TEMP};

pub fn candidates() -> impl Iterator<Item = Design> {
    let mut list = Vec::new();
    for ridge in [0.625, 0.875, 1.125, 1.375] {
        for lever in [0.25, 0.5, 0.75, 1.] {
            for omega in [0.5, 1., 1.5] {
                for ratio in [0.5, 1.] {
                    for freq in [0.25, 0.5] {
                        list.push(Design {
                            ridge,
                            lever,
                            omega,
                            reader: Some(Reader { ratio, omega: freq }),
                            ..Design::default()
                        });
                    }
                }
            }
        }
    }
    list.into_iter()
}

#[derive(Debug)]
pub struct Trace {
    pub watch: Watch,
    pub start_z: f64,
    pub first_z: i8,
    pub start_load: f64,
    pub gain: f64,
    pub peak_gain: f64,
    pub longest: usize,
    pub purchase: Option<usize>,
    pub bought: f64,
    pub strict: Option<usize>,
    pub at_end: bool,
    side: i8,
    same: usize,
}

fn outside(d: Design, x: &World) -> i8 {
    let Some(output) = d.reader.filter(|o| o.ratio > 0.) else {
        return 0;
    };
    let z = x.output_position(d);
    if z.abs() >= output.ratio * d.ridge {
        z.signum() as i8
    } else {
        0
    }
}

impl Trace {
    pub fn start(w: &Machine, x: &World) -> Self {
        let mut t = Self {
            watch: Watch::start(w, x),
            start_z: x.output_position(w.design()),
            first_z: 0,
            start_load: x.output.energy(),
            gain: 0.,
            peak_gain: 0.,
            longest: 0,
            purchase: None,
            bought: 0.,
            strict: None,
            at_end: false,
            side: 0,
            same: 0,
        };
        t.observe(w.design(), x);
        t
    }
    fn observe(&mut self, d: Design, x: &World) {
        let z = outside(d, x);
        if self.first_z == 0 {
            self.first_z = z;
        }
        self.gain = x.output.energy() - self.start_load;
        self.peak_gain = self.peak_gain.max(self.gain);
        let side = if z != 0 && z == x.side(d) && x.confined(d) && x.f().abs() < 1. {
            z
        } else {
            0
        };
        if side != self.side || side == 0 {
            self.same = 0;
        }
        self.side = side;
        if side != 0 {
            self.same += 1;
        }
        self.longest = self.longest.max(self.same);
        self.at_end = self.same > 4 * d.rate && self.gain >= TEMP;
        if self.at_end {
            let a = &self.watch;
            if self.purchase.is_none() {
                self.purchase = Some(a.tick);
                self.bought = self.gain;
            }
            if let (Some(mark), Some(ridge), Some(out)) = (a.first, a.first_ridge, a.reader_hit) {
                if 0 < mark
                    && mark < ridge
                    && ridge < out
                    && a.crossings == 1
                    && a.first_side == side
                    && self.first_z == side
                {
                    self.strict.get_or_insert(a.tick);
                }
            }
        }
    }
    pub fn advance(&mut self, w: &Machine, x: &mut World) {
        self.watch.advance(w, x);
        self.observe(w.design(), x);
    }
    pub fn finish(w: &Machine, x: &mut World) -> Self {
        let mut t = Self::start(w, x);
        for _ in 0..END * w.design().rate {
            t.advance(w, x);
        }
        t
    }
}

/// Setting 120, frozen on the sixteen fitting seeds in fit.csv.
pub fn selected() -> Design {
    Design {
        ridge: 1.125,
        lever: 0.75,
        omega: 0.5,
        reader: Some(Reader {
            ratio: 0.5,
            omega: 0.25,
        }),
        ..Design::default()
    }
}

/// For controls preserve the initial local strains and scaled speeds.
/// Where a support changes, absolute positions can consequently differ.
pub fn release(w: &Machine, seed: u64, treatment: &str, cold: bool) -> World {
    let d = w.design();
    let mut a = if cold {
        w.cold()
    } else {
        w.warm(seed, TEMP, true)
    };
    match treatment {
        "heat" => {
            assert!(!cold);
            a.line = d.line().unwrap().warm(seed, a.line.energy() + 20.);
            a
        }
        "plain" | "free" | "apart" => crate::study::write(w, &a, "like"),
        _ => crate::study::write(w, &a, treatment),
    }
}
pub fn treatment(d: Design, name: &str) -> Design {
    match name {
        "plain" => d.middle(),
        "free" => Design {
            reader: d.reader.map(|r| Reader { ratio: 0., ..r }),
            ..d
        },
        "apart" => d.detached(),
        "like" | "opposite" | "heat" | "blank" => d,
        _ => panic!("unsupported treatment"),
    }
}
