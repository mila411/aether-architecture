use super::{challenge::pulse, *};
use aether_vigil::optics::Spring;
use std::f64::consts::FRAC_1_SQRT_2 as S;

#[derive(Clone, Default)]
struct Eye {
    paths: Circuit,
    springs: [Spring; 2],
    leak: Light,
}
impl Eye {
    fn energy(&self) -> f64 {
        self.paths.energy()
            + power(self.leak)
            + self.springs.iter().map(|s| s.energy()).sum::<f64>()
    }
    fn pass(&mut self, x: Light, fill: f64, link: f64, mode: &str, audit: &mut Audit) -> Reading {
        let before = self.energy();
        let (old, mut waste) = match mode {
            "shared" => {
                let (sum, reject) = self.leak[0].mix(self.leak[1], 0.5);
                ([sum * S; 2], reject.energy())
            }
            "apart" => (self.leak, 0.),
            "sever" => ([DARK; 2], power(self.leak)),
            _ => unreachable!(),
        };
        let mut feed = [DARK; 2];
        for i in 0..2 {
            let (into, direct) = DARK.mix(x[i], fill);
            let (leak, reflected) = self.springs[i].contact(into, link);
            self.leak[i] = leak;
            let (path, lost) = direct.mix(old[i], 0.5);
            feed[i] = path;
            waste += lost.energy() + reflected.energy();
        }
        let r = self.paths.contact(feed);
        audit.book(before, power(x), self.energy(), waste + r.exported());
        r
    }
}

pub fn reservoir() {
    println!("mode,past,fill,link,amplitude,intervention,input,stored,initial_gap,first_probe,late_light,moving_blocks,last_gap,last_probe,retained,exit,recovered,error");
    for mode in ["shared", "apart"] {
        for past in ["early", "late", "absent"] {
            for fill in [0.5, 15. / 16., 63. / 64.] {
                for link in [1. / 256., 1. / 64.] {
                    for a in [1., 2., 4., 6., 8., 12., 16.] {
                        let mut initial = Eye::default();
                        let mut measure = Audit::default();
                        for i in 1..=48 {
                            let second =
                                if (past == "early" && i <= 16) || (past == "late" && i > 32) {
                                    H * a
                                } else {
                                    DARK
                                };
                            initial.pass([H * a, second], fill, link, mode, &mut measure);
                        }
                        let first = pulse(&initial.paths);
                        for choice in ["intact", "sever", "cut"] {
                            let mut eye = initial.clone();
                            let mut audit = measure;
                            if choice == "cut" {
                                eye.paths.wiring = Wiring::Cut;
                            }
                            let wiring = if choice == "sever" { "sever" } else { mode };
                            let (mut light, mut moving) = (0., 0);
                            for _ in 0..32 {
                                let mut b = Block::new(&eye.paths);
                                for _ in 0..WIDTH {
                                    let r = eye.pass([DARK; 2], fill, link, wiring, &mut audit);
                                    b.add(&eye.paths, r);
                                }
                                light += b.total();
                                moving += b.matched() as u8;
                            }
                            let last = pulse(&eye.paths);
                            let gap = |e: &Eye| e.paths.paths[0].q - e.paths.paths[1].q;
                            let ok = first > 1e-3 && last < 1e-5 && light >= 12.8;
                            println!("{mode},{past},{fill},{link},{a},{choice},{},{},{},{first},{light},{moving},{},{last},{},{},{},{}",
                                measure.input,initial.energy(),gap(&initial),gap(&eye),eye.energy(),audit.exit,ok as u8,audit.peak);
                        }
                    }
                }
            }
        }
    }
}
