use super::*;
use aether_spindrift::bench::Comb;

struct World {
    s: Sheet,
    lab: Lab,
    y: Vec<Event>,
}
impl World {
    fn new(code: &str) -> Self {
        let s = Comb::clear(4).sheet(&code.bytes().map(|c| c == b'1').collect::<Vec<_>>());
        let lab = Lab::new(&s);
        let y = vec![Event::default(); s.sites.len()];
        Self { s, lab, y }
    }
    fn drive(&mut self, front: impl Fn(usize) -> (Beam, bool)) -> Frame {
        self.lab
            .tick(&mut self.s, front, |i, e| self.y[i] = e, |_, _| {})
    }
}

pub fn reread() {
    println!("case,wait,amp,offset,old_a,old_b,heat_gap,stock_gap,flow_gap,wave_gap,light_gap,offer_gap,paid_gap,first_site,offer_a,offer_b,a,b,removed_a,removed_b,prior_a,prior_b,after_a,after_b,input,heat_sum_gap,end_equal,error");
    for (name, t) in [
        ("intact", 40),
        ("rest", 40),
        ("intact", 80),
        ("intact", 160),
        ("intact", 320),
        ("intact", 640),
        ("intact", 1280),
        ("intact", 2560),
        ("dark", 40),
        ("dark", 640),
        ("dark", 1280),
        ("dark", 2560),
        ("faint", 1280),
        ("faint", 2560),
        ("below", 40),
        ("edge", 40),
        ("above", 40),
        ("below", 80),
        ("edge", 80),
        ("above", 80),
        ("edge", 1280),
        ("edge", 41),
        ("below", 41),
        ("above", 41),
        ("intact", 41),
        ("edge", 17),
        ("below", 17),
        ("above", 17),
        ("intact", 17),
        ("edge", 33),
        ("below", 33),
        ("above", 33),
        ("intact", 33),
    ] {
        // Rotate 231 by one full input slot. The two final stock profiles
        // now agree at every physical coordinate, without reindexing a read.
        let mut a = World::new("00001101001011");
        let mut b = World::new("00000111001110");
        for k in 0..t {
            let f = |i| {
                if k == 0 {
                    Comb::clear(4).pulse(i)
                } else {
                    (Beam::OFF, true)
                }
            };
            a.drive(f);
            b.drive(f);
        }
        let (p, q) = (a.lab.jobs, b.lab.jobs);
        assert_eq!((p, q), (13, 15));
        let mut removed = (0., 0.);
        if name == "rest" {
            removed = (drain(&mut a.s), drain(&mut b.s))
        }
        let speed = 0.5f64.sqrt();
        let edge = (speed / (0.25 - speed / 64.)).sqrt();
        let amp = match name {
            "dark" => 0.,
            "faint" => 1e-9,
            "edge" => edge,
            "below" => edge - 0.001,
            "above" => edge + 0.001,
            _ => 4.,
        };
        for offset in 0..=24 {
            let (mut heat, mut stock, mut wave) = (0_f64, 0, 0_f64);
            for (x, y) in a.s.sites.iter().zip(&b.s.sites) {
                heat = heat.max((x.heat - y.heat).abs());
                stock += x.loose.abs_diff(y.loose);
                wave = wave
                    .max((x.motion.right - y.motion.right).abs())
                    .max((x.motion.left - y.motion.left).abs());
            }
            let flow =
                a.s.stream
                    .iter()
                    .zip(&b.s.stream)
                    .filter(|(x, y)| x != y)
                    .count();
            let probe = |_| (if offset == 0 { flash(amp) } else { Beam::OFF }, true);
            let f = a.drive(probe);
            let g = b.drive(probe);
            let (mut light, mut offer, mut pay) = (0_f64, 0_f64, 0);
            let mut first = (-1, 0., 0.);
            for (i, (x, y)) in a.y.iter().zip(&b.y).enumerate() {
                if x.paid() != y.paid() && first.0 < 0 {
                    first = (i as i32, x.offer, y.offer)
                }
                for (j, k) in x
                    .reflected
                    .components()
                    .into_iter()
                    .zip(y.reflected.components())
                {
                    light = light.max((j - k).abs());
                }
                light = light
                    .max((x.light.even - y.light.even).abs())
                    .max((x.light.odd - y.light.odd).abs());
                offer = offer.max((x.offer - y.offer).abs());
                pay += usize::from(x.paid() != y.paid());
            }
            println!("{name},{t},{amp},{offset},{p},{q},{heat},{stock},{flow},{wave},{light},{offer},{pay},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
            first.0,first.1,first.2,f.paid,g.paid,removed.0,removed.1,f.start.motion,g.start.motion,f.end.motion,g.end.motion,f.input,
            f.start.heat-g.start.heat,bit(a.s==b.s),a.lab.error.max(b.lab.error));
        }
    }
}
