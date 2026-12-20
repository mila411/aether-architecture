//! After waiting with the lamp on, send only the outgoing Y field.
use super::{
    local::Pair,
    optical::{self, END, PEAK, PERIOD},
    tuning::{self, contrast, Window},
    Stage,
};
use aether_undertone::{Cascade, Pair as Lines};

pub const FIELD: f64 = 15. / 8.;

pub fn lamp(start: usize) -> Vec<f64> {
    let mut tape = tuning::wave(PERIOD, PEAK, 0.);
    tape.rotate_left(start % PERIOD);
    tape
}

pub fn parent(gap: usize) -> Lines {
    let mut m = Stage::new(
        Pair::new(optical::law()),
        gap.max(1),
        [FIELD, if gap == 0 { 0. } else { FIELD }, 0.],
    )
    .sample
    .0;
    Window::observe(&mut m, &lamp(0), 0, END);
    m
}

pub struct Passage {
    pub specimens: Vec<Lines>,
    pub start: f64,
    pub lamps: f64,
    pub arrived: f64,
    pub escaped: f64,
    pub cooled: f64,
    pub flight: f64,
    pub stored: f64,
    pub error: f64,
}

pub fn pass(m: Lines, count: usize, gain: f64, delay: usize, length: usize) -> Passage {
    let mut pairs = vec![m];
    pairs.extend((1..count).map(|_| Pair::new(optical::law()).0));
    let mut rig = Cascade::connect(pairs, gain, delay).unwrap();
    let start = rig.stored();
    let (mut lamps, mut arrived, mut escaped, mut cooled) = (0., 0., 0., 0.);
    let tape = lamp(END);
    let mut fields = vec![0.; count];
    for k in 0..length {
        fields.fill(tape[k % PERIOD]);
        let f = rig.step(&fields).unwrap();
        lamps += f.incident;
        arrived += f.delivered;
        escaped += f.escaped + f.light.energy();
        cooled += f.cooled;
    }
    let (specimens, flight) = rig.disconnect();
    let stored = specimens.iter().map(|m| m.stock().total()).sum::<f64>();
    let error = (start + lamps - escaped - cooled - flight - stored).abs();
    Passage {
        specimens,
        start,
        lamps,
        arrived,
        escaped,
        cooled,
        flight,
        stored,
        error,
    }
}

pub fn grid() {
    println!("gap,transmission,delay,start,lamps,delivered,escaped,cooled,flight,stored,previous,contrast,left,right,heat_a,heat_b,error");
    for gap in [1, 2] {
        let seed = parent(gap);
        for gain in [0., 0.125, 0.25, 0.5, 0.75, 1.] {
            for delay in 1..=PERIOD {
                let mut p = pass(seed.clone(), 2, gain, delay, END);
                let child = &mut p.specimens[1];
                let (prev, last, error) = optical::inspect(child, &lamp(2 * END), END);
                let [a, b] = child.arms().each_ref().map(|c| c.stock().heat);
                println!("{gap},{gain},{delay},{:.14e},{:.14e},{:.14e},{:.14e},{:.14e},{:.14e},{:.14e},{},{},{:.14e},{:.14e},{a:.14e},{b:.14e},{:.5e}",
                    p.start,p.lamps,p.arrived,p.escaped,p.cooled,p.flight,p.stored,contrast(&prev),contrast(&last),last.left,last.right,p.error.max(error));
            }
        }
    }
}
