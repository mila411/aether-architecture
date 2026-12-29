//! The pointer opens a friction clutch on its own flight. Both stops
//! empty into the same return guide. There is no memory of which stop
//! was struck beyond the remaining strain and the motion it generates.
use crate::{Load, Motion, Pointer, Rub, Shape, Transfer, Travel};
use aether_harp::Result;

#[derive(Debug, Clone, Copy)]
enum Arm {
    Lift(Pointer),
    Return(Motion),
}

#[derive(Debug, Clone, Copy)]
pub struct Flyback {
    arm: Arm,
    pub pads: Rub,
    sample_end: bool,
}
fn seated() -> Arm {
    Arm::Lift(Pointer::new(Shape::calibrated()).unwrap())
}
impl Flyback {
    pub fn new(pressure: f64, sample_end: bool) -> Result<Self> {
        Ok(Self {
            arm: seated(),
            pads: Rub::new(pressure)?,
            sample_end,
        })
    }
    pub fn open(self) -> bool {
        matches!(self.arm,Arm::Lift(p) if p.phase==Travel::Free)
    }
    pub fn motion(self) -> Motion {
        match self.arm {
            Arm::Lift(p) => p.motion,
            Arm::Return(y) => y,
        }
    }
    pub fn guide(self) -> &'static str {
        match self.arm {
            Arm::Return(_) => "return",
            Arm::Lift(p) if p.phase == Travel::Free => "flight",
            Arm::Lift(_) => "drive",
        }
    }
    pub fn at_rest(self) -> bool {
        matches!(self.arm,Arm::Lift(p) if p.phase==Travel::Driven && p.motion==Motion::default())
            && self.pads.quiet()
    }
    fn swing(&mut self, s: &mut [f64; 2], h: f64) -> Result<Transfer> {
        let g = Shape::calibrated();
        let omega = (g.stiffness / g.mass).sqrt();
        match &mut self.arm {
            Arm::Lift(p) => {
                let tr = p.advance(s, h)?;
                if let Some(hit) = tr.impact {
                    // Start the return right at impact. Both paths meet
                    // the seat a quarter-period later in continuous time.
                    self.arm = Arm::Return(p.motion.arc(omega, 0., h - hit.offset))
                }
                Ok(tr)
            }
            Arm::Return(y) => {
                let end = y.arc(omega, 0., h);
                if end.x > 0. {
                    *y = end;
                    return Ok(Transfer::default());
                }
                let time = (omega * y.x).atan2(-y.v) / omega;
                let heat = y.energy(g.mass, g.stiffness);
                self.arm = seated();
                let mut tr = if time < h {
                    self.swing(s, h - time)?
                } else {
                    Transfer::default()
                };
                tr.heat += heat;
                Ok(tr)
            }
        }
    }
}
impl Load for Flyback {
    fn energy(&self) -> f64 {
        let g = Shape::calibrated();
        self.motion().energy(g.mass, g.stiffness) + self.pads.energy()
    }
    fn advance(&mut self, s: &mut [f64; 2], h: f64) -> Result<Transfer> {
        let before = self.open();
        let mut tr = self.swing(s, h)?;
        let touch = if self.sample_end { self.open() } else { before };
        let friction = if touch {
            self.pads.advance(s, h)?
        } else {
            let mut coast = Rub::new(0.)?;
            coast.hands = self.pads.hands;
            let step = coast.advance(s, h)?;
            self.pads.hands = coast.hands;
            step
        };
        for (a, b) in tr.work.iter_mut().zip(friction.work) {
            *a += b
        }
        tr.heat += friction.heat;
        tr.stopped = friction.stopped;
        tr.seated = friction.seated;
        Ok(tr)
    }
}
