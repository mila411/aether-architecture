#![forbid(unsafe_code)]
//! Give both signs somewhere to go. The experimenter can follow each
//! output without adding a counter or a departure clock to the contact.
mod common;
use aether_murmur::{
    output::{Hardware, Machine},
    Chamber, Material, State, A, B, C, N,
};
use common::Run;
use std::fmt::Write;

struct Record {
    runs: String,
    flight: String,
    masks: String,
}
#[derive(Clone, Copy)]
struct Trial {
    material: Material,
    rate: usize,
    swap: bool,
    hardware: Hardware,
    cut: usize,
    units: usize,
}
impl Default for Trial {
    fn default() -> Self {
        Self {
            material: Material::default(),
            rate: 32,
            swap: false,
            hardware: Hardware::default(),
            cut: 0,
            units: 256,
        }
    }
}

struct Motion {
    touch: [i64; 2],
    clear: [i64; 2],
    travel: [f64; 2],
    distance: [f64; 2],
    contact: f64,
    end: f64,
    error: f64,
    peak: f64,
}
impl Record {
    fn fly(&mut self, w: &Chamber, x: State, trial: Trial, detail: Option<&str>) -> Motion {
        let e = x.energy();
        let rate = trial.rate;
        let mut m = Machine::new(w, x, trial.hardware).unwrap();
        let mut touch = [-1; 2];
        let mut clear = [-1; 2];
        let mut peak = 0_f64;
        let mut error = 0_f64;
        let mut old = [0.; 2];
        for tick in 0..=trial.units * rate {
            if tick > 0 {
                let hit = m.step();
                for (i, value) in hit.into_iter().enumerate() {
                    if value > 0. && touch[i] < 0 {
                        touch[i] = tick as i64;
                    }
                }
            }
            for (v, b) in old.iter_mut().zip(m.bodies()) {
                assert!(b.speed >= *v);
                *v = b.speed;
            }
            let hand = w.read(m.state());
            peak = peak.max(hand.tip.abs());
            if tick % (rate / 8) != 0 {
                continue;
            }
            error = error.max((m.energy() - e).abs());
            for (i, certified) in m.clear().into_iter().enumerate() {
                if certified && clear[i] < 0 {
                    clear[i] = tick as i64;
                }
            }
            if let Some(s) = detail {
                let [a, b] = m.bodies();
                let [left, right] = m.travel();
                let book = w.ledger(m.state());
                if tick < 64 * rate || tick % rate == 0 {
                    writeln!(self.flight,"{s},{tick},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{left:.12},{right:.12}",
                        hand.hand,hand.momentum,hand.tip,hand.speed,book.road,w.heat(m.state()),m.contact(),a.distance,a.speed,b.distance,b.speed).unwrap();
                }
            }
        }
        assert!(error < 1e-9);
        Motion {
            touch,
            clear,
            travel: m.travel(),
            distance: m.bodies().map(|b| b.distance),
            contact: m.contact(),
            end: m.state().energy(),
            error,
            peak,
        }
    }
    fn one(&mut self, label: &str, src: &str, t: Trial, detail: bool) {
        let w = Chamber::new(t.material, t.rate, t.swap).unwrap();
        let mut z = match src {
            "like" => w.pair(1, 1),
            "reverse" => w.pair(-1, -1),
            "unlike" => w.pair(1, -1),
            "mirror" => w.pair(-1, 1),
            "alone" => w.pair(1, 0),
            "right" => w.pair(0, 1),
            "twice" => w.single(A, 20.),
            "dark" => w.blank(),
            _ => unreachable!(),
        };
        w.run(&mut z, t.cut * t.rate);
        let out = if t.cut > 0 { w.rest(&mut z) } else { 0. };
        let e = z.energy();
        let m = self.fly(&w, z, t, detail.then_some(label));
        let depth = t.material.depth;
        let h = t.hardware;
        let [ln, lp] = m.touch;
        let [cn, cp] = m.clear;
        let [a, b] = m.travel;
        let [x, y] = m.distance;
        writeln!(self.runs,"{label},{src},{},{},{},{},{},{},{},{},{},{},{},{},{},{e:.12},{out:.12},{ln},{lp},{cn},{cp},{a:.12},{b:.12},{x:.12},{y:.12},{:.12},{:.12},{:.12},{:.6e}",
            t.rate,t.swap,t.cut,t.units,h.gap,h.mass,h.stiffness,t.material.right_mass,t.material.branch_mass,
            depth[A],depth[B],depth[C],depth[1],m.peak,m.contact,m.end,m.error).unwrap();
    }
    fn phase(&mut self, run: &Run, t: Trial) {
        let w = Chamber::new(t.material, t.rate, t.swap).unwrap();
        for (src, c) in [("like", 1), ("unlike", -1)] {
            let mut orig = w.pair(1, c);
            w.run(&mut orig, t.cut * t.rate);
            w.rest(&mut orig);
            let book = w.ledger(&orig);
            let e = orig.energy();
            for mask in 0..(1 << N) {
                if run.small && !matches!(mask, 0 | 1 | 255 | 510 | 511) {
                    continue;
                }
                let mut z = orig.clone();
                w.flip(&mut z, mask);
                assert_eq!(w.ledger(&z).banks, book.banks);
                let mut j = 0.;
                for i in 0..N {
                    assert_eq!(w.current(&orig, i), w.current(&z, i));
                    j += w.current(&z, i);
                }
                let [a, b] = w.watch(&mut z.clone(), t.rate * t.units);
                let m = self.fly(&w, z, t, None);
                writeln!(
                    self.masks,
                    "{src},{mask},{e:.12},{j:.12},{:.12},{:.12},{},{},{:.12},{:.12},{:.6e}",
                    a.peak, b.peak, m.touch[0], m.touch[1], m.travel[0], m.travel[1], m.error
                )
                .unwrap();
            }
        }
    }
}
fn main() {
    let run = Run::start();
    let mut r=Record {
        runs:String::from("case,source,rate,swapped,cut,units,gap,mass,stiffness,m_c,m_branch,depth_a,depth_b,depth_c,section,energy,export,hit_minus,hit_plus,clear_minus,clear_plus,k_minus,k_plus,q_minus,q_plus,peak,contact,remaining,error\n"),
        flight:String::from("case,tick,hand,p_b,tip,p_tip,road,internal,contact,q_minus,v_minus,q_plus,v_plus,k_minus,k_plus\n"),
        masks:String::from("source,mask,energy,current,h_peak,l_peak,hit_minus,hit_plus,k_minus,k_plus,error\n"),
    };
    let base = Trial::default();
    let cut = Trial {
        cut: 32,
        units: 128,
        ..base
    };
    for src in [
        "like", "reverse", "unlike", "mirror", "alone", "right", "twice", "dark",
    ] {
        for (prefix, t) in [("intact", base), ("cut", cut)] {
            let label = format!("{prefix}_{src}");
            r.one(
                &label,
                src,
                t,
                matches!(src, "like" | "alone" | "unlike" | "twice"),
            );
        }
    }
    r.phase(&run, cut);
    for rate in [8, 16, 32, 64, 128, 256, 512] {
        if run.small && rate != 32 {
            continue;
        }
        for swap in [false, true] {
            for t in [base, cut] {
                for src in ["like", "unlike", "alone", "twice"] {
                    r.one("rate", src, Trial { rate, swap, ..t }, false);
                }
            }
        }
    }
    for gap in [0.5, 1., 1.125, 1.25, 1.375, 1.5, 1.625, 1.75, 2., 2.25, 2.5] {
        if run.small && gap != 1. {
            continue;
        }
        for src in ["like", "alone", "twice"] {
            let hardware = Hardware {
                gap,
                ..base.hardware
            };
            r.one("gap", src, Trial { hardware, ..base }, false);
        }
    }
    for factor in [0.5, 0.9, 0.99, 1.01, 1.1, 2.] {
        if run.small && factor != 1.01 {
            continue;
        }
        for (name, trial) in [
            (
                "right_mass",
                Trial {
                    material: Material {
                        right_mass: factor,
                        ..base.material
                    },
                    ..base
                },
            ),
            (
                "bank_mass",
                Trial {
                    material: Material {
                        branch_mass: factor * 0.25,
                        ..base.material
                    },
                    ..base
                },
            ),
            (
                "receiver",
                Trial {
                    hardware: Hardware {
                        mass: factor,
                        ..base.hardware
                    },
                    ..base
                },
            ),
            (
                "contact",
                Trial {
                    hardware: Hardware {
                        stiffness: 4. * factor,
                        ..base.hardware
                    },
                    ..base
                },
            ),
        ] {
            for src in ["like", "alone", "unlike", "twice"] {
                r.one(name, src, trial, false);
            }
        }
    }
    for depth in [
        0, 8, 16, 32, 48, 64, 70, 71, 72, 73, 74, 80, 96, 144, 288, 576, 2304, 3072,
    ] {
        if run.small && !matches!(depth, 0 | 71 | 72) {
            continue;
        }
        for (bank, n) in [("all", 3), ("right", 1)] {
            if n == 1 && depth > 288 {
                continue;
            }
            let mut material = base.material;
            if n == 3 {
                for i in [A, B, C] {
                    material.depth[i] = depth;
                }
            } else {
                material.depth[C] = depth;
            }
            let units = if depth > 576 { 64 } else { 256 };
            for src in ["like", "alone", "unlike"] {
                if depth > 576 && src != "like" {
                    continue;
                }
                let full = depth == 2304 || (n == 3 && depth == 0 && src == "like");
                let label = if full {
                    format!("depth{depth}")
                } else {
                    bank.to_string()
                };
                r.one(
                    &label,
                    src,
                    Trial {
                        material,
                        units,
                        ..base
                    },
                    full,
                );
            }
        }
    }
    r.one(
        "bare",
        "like",
        Trial {
            material: Material {
                depth: [0; N],
                ..base.material
            },
            ..base
        },
        true,
    );
    run.write("output", r.runs);
    run.write("flight", r.flight);
    run.write("phases", r.masks);
}
