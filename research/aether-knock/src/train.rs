//! Three independent lines coupled by one-way, one-slot optical links.
//! Interventions can only remove energy. The free run makes no decision.
use crate::bench::Watch;
use crate::medium::{Law, Light, Line};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cut {
    None,
    StopFirst,
    KeepFirst,
    Quench,
    EraseFirst,
    Intercept,
    Discharge,
    ReverseFirst,
}
#[derive(Clone, Debug)]
pub struct Stage {
    pub site: Option<usize>,
    pub watch: Watch,
    pub ever: usize,
    pub direction: i32,
    pub peak: f64,
    pub offered: f64,
    pub sent: f64,
    pub flying: f64,
    pub bound: f64,
    pub immediate: f64,
    pub first_light: Option<usize>,
    pub at_payment: f64,
    pub removed: f64,
}
impl Default for Stage {
    fn default() -> Self {
        Self {
            site: None,
            watch: Watch::default(),
            ever: 0,
            direction: 0,
            peak: 0.,
            offered: 0.,
            sent: 0.,
            flying: 0.,
            bound: 0.,
            immediate: 0.,
            first_light: None,
            at_payment: -1.,
            removed: 0.,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Train {
    pub stages: [Stage; 3],
    pub error: f64,
    pub pending: f64,
    pub lost: f64,
}
impl Train {
    pub fn complete(&self) -> bool {
        self.stages.iter().all(|s| s.watch.turned.is_some())
    }
    pub fn slow(&self) -> bool {
        self.complete() && self.stages.iter().all(|s| !s.watch.entry_turn)
    }
    pub fn in_order(&self) -> bool {
        self.complete()
            && self
                .stages
                .windows(2)
                .all(|s| s[0].watch.turned < s[1].watch.born)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub stage: usize,
    pub slot: usize,
    pub received: Light,
    pub exit: Light,
    pub centre: crate::medium::Contact,
    pub flying: f64,
    pub bound: f64,
    pub paid_sites: usize,
    pub turns: usize,
}

pub fn run(
    law: Law,
    x: f64,
    bonds: [usize; 3],
    slots: usize,
    cut: Cut,
    mut log: impl FnMut(Frame),
) -> Train {
    let mut lines = bonds.map(|k| Line::new(k, law));
    let mut seen = bonds.map(|k| vec![Watch::default(); k]);
    let mut stages: [Stage; 3] = Default::default();
    let mut wire = [Light::DARK; 3];
    let mut error = 0_f64;
    let mut total = 0.;
    let mut lost = 0.;
    for t in 0..slots {
        wire[0] = if t == 0 {
            Light::new(x, x)
        } else {
            Light::DARK
        };
        for j in (0..3).rev() {
            let st = &mut stages[j];
            let line = &mut lines[j];
            st.offered += wire[j].energy();
            let mut centre = Default::default();
            let clamp = (j == 1 && cut == Cut::Quench) || (j == 0 && cut == Cut::EraseFirst);
            let y = line.observe(wire[j], false, |i, c| {
                if i == bonds[j] / 2 {
                    centre = c;
                }
                let w = &mut seen[j][i];
                let mut seen_contact = c;
                if clamp
                    || (cut == Cut::Discharge && j == 1 && st.site.is_none() && c.deposit() > 0.)
                {
                    seen_contact.after = Default::default();
                }
                w.watch(law, t, seen_contact);
                if c.deposit() > 0. {
                    st.site.get_or_insert(i);
                }
                if Some(i) == st.site {
                    st.watch = *w;
                    if w.turned == Some(t) {
                        st.direction = if w.rotation > 0. { 1 } else { -1 };
                    }
                    st.peak = st.peak.max(w.rotation.abs());
                }
            });
            if st.watch.paid == Some(t) {
                st.at_payment = line.flying();
            }
            if j == 1 && st.watch.paid == Some(t) {
                let i = st.site.unwrap();
                match cut {
                    Cut::Intercept => st.removed += line.collect_pair(i),
                    Cut::Discharge => st.removed -= line.replace(i, Default::default()),
                    _ => {}
                }
            }
            if j == 0 && cut == Cut::ReverseFirst && st.watch.paid == Some(t) {
                let i = st.site.unwrap();
                let m = line.motion()[i - 1];
                // Retain speed, reverse both angular coordinates.
                assert_eq!(
                    line.replace(i, crate::medium::Rotor { q: -m.q, p: -m.p }),
                    0.
                );
                seen[j][i].rotation *= -1.;
                st.watch = seen[j][i];
            }
            if clamp {
                for i in 1..bonds[j] {
                    st.removed -= line.replace(i, Default::default());
                }
            }
            if y != Light::DARK && st.first_light.is_none() {
                st.first_light = Some(t);
                st.immediate = y.energy();
            }
            st.sent += y.energy();
            st.bound = line.bound();
            st.flying = line.flying();
            st.ever = seen[j].iter().filter(|w| w.turned.is_some()).count();
            error = error.max((st.offered - st.sent - st.removed - st.flying - st.bound).abs());
            log(Frame {
                stage: j,
                slot: t,
                received: wire[j],
                exit: y,
                centre,
                flying: st.flying,
                bound: st.bound,
                paid_sites: seen[j].iter().filter(|w| w.paid.is_some()).count(),
                turns: st.ever,
            });
            if j == 2 {
                total += y.energy();
                continue;
            }
            let block = j == 1
                && match cut {
                    Cut::StopFirst => st.first_light == Some(t),
                    Cut::KeepFirst => st.first_light != Some(t),
                    _ => false,
                };
            wire[j + 1] = if block {
                lost += y.energy();
                Light::DARK
            } else {
                y
            };
        }
        let books: f64 = stages.iter().map(|s| s.bound + s.flying + s.removed).sum();
        let between = wire[1].energy() + wire[2].energy();
        error = error.max((x * x - books - total - lost - between).abs());
    }
    Train {
        stages,
        error,
        pending: wire[1].energy() + wire[2].energy(),
        lost,
    }
}
