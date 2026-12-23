use super::date;
use aether_ebb::{preparation::fork, Field, Flux};

pub fn gauge() {
    println!("exponent,bias,held_span,later_span,onset,work,heat,fixed_price");
    for k in 0..=55 {
        let d = if k == 0 { 0. } else { 2f64.powi(-k) };
        let u = fork(d).unwrap();
        let v = u.flight().unwrap().next().unwrap().unwrap();
        let f = v.flight().unwrap();
        let r = f.fluxes()[0].span().unwrap();
        let s = f
            .next()
            .unwrap()
            .map(|q| q.flight().unwrap().fluxes()[0].span().unwrap());
        let y = aether_ebb::gauge(u, 4.5).unwrap();
        println!(
            "{k},{d},{r},{},{},{:.15e},{},{}",
            date(s),
            date(y.onset),
            y.work,
            y.heat,
            usize::from(y.work >= 1e-6)
        );
    }
}

pub fn span() {
    println!("shape,scale,material,first,work,heat");
    for (name, u) in [
        ("two", fork(0.25).unwrap()),
        ("tie", fork(0.).unwrap()),
        ("lone", Field::through(6., &[-1., 1.]).unwrap()),
    ] {
        for k in [0.5, 1., 2., 4.] {
            let v = Field::new(
                u.parts()
                    .iter()
                    .map(|a| {
                        let mut b = *a;
                        b.width *= k;
                        b
                    })
                    .collect(),
            )
            .unwrap();
            for ell in [1.5, 3., 3.75, 4.5, 5.25, 6., 9., 12.] {
                let y = aether_ebb::gauge(v.clone(), ell).unwrap();
                println!("{name},{k},{ell},{},{},{}", date(y.onset), y.work, y.heat);
            }
        }
    }
}

// One half of the dissipated energy drives a weight. Under
// log expansion r the unloaded height obeys C' = b exp(-2r) - lambda C.
struct Weight {
    initial: f64,
    b: f64,
    slope: f64,
    leak: f64,
}
impl Weight {
    fn new(g: Flux, initial: f64, leak: f64) -> Self {
        let [l, r] = g.slopes();
        assert!(l > 0. && l == r && (0. ..=2.).contains(&leak));
        Self {
            initial,
            b: g.power(0.) / (2. * l),
            slope: l,
            leak,
        }
    }
    fn level(&self, r: f64) -> f64 {
        let h = 2. - self.leak;
        let source = if h == 0. { r } else { -(-h * r).exp_m1() / h };
        (-self.leak * r).exp() * (self.initial + self.b * source)
    }
    fn at(&self, t: f64) -> f64 {
        self.level((self.slope * t).ln_1p())
    }
    // Maximum if the weight is never released. Up to the first
    // crossing this is exactly the loaded solution.
    fn peak(&self) -> Option<f64> {
        let k = self.leak;
        if k == 0. {
            return None;
        }
        if self.b <= k * self.initial {
            return Some(0.);
        }
        if k == 2. {
            return Some(0.5 - self.initial / self.b);
        }
        let h = 2. - k;
        Some((h * (self.b - k * self.initial) / (k * (self.b + h * self.initial))).ln_1p() / h)
    }
    fn first(&self, price: f64) -> Option<f64> {
        if self.initial >= price {
            return Some(0.);
        }
        let mut hi = if let Some(r) = self.peak() {
            if self.level(r) < price {
                return None;
            }
            r
        } else {
            if self.initial + self.b / 2. <= price {
                return None;
            }
            let mut x = 1.;
            while self.level(x) < price {
                x *= 2.;
            }
            x
        };
        let mut lo = 0.;
        for _ in 0..64 {
            let x = 0.5 * (lo + hi);
            if self.level(x) < price {
                lo = x;
            } else {
                hi = x;
            }
        }
        Some(hi.exp_m1() / self.slope)
    }
}
pub fn slip() {
    println!("exponent,leak,merge,pooled,lost,available,highest,first");
    for k in 1..=51 {
        let u = fork(2f64.powi(-k)).unwrap();
        let start = u.flight().unwrap();
        let v = start.next().unwrap().unwrap();
        let pair = v.flight().unwrap();
        let t = pair.duration().unwrap();
        let date_of_contact = start.duration().unwrap() + t;
        let w = pair.next().unwrap().unwrap();
        let alone = w.flight().unwrap();
        assert_eq!(alone.fluxes().len(), 1);
        assert_eq!(alone.duration(), None);
        for leak in [
            0., 0.001, 0.01, 0.012, 0.02, 0.05, 0.1, 0.2, 0.28, 0.286, 0.287, 0.29, 0.3, 0.5, 1.,
            2.,
        ] {
            let held = pair
                .fluxes()
                .iter()
                .map(|&g| {
                    let pocket = Weight::new(g, 0., leak);
                    assert!(pocket.b / 2. < 0.75);
                    pocket.at(t)
                })
                .sum::<f64>();
            let lost = 0.5 * (pair.capacity(0) + pair.capacity(1)) - held;
            assert!(lost >= -1e-14);
            let weight = Weight::new(alone.fluxes()[0], held, leak);
            let remaining = 0.5 * alone.capacity(0);
            let high = weight.peak().map_or(held + remaining, |r| weight.level(r));
            let first = weight.first(0.75).map(|delay| date_of_contact + delay);
            println!(
                "{k},{leak},{date_of_contact},{held},{},{remaining},{high},{}",
                lost.max(0.),
                date(first)
            );
        }
    }
}
