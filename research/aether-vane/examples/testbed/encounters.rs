use super::*;

pub const HERE: Front = [H, DARK, DARK];

/// Two identical light supplies, one at each of the other bodies.
/// The order is a property of the history. There is no event number in Vane.
#[derive(Clone, Copy)]
pub struct Word {
    pub lag: usize,
    pub rest: usize,
    pub pulse: Ray,
    pub order: i32,
}
impl Word {
    pub fn light(self, n: usize) -> Front {
        let mut x = QUIET;
        if n == 0 {
            x[1] = self.pulse;
        }
        if n == self.lag {
            x[2] = self.pulse;
        }
        if self.order > 0 {
            x
        } else {
            mirror(x)
        }
    }
    pub fn len(self) -> usize {
        self.lag + 1 + self.rest
    }
    pub fn imprint(self, t: &mut Triangle, b: &mut Book) -> f64 {
        (0..self.len())
            .map(|n| b.frame(t, self.light(n))[0].energy())
            .sum()
    }
}

/// Counterfactuals only. Resting positions carry no potential energy.
/// Deposit the kinetic, travelling and trapped energy in the dump.
pub fn quench(t: &mut Triangle, l: [usize; 3]) -> f64 {
    let work = t.energy();
    t.links = Links::new(l);
    for m in t.bodies.iter_mut().flat_map(|b| &mut b.mouths) {
        *m = Section {
            q: m.q,
            ..Section::default()
        };
    }
    work
}

pub fn intervene(t: &mut Triangle, mode: &str, lengths: [usize; 3]) -> f64 {
    if mode == "live" {
        return 0.;
    }
    let dump = quench(t, lengths);
    let reversed = mirror(t.bodies).map(|b| mirror(b.mouths));
    for (i, body) in t.bodies.iter_mut().enumerate() {
        for (j, m) in body.mouths.iter_mut().enumerate() {
            let r = reversed[i][j].q;
            m.q = match (mode, i) {
                ("flip_eye", 0) => r,
                ("even", _) | ("peers", 0) => 0.5 * (m.q + r),
                ("inside", 1 | 2) => 0.5 * (m.q + r),
                ("rest" | "inside" | "peers" | "flip_eye", _) => m.q,
                _ => panic!("unknown intervention"),
            };
        }
    }
    dump
}

#[derive(Clone, Copy)]
struct Pairing {
    gain: f64,
    lengths: [usize; 3],
    amp: f64,
    lag: usize,
    rest: usize,
}
impl Pairing {
    fn test(self, mode: &str, first: i32, second: i32) {
        let Self {
            gain,
            lengths,
            amp,
            lag,
            rest,
        } = self;
        let mut t = Triangle::new(gain, lengths);
        let mut b = Book::default();
        let word = Word {
            lag,
            rest,
            pulse: H * amp,
            order: first,
        };
        let out1 = word.imprint(&mut t, &mut b);
        let residue = t.energy();
        let q1 = t.eye().q;
        let old = gap(&t.bodies[0]);
        let dump = intervene(&mut t, mode, lengths);
        let lean = gap(&t.bodies[0]);
        let start = t.eye().q;
        let out2 = Word {
            order: second,
            rest: 512,
            ..word
        }
        .imprint(&mut t, &mut b);
        let q2 = t.eye().q;
        let after = t.energy();
        let late = (0..=256)
            .map(|n| b.frame(&mut t, if n == 0 { HERE } else { QUIET })[0].energy())
            .sum::<f64>();
        let [ab, ac, bc] = lengths;
        println!("{gain},{ab},{ac},{bc},{amp},{lag},{rest},{mode},{first},{second},{out1},{q1},{old},{residue},{dump},{lean},{out2},{q2},{},{after},{late},{},{},{},{},{},{}",
          q2-start,t.eye().q-q2,b.dose,b.out,b.heat,t.energy(),b.peak);
    }
}

const HEAD:&str="gain,ab,ac,bc,amplitude,lag,rest,control,first,second,out1,q1,gap1,residue,dump,lean,out2,q2,travel,after,later,inquiry,dose,escaped,heat,stored,error";
pub fn orders() {
    println!("{HEAD}");
    for gain in [1., 0., -1.] {
        for amp in [0.5, 1., 2., 4., 6., 8.] {
            for lag in [0, 1, 2, 3, 4, 8, 16] {
                for second in [1, -1] {
                    let p = Pairing {
                        gain,
                        lengths: [2; 3],
                        amp,
                        lag,
                        rest: 1024,
                    };
                    for mode in ["live", "rest", "inside", "peers", "even", "flip_eye"] {
                        p.test(mode, 1, second);
                    }
                    p.test("live", -1, -second);
                }
            }
        }
    }
}
