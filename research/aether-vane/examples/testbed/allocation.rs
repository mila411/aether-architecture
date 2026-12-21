use super::*;
use aether_vane::service::*;

#[derive(Default)]
struct Charges {
    effects: [usize; 2],
    peak: [f64; 2],
    first: usize,
}
impl Charges {
    fn expose(&mut self, n: usize, x: Front) {
        for (i, r) in x[1..].iter().enumerate() {
            if effect(*r) {
                self.effects[i] += 1;
                if self.first == 0 {
                    self.first = n + 1;
                }
            }
            self.peak[i] = self.peak[i].max(r.energy());
        }
    }
}

const HEAD:&str="gain,amplitude,lag,rest,offer,prep_b,prep_c,residue,b,c,peak_b,peak_c,first,late_b,late_c,mirror_errors,dose,escaped,heat,stored,error";
pub fn allocation() {
    println!("{HEAD}");
    for gain in [1., 0., -1.] {
        for amplitude in [0., 0.5, 1., 2., 4., 8.] {
            for lag in [0, 1, 2, 8, 16] {
                sweep(
                    gain,
                    amplitude,
                    lag,
                    128,
                    [0., 1., 2., 2.5, 3., 3.5, 4., 5., 6., 8.],
                );
            }
        }
    }
}
pub fn margin() {
    println!("{HEAD}");
    for (g, a, d, rest) in [
        (1., 1., 2, 128),
        (1., 1., 2, 1024),
        (1., 1., 0, 128),
        (1., 0.5, 2, 128),
        (-1., 1., 2, 128),
        (0., 1., 2, 128),
    ] {
        sweep(g, a, d, rest, (3500..=3700).map(|i| i as f64 / 1000.));
    }
}
fn sweep(
    gain: f64,
    amplitude: f64,
    lag: usize,
    rest: usize,
    offers: impl IntoIterator<Item = f64>,
) {
    let mut t = Triangle::new(gain, [2; 3]);
    let mut m = t.clone();
    let mut prep = Charges::default();
    let mut account = Book::default();
    let mut mismatch = 0;
    let mut s = Supply {
        amplitude,
        lag,
        offer: 0.,
    };
    for n in 0..lag + 1 + rest {
        let x = s.preparation(n);
        let y = account.frame(&mut t, x);
        prep.expose(n, y);
        mismatch +=
            usize::from(m.contact(mirror(x)).light != mirror(y) || !ring::reflected(&t, &m));
    }
    let residue = t.energy();
    for offer in offers {
        let mut a = t.clone();
        let mut b = m.clone();
        let mut errors = mismatch;
        let mut book = account;
        let mut hit = Charges::default();
        let mut late = Charges::default();
        s.offer = offer;
        for n in 0..3 * WINDOW {
            let x = if n == 0 { s.request() } else { QUIET };
            let y = book.frame(&mut a, x);
            if n < WINDOW {
                hit.expose(n, y);
            } else {
                late.expose(n, y);
            }
            errors +=
                usize::from(b.contact(mirror(x)).light != mirror(y) || !ring::reflected(&a, &b));
        }
        println!("{gain},{amplitude},{lag},{rest},{offer},{},{},{residue},{},{},{},{},{},{},{},{errors},{},{},{},{},{}",
                      prep.effects[0],prep.effects[1],hit.effects[0],hit.effects[1],hit.peak[0],hit.peak[1],
                      hit.first,late.effects[0],late.effects[1],book.dose,book.out,book.heat,a.energy(),book.peak);
    }
}
