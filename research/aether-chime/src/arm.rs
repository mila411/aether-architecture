//! One returning arm. The instrument consumes current strips. Dates,
//! energy bounds and truth about the remote stroke belong to the lab.
use crate::{
    drive::Lamps,
    end::{Body, End},
    line::{power, Line},
    Result, COST, MARGIN, STROKE,
};
use aether_yoke::joint::{Bearing, Field, Joint};

pub const LIGHT: Bearing = Bearing::Free {
    inertia: 0.001,
    drag: 0.001,
};
pub const STUB: f64 = 0.125;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Route {
    /// The resistance pays the report fee and drives the far shaft.
    Shaft,
    /// The resistance heats a separate bath. Only lamp work pays a fee.
    Heat,
    /// The same fee is paid, but the remaining resistance work heats a bath.
    Idle,
    /// Drop the resistance on the first whole strip after a stroke.
    Clutch,
}
#[derive(Clone, Copy, Debug)]
pub struct Arm {
    pub load: End,
    pub muffler: End,
    pub route: Route,
    pub release: bool,
    pub bearing: Bearing,
}
impl Default for Arm {
    fn default() -> Self {
        Self {
            load: End::MATCHED,
            muffler: End::MATCHED,
            route: Route::Shaft,
            release: true,
            bearing: LIGHT,
        }
    }
}

/// Same moving spring load as the two-catch experiment. The left
/// report still vanishes into a matched termination.
pub fn quiet() -> Arm {
    Arm {
        load: crate::duet::LOAD,
        ..Arm::default()
    }
}
/// Both hidden contacts now have mass and stiffness.
pub fn sounding() -> Arm {
    Arm {
        muffler: crate::duet::LOAD,
        ..quiet()
    }
}
/// A calibration selected away from vanishing geometric projections.
pub fn tuned() -> Arm {
    Arm {
        muffler: End::new(0.125, 0.25, 12.),
        bearing: Bearing::Free {
            inertia: 0.002,
            drag: 0.1,
        },
        ..quiet()
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Light {
    pub sent: Field,
    pub received: Field,
}
impl Light {
    pub fn channels(self) -> [f64; 6] {
        let [a, b, c] = self.sent;
        let [x, y, z] = self.received;
        [a, b, c, x, y, z]
    }
    pub fn same(self, other: Self) -> bool {
        self.channels().map(f64::to_bits) == other.channels().map(f64::to_bits)
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Hands {
    pub shaft: [f64; 2],
    pub stroke: [Option<f64>; 2],
    pub bill: [f64; 2],
    pub dose: [f64; 2],
    pub closure: Option<f64>,
    pub caught: f64,
    pub held: f64,
    pub waste: f64,
    pub spring_in: f64,
    pub spring_back: f64,
    pub spring_read: f64,
    pub first_answer: Option<f64>,
    pub first_read: Option<f64>,
    pub report_back: f64,
}
#[derive(Clone, Copy, Debug)]
pub struct Post {
    pub hands: Hands,
    pub load: Body,
    pub mufflers: [Body; 2],
    pub joint: Joint,
    pub flight: f64,
    pub stub: f64,
    pub input: [f64; 2],
    pub reserve: f64,
    pub peak: f64,
    pub min_projection: f64,
    spec: Arm,
}
impl Post {
    pub fn stored(&self) -> f64 {
        self.flight
            + self.stub
            + self.joint.kinetic()
            + self.load.stored()
            + self.mufflers.iter().map(|b| b.stored()).sum::<f64>()
            + self.hands.held
    }
    pub fn spent(&self) -> f64 {
        let a = self.hands;
        a.shaft[0] + a.shaft[1] - a.caught
            + a.waste
            + a.dose[0]
            + a.dose[1]
            + a.spring_read
            + self.mufflers.iter().map(|b| b.removed()).sum::<f64>()
            + self.joint.heat()
    }
    pub fn residual(&self) -> f64 {
        self.input.iter().sum::<f64>() - self.stored() - self.spent()
    }
    /// Until closure, the caught surplus cannot illuminate the shutter.
    /// Give the shutter all remaining light, strain, spin and lamp reserve.
    pub fn blocked(&self) -> bool {
        self.hands.closure.is_none()
            && self.hands.dose[1] + self.stored() - self.hands.held + self.reserve < COST - MARGIN
    }
    /// The right hand is the only source for the initially empty third
    /// polarization. A turning joint cannot populate an empty slider.
    pub fn upper(&self) -> f64 {
        if matches!(self.spec.route, Route::Heat | Route::Idle)
            || !self.spec.release
            || self.blocked()
            || matches!(
                self.spec.load,
                End::Fixed | End::Moving(crate::end::Material { resistance: 0., .. })
            )
        {
            self.hands.shaft[0] + self.reserve
        } else {
            self.hands.shaft[0] + self.reserve + self.stored()
        }
    }
    pub fn outcome(&self) -> Option<bool> {
        if self.hands.shaft[0] > STROKE + MARGIN {
            Some(true)
        } else if self.upper() < STROKE - MARGIN {
            Some(false)
        } else {
            None
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Strip {
    pub right: Light,
    pub left: Light,
    pub hands: Hands,
    pub theta: f64,
    pub load: Body,
    pub velocity: f64,
}
fn pay(energy: f64, h: f64) -> Result<([f64; 2], f64)> {
    let b = energy * COST / (h * (STROKE + COST));
    if !(0.0..=1.).contains(&b) {
        return Err("report saturated");
    }
    Ok(([b, (b * (1. - b)).sqrt()], energy - h * b))
}
fn crossing(t: f64, h: f64, old: f64, step: f64, price: f64) -> Option<f64> {
    (old < price && old + step >= price && step > 0.)
        .then(|| t + h * ((price - old) / step).min(1.))
}
impl Hands {
    fn earn(&mut self, i: usize, t: f64, h: f64, kept: f64, report: [f64; 2]) {
        if self.stroke[i].is_none() {
            self.stroke[i] = crossing(t, h, self.shaft[i], kept, STROKE);
        }
        self.shaft[i] += kept;
        self.bill[i] += h * power(report);
    }
    fn right(
        &mut self,
        t: f64,
        h: f64,
        raw: f64,
        [x, y, z]: Field,
        release: bool,
    ) -> Result<Field> {
        let (bill, kept) = pay(raw, h)?;
        let dose = h * (x * x + y * y);
        let mut sent = 0.;
        if self.closure.is_none() {
            self.closure = crossing(t, h, self.dose[1], dose, COST);
            let until = self
                .closure
                .map_or(1., |_| ((COST - self.dose[1]) / dose).clamp(0., 1.));
            let before = self.shaft[1] - STROKE;
            let saved = ((before + kept * until).max(0.) - before.max(0.)).max(0.);
            self.caught += saved;
            self.held += saved;
        } else if release {
            let light = -self.held * (-2. * h).exp_m1();
            self.held -= light;
            sent = (light / h).sqrt();
        }
        self.earn(1, t, h, kept, bill);
        self.dose[1] += dose;
        self.spring_read += h * z * z;
        if z != 0. {
            self.first_read.get_or_insert(t);
        }
        Ok([bill[0], bill[1], sent])
    }
}
impl Arm {
    /// The observer receives a copy after both hands have advanced.
    /// No value flows from the audit callback into either hand.
    pub fn run(self, lamps: &Lamps, mut audit: impl FnMut(usize, Strip)) -> Result<Post> {
        self.stream(lamps, |i, s| {
            audit(i, s);
            Ok(())
        })
    }
    pub fn stream(
        self,
        lamps: &Lamps,
        mut record: impl FnMut(usize, Strip) -> Result<()>,
    ) -> Result<Post> {
        let n = lamps.mesh();
        let h = 1. / n as f64;
        let mut up = [Line::new(n, 0.625)?, Line::new(n, 0.375)?];
        let mut down = [Line::new(n, 0.375)?, Line::new(n, 0.625)?];
        let mut out = Line::<2>::new(n, STUB)?;
        let mut back = Line::<2>::new(n, STUB)?;
        let mut load = self.load.at_rest()?;
        let mut mufflers = [self.muffler.at_rest()?; 2];
        let mut joint = self.bearing.start()?;
        let mut hands = Hands::default();
        let mut peak = lamps.error;
        let mut min_projection: f64 = 1.;
        for (i, &[l, r]) in lamps.strips().iter().enumerate() {
            let t = i as f64 * h;
            let sc = joint.scatter([up[0].arriving(), up[1].arriving()], h)?;
            let (s, c) = joint.angle().sin_cos();
            min_projection = min_projection.min(s.abs()).min(c.abs());
            peak = peak.max(sc.residual.abs()).max(sc.chord_error);
            let [a, b] = [down[0].arriving(), down[1].arriving()];
            let right = hands.right(t, h, r, b, self.release)?;
            let [x, y, z] = a;
            hands.dose[0] += h * (x * x + y * y);
            hands.spring_in += h * z * z;
            let reaction = load.accept(z, h)?;
            peak = peak.max(reaction.residual.abs());
            let reflected = reaction.outgoing;
            if reflected != 0. {
                hands.first_answer.get_or_insert(t);
            }
            hands.spring_back += h * reflected * reflected;

            let removed = reaction.removed;
            let taxed = if self.route == Route::Heat {
                l
            } else {
                l + removed
            };
            let (bill, credit) = pay(taxed, h)?;
            let waste = match self.route {
                Route::Idle => removed * STROKE / (STROKE + COST),
                Route::Heat => removed,
                _ => 0.,
            };
            hands.waste += waste;
            hands.earn(
                0,
                t,
                h,
                credit - if self.route == Route::Idle { waste } else { 0. },
                bill,
            );
            if self.route == Route::Clutch && hands.stroke[0].is_some() {
                load.uncouple();
            }

            let mut returning = [0.; 2];
            for (j, wave) in out.arriving().into_iter().enumerate() {
                let answer = mufflers[j].accept(wave, h)?;
                peak = peak.max(answer.residual.abs());
                returning[j] = answer.outgoing;
                hands.report_back += h * answer.outgoing.powi(2);
            }
            let [u, v] = back.arriving();
            let left = [u, v, reflected];
            out.send(bill);
            back.send(returning);
            up[0].send(left);
            up[1].send(right);
            down[0].send(sc.out[0]);
            down[1].send(sc.out[1]);
            record(
                i,
                Strip {
                    right: Light {
                        sent: right,
                        received: b,
                    },
                    left: Light {
                        sent: left,
                        received: a,
                    },
                    hands,
                    theta: joint.angle(),
                    load,
                    velocity: reaction.velocity,
                },
            )?;
        }
        let post = Post {
            hands,
            load,
            mufflers,
            joint,
            flight: up.iter().chain(&down).map(Line::energy).sum(),
            stub: out.energy() + back.energy(),
            input: lamps.energy,
            reserve: lamps.reserve,
            peak,
            min_projection,
            spec: self,
        };
        if !(post.residual().abs() < 1e-9 && peak < 1e-8) {
            return Err("post balance failed");
        }
        Ok(post)
    }
    pub fn record(self, lamps: &Lamps) -> Result<(Post, Vec<Light>)> {
        let mut film = Vec::with_capacity(lamps.strips().len());
        let post = self.run(lamps, |_, s| film.push(s.right))?;
        Ok((post, film))
    }
}
