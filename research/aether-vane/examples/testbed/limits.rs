use super::*;
use encounters::Word;

const WIDTHS: [f64; 11] = [0.5, 1., 2., 3., 4., 6., 8., 12., 16., 32., 0.];
fn body(g: f64, width: f64) -> Vane {
    if width > 0. {
        Vane::saturating(g, width)
    } else {
        Vane::new(g)
    }
}
pub fn saturation() {
    println!("width,relation,read,gap,eye,second,home,sides,dose,escaped,heat,stored,error");
    for w in WIDTHS {
        for order in [1, -1] {
            let mut b = body(-1., w);
            let mut book = Book::default();
            let mut seen = 0.;
            for i in [1, order] {
                seen = 0.;
                let word = Word {
                    order: i,
                    lag: 8,
                    rest: 1024,
                    pulse: H * 8.,
                };
                for n in 0..word.len() {
                    seen += book.step(&mut b, word.light(n))[0].energy();
                }
            }
            for read in 1usize..=512 {
                let lean = gap(&b);
                let q = b.mouths[0].q;
                let (mut home, mut sides) = (0., 0.);
                for n in 0..128 {
                    let y = book.step(&mut b, if n == 0 { encounters::HERE } else { QUIET });
                    home += y[0].energy();
                    sides += y[1].energy() + y[2].energy();
                }
                if read.is_power_of_two() || read % 32 == 0 {
                    println!(
                        "{w},{order},{read},{lean},{q},{seen},{home},{sides},{},{},{},{},{}",
                        book.dose,
                        book.out,
                        book.heat,
                        b.energy(),
                        book.peak
                    );
                }
            }
        }
    }
}

/// Darkness is an empty supply. It says nothing about the fields in flight.
pub fn darkness() {
    println!("gain,width,dark,eye,gap,links,bound,kinetic,lost,escaped,heat,stored,error");
    for gain in [1., 0., -1.] {
        for width in WIDTHS {
            let mut t = Triangle::new(gain, [2; 3]);
            t.bodies = [body(gain, width); 3];
            let mut book = Book::default();
            for _ in 0..4096 {
                book.frame(&mut t, encounters::HERE);
            }
            let initial = t.energy();
            for n in 0usize..=16384 {
                if n > 0 {
                    book.frame(&mut t, QUIET);
                }
                if n == 0 || n.is_power_of_two() {
                    let m = t.bodies.iter().flat_map(|b| &b.mouths);
                    let k = m.clone().map(|s| s.p * s.p).sum::<f64>();
                    let h = m.map(|s| s.held.energy()).sum::<f64>();
                    println!(
                        "{gain},{width},{n},{},{},{},{h},{k},{},{},{},{},{}",
                        t.eye().q,
                        gap(&t.bodies[0]),
                        t.links.energy(),
                        initial - t.energy(),
                        book.out,
                        book.heat,
                        t.energy(),
                        book.peak
                    );
                }
            }
        }
    }
}
