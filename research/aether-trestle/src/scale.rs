//! Two copies of a freely floating calibrator. Only the gap between
//! its two pointers is reported. The foot is a possible extra witness.
use crate::{bench::MARK, Contact, Mount, Site};
use aether_felt::Shoe;
use aether_harp::Result;

#[derive(Clone, Copy, Debug)]
pub enum Charge {
    Empty,
    Loaded,
}
impl Charge {
    pub fn name(self) -> &'static str {
        match self {
            Self::Empty => "rise",
            Self::Loaded => "fall",
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Scales {
    pub mount: Mount,
    pub initial: [Site; 2],
    pub state: [Site; 2],
    pub paid: [f64; 2],
    pub dry: [f64; 2],
    pub numerical: [f64; 2],
    port: Contact,
}
impl Scales {
    /// The same positions and equal total energy. Opposite impulses
    /// on the frame balance a stroke on either hand or scale.
    pub fn new(charge: Charge, stiffness: f64, rate: usize) -> Result<Self> {
        let (y, units, friction) = match charge {
            Charge::Empty => (0., 17., MARK),
            Charge::Loaded => (1.125 * MARK, -19., 2. * MARK),
        };
        let mount = Mount {
            foot: 8.,
            pair: Shoe {
                mass: [1.; 2],
                spring: [1., stiffness],
                link: 0.125,
                drag: [friction; 2],
            },
        };
        let port = Contact::new(mount, [0.; 3], rate)?;
        let a = units / 8388608.;
        let initial = [[9. * a, -a, -a], [a, -9. * a, a]].map(|v| Site {
            y: [y, -y],
            origin: 0.,
            v,
        });
        if !mount.admissible(initial[0].y) {
            return Err("unsupported initial strain");
        }
        let paid = initial.map(|s| mount.energy(s));
        Ok(Self {
            mount,
            initial,
            state: initial,
            paid,
            dry: [0.; 2],
            numerical: [0.; 2],
            port,
        })
    }
    pub fn advance(&mut self) -> Result<()> {
        for i in 0..2 {
            let ex = self.port.advance(&mut self.state[i], [0.; 3]);
            self.dry[i] += ex.dry;
            self.numerical[i] += ex.numerical;
            let residual =
                self.mount.energy(self.state[i]) + self.dry[i] + self.numerical[i] - self.paid[i];
            if !(residual.abs() < 1e-20
                && self.mount.momentum(self.state[i]).abs() < 1e-16
                && ex.force_error < 1e-16)
            {
                return Err("calibrator budget");
            }
        }
        Ok(())
    }
    pub fn held(self) -> bool {
        self.state
            .iter()
            .all(|&s| !s.sliding() && self.mount.admissible(s.y))
    }
}
