//! Repetition of the exploratory products with a common horizon.
//! Even ineligible no-pulse rows and signed counterexamples are kept.
use super::{setup, write, Record, Trial, MARK};
use aether_felt::{
    bench::{Cut, Window},
    Layout, Shoe,
};
use std::{fmt::Write, path::Path};

struct Search {
    log: String,
    route: String,
    bare: f64,
    late: f64,
}

impl Search {
    fn measure(
        &mut self,
        series: &str,
        d: Layout,
        source: &str,
        pulse: (usize, usize, f64),
    ) -> Record {
        let (gap, width, ratio) = pulse;
        let mut t = Trial::new(
            d,
            4,
            if source == "bare" {
                self.bare
            } else {
                self.late
            },
        );
        if width > 0 {
            t = t.tail(gap, width, ratio)
        }
        let r = t.run().unwrap();
        let [a, b, c] = d.sites;
        let [_, x, y] = r.marks;
        let inspect = matches!(series, "scout" | "heavy" | "light")
            && r.fixed > 0
            && r.end[1].x[0].abs() < MARK
            && r.end[2].x[0] >= MARK
            && x.leave > 0
            && x.leave < y.start;
        let mut with = Record::default();
        let mut without = Record::default();
        let mut done = 0;
        if let Some(w) = Window::new(t, &r).ok().filter(|_| inspect) {
            done = 1;
            let run = |cut| t.observe(|j| w.factor(cut, j), |_, _, _| {}).unwrap();
            with = run(Cut::Strict);
            without = run(Cut::Omit);
        }
        write!(self.log,"{series},{source},{gap},{width},{ratio},{:e},{:e},{:e},{:e},{:e},{:e},{:e},{:e},{:e},{:e},",a.drag[0],b.mass[0],b.mass[1],b.spring[0],b.spring[1],b.link,b.drag[0],b.drag[1],d.branch.z,c.drag[0]).unwrap();
        writeln!(
            self.log,
            "{},{},{},{},{:e},{:e},{:e},{:e},{:e},{},{done},{:e},{},{},{:e},{:e},{},{:e}",
            x.start,
            x.peak,
            x.leave,
            y.start,
            x.high,
            y.high,
            y.low,
            r.end[1].x[0],
            r.end[2].x[0],
            r.fixed,
            with.end[2].x[0],
            with.fixed,
            without.marks[2].start,
            without.marks[2].high,
            without.marks[2].low,
            without.fixed,
            r.residual
        )
        .unwrap();
        r
    }
    fn main(&mut self, g: &str, d: Layout) -> Record {
        self.measure(g, d, "bare", (0, 0, 0.))
    }
    fn retention(&mut self) {
        let mut d = setup("plain").unwrap();
        for k in [4., 8., 16.] {
            d.sites[1].spring = [k, k / 2.];
            for f in [0.25, 0.5, 1., 1.5, 2., 2.5, 3., 4.] {
                d.sites[1].drag = [f * 1e-4; 2];
                for h in ["late", "bare"] {
                    self.measure("early", d, h, (0, 0, 0.));
                    for gap in [176, 184, 192, 208, 224, 240, 256, 272] {
                        for ratio in [0.875, -0.875] {
                            self.measure("early", d, h, (gap, 24, ratio));
                        }
                    }
                }
            }
        }
        for k in [2., 4., 8., 16.] {
            d.sites[1].spring = [k, k / 2.];
            for f in [
                3.5, 4., 4.25, 4.5, 4.75, 5., 5.25, 5.5, 5.75, 6., 6.5, 7., 7.5, 8.,
            ] {
                d.sites[1].drag = [f * 1e-4; 2];
                self.main("dense", d);
                for gap in (172..=220).step_by(8) {
                    for ratio in [0.125, 0.45, 0.875] {
                        self.measure("dense", d, "bare", (gap, 24, ratio));
                    }
                }
            }
        }
        for z in [2., 8., 24.] {
            d.branch.z = z;
            for k in [4., 12.] {
                d.sites[1].spring = [k, k / 2.];
                for u in [3., 4., 5., 6., 7.] {
                    for v in [0.5, 1., 1.5, 2., 2.5, 3., 3.5] {
                        d.sites[1].drag = [u * 1e-4, v * 1e-4];
                        self.main("split", d);
                        for gap in [176, 184, 192, 200, 208, 216, 232] {
                            self.measure("split", d, "bare", (gap, 16, 0.75));
                        }
                    }
                }
            }
        }
    }
    fn transfer(&mut self) {
        let mut d = setup("shed").unwrap();
        d.sites[0].drag[0] = 0.002;
        d.sites[2] = Shoe {
            mass: [0.125; 2],
            spring: [0.4; 2],
            drag: [3e-5, 1e-5],
            link: 1.,
        };
        d.branch.z = 2.;
        for m in [0.25, 0.5, 1., 2.] {
            for k in [8., 16., 32., 64.] {
                for pad in [0.5, 1., 2.] {
                    d.sites[1].mass = [m, pad];
                    d.sites[1].spring = [k, 1.];
                    d.sites[1].link = k;
                    self.main("scout", d);
                }
            }
        }
        let triples = [
            (0.5, 16., 0.5),
            (1., 32., 0.5),
            (1., 16., 0.5),
            (1., 16., 1.),
            (2., 16., 0.5),
            (2., 32., 0.5),
            (2., 32., 1.),
            (0.5, 8., 0.5),
        ];
        d.sites[2] = Shoe {
            mass: [0.0625, 0.125],
            spring: [0.125, 0.25],
            drag: [3e-5, 1e-5],
            link: 0.25,
        };
        for (force, zs) in [
            (0.002, [1., 2., 4.]),
            (0.00075, [2., 4., 8.]),
            (0.001, [2., 4., 8.]),
            (0.00125, [2., 4., 8.]),
            (0.0015, [2., 4., 8.]),
        ] {
            d.sites[0].drag[0] = force;
            for (m, k, pad) in triples {
                d.sites[1].mass = [m, pad];
                d.sites[1].spring = [k, 1.];
                d.sites[1].link = k;
                for z in zs {
                    d.branch.z = z;
                    for fr in [0.5, 1., 2., 3., 4., 5., 6., 8., 10., 12., 16.] {
                        d.sites[2].drag[0] = fr * 1e-5;
                        self.main("heavy", d);
                    }
                }
            }
        }
        d = setup("shed").unwrap();
        for force in [0.001, 0.0015] {
            d.sites[0].drag[0] = force;
            for m in [0.5, 1.] {
                for k in [4., 8., 16.] {
                    for pad in [0.25, 0.5] {
                        d.sites[1].mass = [m, pad];
                        d.sites[1].spring = [k, 1.];
                        d.sites[1].link = k;
                        for z in [4., 8., 12.] {
                            d.branch.z = z;
                            for fr in [3., 4., 5., 6., 8.] {
                                d.sites[2].drag[0] = fr * 1e-5;
                                self.main("light", d);
                            }
                        }
                    }
                }
            }
        }
    }
    fn pairing(&mut self) {
        let mut d = setup("shed").unwrap();
        for fy in [1., 2., 3., 4., 5., 6., 8., 9., 10., 12., 16.] {
            d.sites[1].drag[1] = fy * 1e-5;
            self.main("couple", d);
            for f in [0.75, -0.75] {
                self.measure("couple", d, "bare", (192, 24, f));
            }
        }
        for fy in [4., 5., 6., 7., 8., 9., 10., 12.] {
            for fx in [1., 2., 3., 4., 5., 6., 7., 8., 9., 10., 12., 14., 16., 20.] {
                d.sites[1].drag = [fx * 1e-5, fy * 1e-5];
                let r = self.main("route", d);
                for gap in (192..=272).step_by(16) {
                    let a = self.measure("route", d, "bare", (gap, 24, 0.875));
                    let b = self.measure("route", d, "bare", (gap, 24, -0.875));
                    let data = [r, a, b];
                    for (i, s) in data.iter().enumerate() {
                        for (j, t) in data.iter().enumerate() {
                            if i == j {
                                continue;
                            }
                            // B only, then C only. Test both signs of
                            // a spurious early excursion at C.
                            let score = (s.end[1].x[0] - MARK)
                                .min(MARK - s.marks[2].high)
                                .min(MARK + s.marks[2].low)
                                .min(MARK - t.end[1].x[0].abs())
                                .min(t.end[2].x[0] - MARK);
                            writeln!(
                                self.route,
                                "{fx},{fy},{gap},{i},{j},{},{},{:e}",
                                s.fixed, t.fixed, score
                            )
                            .unwrap();
                        }
                    }
                }
            }
        }
    }
}
pub fn sweep(dir: &Path, late: f64, bare: f64) {
    let mut s=Search{
        log:"series,past,gap,width,fraction,A_drag,B_mass,pad_mass,B_k,pad_k,link,B_drag,pad_drag,z,C_drag,start,peak,blank,first_C,max_B,max_C,min_C,end_B,end_C,fixed,tested,strict_C,strict_fixed,omit_start,omit_max,omit_min,omit_fixed,error\n".into(),
        route:"fx,fy,gap,choice_B,choice_C,fixed_B,fixed_C,margin\n".into(),
        bare,late
    };
    s.retention();
    s.transfer();
    s.pairing();
    write(dir, "search", s.log);
    write(dir, "route", s.route)
}
