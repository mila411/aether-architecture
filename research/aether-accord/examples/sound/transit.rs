//! Change the transit lengths at the launch end, independently of the
//! dispersive sections. Keep every cell occupied when testing the next front.
use super::*;
use std::f64::consts::TAU;

#[derive(Clone)]
struct Line {
    pair: Circuit,
    guides: [Guide; 2],
    audit: Audit,
}
impl Line {
    fn energy(&self) -> f64 {
        self.pair.energy() + self.guides.iter().map(Guide::energy).sum::<f64>()
    }
    fn send(&mut self, x: Light) -> Reading {
        let e = self.energy();
        let beams = std::array::from_fn(|i| self.guides[i].advance(x[i]));
        let r = self.pair.contact(beams);
        self.audit.book(e, power(x), self.energy(), r.exported());
        r
    }
}

fn signal(name: &str, n: usize) -> Ray {
    match name {
        "tone" => H,
        "slow" => phase(H, TAU * (n % 32) as f64 / 32.),
        "turn" => [H, H.turn(1.), -H, H.turn(-1.)][n % 4],
        "sign" => [H, -H, -H, H, -H, H, H][n % 7],
        _ => unreachable!(),
    }
}

pub fn transit() {
    println!("wire,first_cells,second_cells,drive,pre_gap,post_gap,last_four,tail_fraction,arrival1,arrival2,first_residual,v1,v2,vminus,pulse_fraction,input,exit,stored,error");
    for w in [Wiring::Cross, Wiring::Cut, Wiring::Equal] {
        for second in [9, 11, 12, 13, 14, 15, 17] {
            for drive in ["tone", "slow", "turn", "sign"] {
                // Only H was present before the challenge. A side actuator
                // can change an amplitude, but cannot create a V component.
                let mut z = Line {
                    pair: Circuit::new(w, 2),
                    guides: [Guide::new(13), Guide::new(second)],
                    audit: Audit::default(),
                };
                for j in 1..=PAST {
                    z.send(past(j, [48, 16]));
                }
                let gap = |t: &Line| t.pair.paths[0].q - t.pair.paths[1].q;
                let pre = gap(&z);
                let (mut u, mut m, mut tail) = (0., 0., true);
                for k in 0..BLOCKS {
                    let mut b = Block::new(&z.pair);
                    for j in k * WIDTH + 1..=(k + 1) * WIDTH {
                        let r = z.send([signal(drive, j); 2]);
                        b.add(&z.pair, r);
                    }
                    if k >= BLOCKS - 4 {
                        u += b.total();
                        m += b.minus;
                        tail &= b.matched();
                    }
                }
                let post = gap(&z);
                let mut twin = z.clone();
                let (mut energy, mut delta) = ([0.; 2], 0.);
                let mut first = [None; 2];
                let mut difference = None;
                for j in 1..=256 {
                    let r = z.send(if j == 1 { [V * 0.25; 2] } else { [DARK; 2] });
                    let dark = twin.send([DARK; 2]);
                    assert!(dark.arms.iter().all(|x| x.1 == ZERO));
                    for (i, x) in r.arms.into_iter().enumerate() {
                        energy[i] += x.1.power();
                        if x.1 != ZERO {
                            first[i].get_or_insert(j);
                        }
                    }
                    if r.minus.1 != ZERO {
                        difference.get_or_insert(j);
                    }
                    delta += r.minus.1.power();
                }
                let [v1, v2] = energy;
                println!("{},13,{second},{drive},{pre},{post},{},{},{},{},{},{v1},{v2},{delta},{},{},{},{},{}",
                    w.name(),tail as u8,frac(m,u),first[0].unwrap(),first[1].unwrap(),difference.map(|x|x.to_string()).unwrap_or_default(),
                    frac(delta,v1+v2),z.audit.input,z.audit.exit,z.energy(),z.audit.peak.max(twin.audit.peak));
            }
        }
    }
}
