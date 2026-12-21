//! Move the difference in cause *outside* the whole local apparatus.
use super::*;
use aether_accord::eye::{compare, Visit};
use aether_vigil::{lab::packet, optics::Spring};
use std::f64::consts::FRAC_1_SQRT_2 as S;

struct Site {
    lamp: Spring,
    paths: Circuit,
    eye: Witness,
    return_link: Guide,
}
impl Site {
    fn energy(&self) -> f64 {
        self.lamp.energy()
            + self.paths.energy()
            + self.eye.motion.energy()
            + self.return_link.energy()
    }
    fn same(&self, b: &Self) -> bool {
        self.lamp.u == b.lamp.u
            && self.lamp.v == b.lamp.v
            && self.paths == b.paths
            && self.eye.motion == b.eye.motion
            && self.return_link == b.return_link
    }
    fn contact(&mut self, front: Ray, inlet: Ray, closed: bool) -> (Ray, Visit, f64) {
        let (drive, d1) = front.mix(self.return_link.exit(), 0.5);
        let (light, d2) = self.lamp.contact(drive, 1. / 64.);
        let r = self.paths.contact([inlet, light * S]);
        let v = compare(&mut self.eye, r.arms[0], r.arms[1]);
        let mut spill = d1.energy() + d2.energy() + r.heat + r.dump + v.loss();
        if !closed {
            spill += v.body.report.energy();
        }
        self.return_link
            .advance(if closed { v.body.report } else { DARK });
        (light * S, v, spill)
    }
}

struct Scene {
    site: Site,
    remote: Spring,
    transit: Guide,
    book: Audit,
}
impl Scene {
    fn new(cells: usize) -> Self {
        Self {
            site: Site {
                lamp: Spring::default(),
                paths: Circuit::default(),
                eye: Witness::default(),
                return_link: Guide::new(3),
            },
            remote: Spring::default(),
            transit: Guide::new(cells),
            book: Audit::default(),
        }
    }
    fn energy(&self) -> f64 {
        self.site.energy() + self.remote.energy() + self.transit.energy()
    }
    fn advance(&mut self, own: Ray, away: Option<Ray>, closed: bool) -> (Ray, Visit) {
        let before = self.energy();
        let inlet = self.transit.exit();
        let (sent, v, mut spill) = self.site.contact(own, inlet, closed);
        let mut input = own.energy();
        let travelling = if let Some(f) = away {
            input += f.energy();
            let (leak, dump) = self.remote.contact(f.mix(DARK, 0.5).0, 1. / 64.);
            spill += sent.energy() + f.energy() * 0.5 + dump.energy() + leak.energy() * 0.5;
            leak * S
        } else {
            sent
        };
        self.transit.advance(travelling);
        self.book.book(before, input, self.energy(), spill);
        (inlet, v)
    }
}

pub fn boundary() {
    println!("long,short,drive,gap,active,offset,count,first_report,first_inlet,local_changes,field_changes,action_changes,received_d,received_n,delta_q,input_d,input_n,error");
    let short = 3;
    for long in [13, 24, 48] {
        for drive in [1., 4., 8., 16.] {
            for gap in [1, 4, 13] {
                for active in [false, true] {
                    for offset in [0, 1] {
                        let (mut d, mut n) = (Scene::new(long), Scene::new(short));
                        let (mut pulse, mut first) = (None, None);
                        let (mut local, mut field, mut actions) = (0, 0, 0);
                        let (mut e, mut f, mut q) = (0., 0., 0f64);
                        for j in 1..=384 {
                            let x = packet(j, 1, gap, H, V.turn(1.)) * drive;
                            let y =
                                packet(j, 1 + long - short + offset, gap, H, V.turn(1.)) * drive;
                            let (a, v) = d.advance(x, None, active);
                            let (b, w) = n.advance(x, Some(y), active);
                            e += a.energy();
                            f += b.energy();
                            if v.body.report != DARK || w.body.report != DARK {
                                pulse.get_or_insert(j);
                            }
                            if a != b {
                                first.get_or_insert(j);
                            }
                            local += (!d.site.same(&n.site) || v != w || a != b) as usize;
                            field += (v.difference != w.difference) as usize;
                            actions += (v.effect() != w.effect()) as usize;
                            q = q.max((d.site.paths.paths[0].q - n.site.paths.paths[0].q).abs());
                        }
                        let cell = |v: Option<usize>| v.map(|i| i.to_string()).unwrap_or_default();
                        println!("{long},{short},{drive},{gap},{},{offset},384,{},{},{local},{field},{actions},{e},{f},{q},{},{},{}",active as u8,cell(pulse),cell(first),d.book.input,n.book.input,d.book.peak.max(n.book.peak));
                    }
                }
            }
        }
    }
}
