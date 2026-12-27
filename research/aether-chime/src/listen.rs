//! Invert the motion of the bearing from the right port. No laboratory
//! shot, remote trajectory, source table or arrival date enters this file.
use crate::{
    arm::{Light, STUB},
    end::{Body, End, Material},
    line::{power, Line},
    spacing, Result, COST, MARGIN, STROKE,
};
use aether_yoke::joint::Field;
use std::f64::consts::FRAC_PI_4;

/// Reconstruct net mechanical extraction without assuming continued
/// engagement. The observed end displacement supplies the mean velocity.
#[derive(Default, Clone, Copy, Debug)]
struct Balance {
    x: f64,
    v: f64,
    flux: f64,
}
impl Balance {
    fn accept(&mut self, load: End, h: f64, a: f64, b: f64) -> f64 {
        let u = a + b;
        self.x += h * u;
        self.v = 2. * u - self.v;
        self.flux += h * (a * a - b * b);
        match load {
            End::Fixed => self.flux,
            End::Moving(m) => {
                self.flux - 0.5 * (m.mass * self.v * self.v + m.stiffness * self.x * self.x)
            }
        }
    }
}

/// The reader assumes a bearing at rest, known round trips and both
/// materials. No assumption about where the remote resistance is routed.
#[derive(Clone, Copy, Debug)]
pub struct Calibration {
    pub inertia: f64,
    pub drag: f64,
    pub right_trip: f64,
    pub left_trip: f64,
    pub load: End,
    pub muffler: End,
}
impl Default for Calibration {
    fn default() -> Self {
        Self {
            inertia: 0.002,
            drag: 0.1,
            right_trip: 1.,
            left_trip: 1.,
            load: End::new(0.125, 0.25, 2.),
            muffler: End::new(0.125, 0.25, 12.),
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct InverseEnd {
    m: Material,
    position: f64,
    speed: f64,
}
impl InverseEnd {
    fn new(end: End) -> Result<Option<Self>> {
        end.validate()?;
        if end == End::MATCHED {
            return Ok(None);
        }
        match end {
            End::Moving(m) if m.mass > 0. && m.resistance >= 1. => Ok(Some(Self {
                m,
                position: 0.,
                speed: 0.,
            })),
            _ => Err("unsupported inverse termination"),
        }
    }
    /// Substituting a = u - b in the end equation changes 1+c to c-1.
    fn incident(&mut self, b: f64, h: f64) -> f64 {
        let m = self.m;
        let u = (2. * m.mass * self.speed - h * (2. * b + m.stiffness * self.position))
            / (2. * m.mass + h * (m.resistance - 1. + 0.5 * h * m.stiffness));
        self.speed = 2. * u - self.speed;
        self.position += h * u;
        u - b
    }
}
#[derive(Clone, Copy, Debug)]
struct InverseJoint {
    y: Field,
    speed: f64,
    theta: f64,
}
impl InverseJoint {
    /// F_L = -tan(theta_mid) F_R. Eliminate the unobserved slider
    /// using Y_R = sin(theta) X. Solve for one midpoint angular speed.
    fn step(
        &mut self,
        spec: Calibration,
        h: f64,
        sent: Field,
        received: Field,
    ) -> Result<(Field, Field)> {
        let v: Field = std::array::from_fn(|i| sent[i] + received[i]);
        let f: Field = std::array::from_fn(|i| sent[i] - received[i]);
        let y: Field = std::array::from_fn(|i| self.y[i] + h * v[i]);
        let mut w = self.speed;
        let sin = self.theta.sin();
        for _ in 0..32 {
            let half = 0.5 * h * w;
            let theta = self.theta + 2. * half;
            let sin_next = theta.sin();
            let (s, c) = (self.theta + half).sin_cos();
            if !(half.abs() < 0.25
                && sin.abs() > 1e-5
                && sin_next.abs() > 1e-5
                && s.abs() > 1e-5
                && c.abs() > 1e-5
                && sin * sin_next > 0.
                && self.theta.cos() * theta.cos() > 0.)
            {
                return Err("lost projection");
            }
            let sinc = if half == 0. { 1. } else { half.sin() / half };
            let z: Field =
                std::array::from_fn(|i| 0.5 * sinc * (self.y[i] / sin + y[i] / sin_next));
            let torque = z.iter().zip(f).map(|(q, p)| q * p).sum::<f64>() / c;
            let next =
                (2. * spec.inertia * self.speed + h * torque) / (2. * spec.inertia + h * spec.drag);
            if (next - w).abs() <= 4e-14 * (1. + w.abs()) {
                let left_v: Field = std::array::from_fn(|i| (c * v[i] - w * z[i]) / s);
                let left_a: Field = std::array::from_fn(|i| 0.5 * (left_v[i] - s * f[i] / c));
                let left_b: Field = std::array::from_fn(|i| left_v[i] - left_a[i]);
                if !(0.0..=128.).contains(&(power(left_a) + power(sent))) {
                    return Err("outside calibrated range");
                }
                *self = Self {
                    y,
                    theta,
                    speed: 2. * w - self.speed,
                };
                return Ok((left_a, left_b));
            }
            w = next;
        }
        Err("inverse iteration failed")
    }
}

#[derive(Default, Clone, Copy, Debug)]
pub struct Estimate {
    /// Incident at and returned by the far spring load on the same strip.
    pub contact: [f64; 2],
    pub theta: f64,
    /// Reconstructed energy in the returning wave, never credited as work.
    pub reflected: f64,
    /// Resistance work *if* the load remains engaged.
    pub engaged: f64,
    /// Squared deviation of the return from a continuously engaged load.
    pub mismatch: f64,
    /// Report expenditure recovered from the returning stub field.
    pub bill: Option<f64>,
    pub travel: Option<f64>,
    pub peak_defect: f64,
    /// Absolute disagreement of the two bill meters, in shaft units.
    pub discrepancy: f64,
    /// Measured net extraction at the latest visible far contact.
    pub removed: f64,
    /// Extraction delayed to coincide with the visible bill.
    pub aligned: f64,
    pub released: f64,
}
/// A cumulative squared discrepancy, in energy units.
pub const DETECT: f64 = 1e-6;
impl Estimate {
    pub fn change(self) -> bool {
        self.mismatch >= DETECT
    }
    /// Predicted shaft without discharge *under the shaft contract*.
    /// Removing the third polarization leaves the lamp drive unchanged.
    pub fn without(self) -> Option<f64> {
        Some(self.bill? * STROKE / COST - self.aligned * STROKE / (STROKE + COST))
    }
    pub fn necessary(self) -> bool {
        self.paid()
            && self.travel.is_some_and(|v| v >= COST)
            && self.peak_defect <= 1e-7
            && self.released > 0.
            && self.aligned > 0.
            && self
                .without()
                .is_some_and(|base| (0.0..STROKE - MARGIN).contains(&base))
    }
    /// Exploratory second reader. Charge every disagreement to the
    /// work budget, without allowing opposite signs to cancel. This is
    /// a consistency test. Shared bias can still fool both estimates.
    pub fn budget(self) -> bool {
        let (Some(bill), Some(travel), Some(base)) = (self.bill, self.travel, self.without())
        else {
            return false;
        };
        let gap = self.discrepancy;
        self.released > 0.
            && self.aligned > 0.
            && gap < MARGIN
            && bill.min(travel) * STROKE / COST - gap >= STROKE
            && base >= gap
            && base + gap < STROKE - MARGIN
    }
    pub fn paid(self) -> bool {
        self.bill.is_some_and(|b| b >= COST)
    }
}
pub struct Reader {
    h: f64,
    spec: Calibration,
    own: Line<3>,
    far: Line<1>,
    joint: InverseJoint,
    engaged: Body,
    stub: Option<[InverseEnd; 2]>,
    reading: Estimate,
    balance: Balance,
    align: Line<1>,
}
impl Reader {
    pub fn new(n: usize, spec: Calibration) -> Result<Self> {
        if !((1e-6..=100.).contains(&spec.inertia) && (0.0..=100.).contains(&spec.drag)) {
            return Err("invalid bearing calibration");
        }
        let stub = InverseEnd::new(spec.muffler)?.map(|e| [e; 2]);
        let zero = stub.map(|_| 0.);
        Ok(Self {
            h: spacing(n)?,
            spec,
            own: Line::new(n, spec.right_trip)?,
            far: Line::new(n, spec.left_trip)?,
            joint: InverseJoint {
                theta: FRAC_PI_4,
                speed: 0.,
                y: [0.; 3],
            },
            engaged: spec.load.at_rest()?,
            stub,
            balance: Balance::default(),
            align: Line::new(n, 2. * STUB)?,
            reading: Estimate {
                theta: FRAC_PI_4,
                bill: zero,
                travel: zero,
                ..Estimate::default()
            },
        })
    }
    pub fn hear(&mut self, light: Light) -> Result<Estimate> {
        if !light.channels().iter().all(|a| a.abs() <= 64.) {
            return Err("invalid local light");
        }
        let h = self.h;
        let (incoming, outgoing) =
            self.joint
                .step(self.spec, h, self.own.arriving(), light.received)?;
        let [a] = self.far.arriving();
        let b = incoming[2];
        let predicted = self.engaged.accept(a, h)?;
        self.own.send(light.sent);
        self.far.send([outgoing[2]]);
        let r = &mut self.reading;
        r.contact = [a, b];
        r.released += h * light.sent[2] * light.sent[2];
        r.removed = self.balance.accept(self.spec.load, h, a, b);
        [r.aligned] = self.align.arriving();
        self.align.send([r.removed]);
        r.theta = self.joint.theta;
        r.reflected += h * b * b;
        if let End::Moving(m) = self.spec.load {
            r.engaged += h * m.resistance * (a + b).powi(2);
        }
        r.mismatch += h * (b - predicted.outgoing).powi(2);
        if let Some(ref mut ends) = self.stub {
            let bill = [
                ends[0].incident(incoming[0], h),
                ends[1].incident(incoming[1], h),
            ];
            let dose = power(bill);
            if !(0.0..=2.).contains(&dose) {
                return Err("inverse report out of range");
            }
            let difference = (bill[0] - dose).abs();
            r.peak_defect = r.peak_defect.max(difference);
            r.discrepancy += h * difference * STROKE / COST;
            *r.bill.as_mut().ok_or("missing report meter")? += h * dose;
            *r.travel.as_mut().ok_or("missing travel meter")? += h * bill[0];
        }
        Ok(*r)
    }
}
