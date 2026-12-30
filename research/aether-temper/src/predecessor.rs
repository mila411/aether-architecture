//! Keep all three Lamella roads and their return waves. Only the
//! differential pad changes. Use its original units throughout.
use crate::{Head, Material, Result, MARK};
use aether_lamella::{
    bridge::{Bridge, Echo, Receiver},
    world::{Passage, World},
};

#[derive(Default, Clone, Copy, Debug)]
pub struct Pad {
    pub skin: f64,
    pub body: f64,
    pub flow: f64,
    pub dry: f64,
    pub drag: f64,
    pub first_change: f64,
    pub first_slide: usize,
    pub peak_ratio: f64,
    pub peak_offset: f64,
    pub peak_temperature: f64,
}
#[derive(Clone, Copy)]
pub struct Law {
    pub rate: f64,
    pub feedback: bool,
}
impl Law {
    fn material(self, b: &Bridge) -> Material {
        let m = b.load;
        let capacity = MARK.powi(2) / 8192.;
        Material {
            mass: m.mass,
            spring: m.spring,
            drag: m.damping,
            shear: m.pad,
            limit: m.limit,
            rate: self.rate,
            capacity,
            backing: 8. * capacity,
            conductance: capacity / 8.,
            faster: if self.feedback { 15. } else { 0. },
            weaker: if self.feedback { 3. } else { 0. },
        }
    }
    pub fn tick(self, w: &mut World, p: &mut Pad, t: usize) -> Result<Passage> {
        let m = self.material(&w.setup().bridge);
        m.validate()?;
        w.advance_with(|b, h, r, from| {
            if b.locked || b.z == 0. {
                return Err("need an attached free terminal");
            }
            let [x, y, c] = from;
            let old = Head {
                y: r.y,
                v: r.v,
                e: r.elastic,
                skin: p.skin,
                body: p.body,
            };
            let (new, paid) = m.solve(old, h, 2. * b.z * (x - y), b.z)?;
            *r = Receiver {
                y: new.y,
                v: new.v,
                elastic: new.e,
            };
            let to = [y + 0.5 * r.v, x - 0.5 * r.v, c];
            let flux = 2. * h * b.z * ((x - to[0]) * (x + to[0]) + (y - to[1]) * (y + to[1]));
            let residual = new.mechanical(m) - old.mechanical(m)
                + paid.flow_heat
                + paid.dry_heat
                + paid.drag_heat
                + paid.loss
                - paid.work;
            if !((flux - paid.work).abs() < 1e-18 && residual.abs() < 1e-18) {
                return Err("pad and arm exchange");
            }
            p.skin = new.skin;
            p.body = new.body;
            p.flow += paid.flow_heat;
            p.dry += paid.dry_heat;
            p.drag += paid.drag_heat;
            let travel = paid.slide + paid.creep;
            if p.first_change == 0. && travel != 0. {
                p.first_change = travel
            }
            if p.first_slide == 0 && paid.slide != 0. {
                p.first_slide = t
            }
            p.peak_offset = p.peak_offset.max(new.offset().abs());
            p.peak_ratio = p.peak_ratio.max(paid.force.abs() / paid.limit);
            p.peak_temperature = p.peak_temperature.max(p.skin / m.capacity);
            Ok(Echo {
                from,
                to,
                work: paid.work,
                viscous: paid.drag_heat,
                slip: travel,
                heat: paid.dry_heat + paid.flow_heat,
                loss: paid.loss,
                residual,
            })
        })
    }
}
