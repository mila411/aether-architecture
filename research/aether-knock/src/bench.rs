//! Experimental geometry and retrospective accounts. The optical reader
//! never receives any of these labels or times.
use crate::medium::{Contact, Law, Light, Line};
use crate::record::Sample;

#[derive(Clone, Copy, Debug)]
pub struct Drive {
    pub first: Light,
    /// Positive means the second mouth releases later.
    pub delay: i32,
    pub width: u32,
}
impl Drive {
    pub fn pair(a: f64) -> Self {
        Self {
            first: Light::new(a, a),
            delay: 0,
            width: 1,
        }
    }
    pub fn at(self, t: usize) -> Light {
        assert!(self.width > 0);
        let gain = 1. / f64::from(self.width).sqrt();
        let a = if self.delay < 0 {
            self.delay.unsigned_abs() as usize
        } else {
            0
        };
        let b = if self.delay > 0 {
            self.delay as usize
        } else {
            0
        };
        let pulse = |j: usize, x: f64| {
            if t >= j && t - j < (self.width as usize) {
                x * gain
            } else {
                0.
            }
        };
        Light::new(pulse(a, self.first.a), pulse(b, self.first.b))
    }
}

/// Follow the first paid site for one uninterrupted episode. A turn
/// requires net angular displacement, even if a contact reverses the rate.
#[derive(Default, Clone, Copy, Debug)]
pub struct Watch {
    pub paid: Option<usize>,
    pub born: Option<usize>,
    pub turned: Option<usize>,
    pub lost: Option<usize>,
    pub radiated: Option<usize>,
    pub first_deposit: f64,
    pub first_out: f64,
    pub rotation: f64,
    pub unlit_turn: bool,
    pub entry_turn: bool,
    pub peak: f64,
    extra_light: bool,
}
impl Watch {
    pub fn watch(&mut self, law: Law, t: usize, c: Contact) {
        let after = law.energy(c.after);
        self.peak = self.peak.max(after);
        if self.paid.is_none() && c.deposit() > 0. {
            self.paid = Some(t);
            self.first_deposit = c.deposit();
            self.first_out = c.out.energy();
        }
        if c.rays == Light::DARK && c.out != Light::DARK {
            self.radiated.get_or_insert(t);
        }
        if self.lost.is_some() {
            return;
        }
        if after <= law.stiffness {
            if self.born.is_some() {
                self.lost = Some(t);
            }
            return;
        }
        if self.born.is_none() {
            self.born = Some(t);
            self.entry_turn = c.turns().abs() >= 1.;
        } else if c.rays != Light::DARK {
            self.extra_light = true;
        }
        self.rotation += c.turns();
        if self.turned.is_none() && self.rotation.abs() >= 1. {
            self.turned = Some(t);
            self.unlit_turn = !self.extra_light;
        }
    }
}

#[derive(Debug)]
pub struct Survey {
    pub site: Option<usize>,
    pub count: usize,
    pub ties: usize,
    pub first: Watch,
    pub offered: f64,
    pub received: f64,
    pub present_at_return: bool,
    pub first_return: Option<usize>,
    pub bound: f64,
    pub flying: f64,
    pub error: f64,
}
pub fn survey(law: Law, bonds: usize, drive: Drive, steps: usize) -> Survey {
    let mut line = Line::new(bonds, law);
    let mut s = Survey {
        site: None,
        count: 0,
        ties: 0,
        first: Watch::default(),
        offered: 0.,
        received: 0.,
        present_at_return: false,
        first_return: None,
        bound: 0.,
        flying: 0.,
        error: 0.,
    };
    let mut seen = vec![false; bonds];
    for t in 0..steps {
        let x = drive.at(t);
        let y = line.observe(x, false, |i, c| {
            if !seen[i] && c.deposit() > 0. {
                seen[i] = true;
                s.count += 1;
                if s.site.is_none() {
                    s.site = Some(i);
                } else if s.first.paid == Some(t) {
                    s.ties += 1;
                }
            }
            if Some(i) == s.site {
                s.first.watch(law, t, c);
            }
        });
        s.offered += x.energy();
        s.received += y.energy();
        if y != Light::DARK && s.first_return.is_none() {
            s.first_return = Some(t);
            s.present_at_return = s
                .site
                .is_some_and(|i| law.energy(line.motion()[i - 1]) > law.stiffness);
        }
        s.bound = line.bound();
        s.flying = line.flying();
        s.error = s
            .error
            .max((s.offered - s.received - s.bound - s.flying).abs());
    }
    s
}

/// No access to the contact that produced a signal is required to make
/// the next offer. This runner lets the sender consult only its local past.
pub fn expose(
    line: &mut Line,
    slots: usize,
    mut send: impl FnMut(&[Sample]) -> Light,
) -> Vec<Sample> {
    let mut record = Vec::with_capacity(slots);
    for _ in 0..slots {
        let sent = send(&record);
        let got = line.step(sent);
        record.push(Sample { sent, got });
    }
    record
}
