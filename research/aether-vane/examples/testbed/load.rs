use super::*;
use aether_vane::bond::Bond;
use encounters::Word;

#[derive(Clone, Copy)]
struct Trial {
    length: usize,
    load: f64,
    lag: usize,
    amplitude: f64,
    order: i32,
}
impl Trial {
    fn measure(self) {
        let Self {
            length,
            load,
            lag,
            amplitude,
            order,
        } = self;
        let mut a = Bond::new([-1., load], length);
        let mut m = a.clone();
        let mut bare = Vane::new(-1.);
        let mut audit = Book::default();
        let mut errors = 0;
        let mut peak = 0f64;
        let mut first = [0.; 3];
        let (mut heat, mut leak, mut residue) = (0., 0., 0.);
        let (mut crosses, mut returns, mut out, mut free) = (0., 0., 0., 0.);
        for (stage, i) in [1, order].into_iter().enumerate() {
            let word = Word {
                order: i,
                lag,
                rest: 1024,
                pulse: H * amplitude,
            };
            crosses = 0.;
            returns = 0.;
            out = 0.;
            free = 0.;
            for n in 0..word.len() {
                let x = word.light(n);
                let before = a.energy() + energy(x);
                let y = a.contact([[x[1], x[2]], [DARK; 2]]);
                let z = m.contact([[x[2], x[1]], [DARK; 2]]);
                let passive = audit.step(&mut bare, x);
                free += passive[0].energy();
                peak = peak.max((before - a.energy() - y.exported()).abs());
                heat += y.heat;
                leak += y.exported() - y.heat;
                errors += usize::from(
                    y.entered != z.entered
                        || a.ends[1] != m.ends[1]
                        || a.ends[0].mouths != mirror(m.ends[0].mouths),
                );
                crosses += y.entered[1].energy();
                returns += y.entered[0].energy();
                out += y.outside[1].iter().map(|z| z.energy()).sum::<f64>();
            }
            if stage == 0 {
                first = [
                    a.ends[0].mouths[0].q,
                    a.ends[1].mouths[1].q,
                    bare.mouths[0].q,
                ];
                residue = a.energy();
            }
        }
        println!("{length},{load},{lag},{amplitude},{order},{},{},{residue},{free},{crosses},{returns},{out},{},{},{},{},{},{heat},{leak},{},{errors},{peak}",
          first[0],first[1],bare.mouths[0].q-first[2],a.ends[0].mouths[0].q-first[0],a.ends[1].mouths[1].q-first[1],a.ends[1].mouths[0].q,audit.dose,a.energy());
    }
}
pub fn paired() {
    println!("length,gain,lag,amplitude,relation,near1,far1,residue,bare,forward,backward,remote,bare_travel,near_travel,far_travel,far_link,dose,heat,escaped,stored,mirror_errors,error");
    for length in [1, 2, 3, 4, 5, 6, 7, 8, 12, 16, 32, 64] {
        for load in [-1., 0., 1.] {
            for lag in [0, 4, 8, 16] {
                for amplitude in [4., 8.] {
                    for order in [1, -1] {
                        Trial {
                            length,
                            load,
                            lag,
                            amplitude,
                            order,
                        }
                        .measure();
                    }
                }
            }
        }
    }
}
