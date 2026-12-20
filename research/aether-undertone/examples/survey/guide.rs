//! After waiting with the lamp on, send only the outgoing Y field.
use super::{
    local::Pair,
    optical::{self, END, PEAK, PERIOD},
    tuning::{self, contrast, Window},
    Stage,
};
use aether_undertone::{Cascade, Pair as Lines};

pub use aether_undertone::apparatus::FIELD;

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

pub fn pass(m: Lines, count: usize, gain: f64, delay: usize, start_at: usize) -> Passage {
    timed(m, count, gain, delay, start_at, END)
}
fn timed(
    m: Lines,
    count: usize,
    gain: f64,
    delay: usize,
    start_at: usize,
    length: usize,
) -> Passage {
    let mut pairs = vec![m];
    pairs.extend((1..count).map(|_| Pair::new(optical::law()).0));
    let mut rig = Cascade::connect(pairs, gain, delay).unwrap();
    let start = rig.stored();
    let (mut lamps, mut arrived, mut escaped, mut cooled) = (0., 0., 0., 0.);
    let tape = lamp(start_at);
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

fn report(m: &mut Lines, label: &str, start: usize, prior: f64) {
    let (prev, last, error) = optical::inspect(m, &lamp(start), END);
    let [a, b] = m.arms().each_ref().map(|c| c.stock().heat);
    println!(
        "{label},{},{},{:.14e},{:.14e},{:.14e},{a:.14e},{b:.14e},{:.5e}",
        contrast(&prev),
        contrast(&last),
        last.left,
        last.right,
        last.incident,
        prior.max(error)
    );
}

pub fn onward(kind: &str) {
    println!("gap,transmission,delay,stage,start,previous,contrast,left,right,incident,heat_a,heat_b,error");
    let count = if kind == "partition" { 2 } else { 9 };
    let gaps = if kind == "partition" { 0..=24 } else { 1..=2 };
    for gap in gaps {
        let seed = parent(gap);
        for delay in [13, 28] {
            if kind == "serial" {
                let mut current = seed.clone();
                let mut start = END;
                for i in 1..=32 {
                    let mut p = pass(current, 2, 0.25, delay, start);
                    current = p.specimens.pop().unwrap();
                    start += END;
                    report(
                        &mut current,
                        &format!("{gap},0.25,{delay},{i},{start}"),
                        start,
                        p.error,
                    );
                    start += END;
                }
                continue;
            }
            for gain in [0., 0.25, 0.5, 1.] {
                if kind == "partition" && gain != 0.25 {
                    continue;
                }
                let mut p = pass(seed.clone(), count, gain, delay, END);
                let start = END * 2;
                for (i, m) in p.specimens.iter_mut().enumerate() {
                    report(
                        m,
                        &format!("{gap},{gain},{delay},{i},{start}"),
                        start,
                        p.error,
                    );
                }
            }
        }
    }
}

fn dose(start: usize, len: usize) -> f64 {
    lamp(start)
        .into_iter()
        .cycle()
        .take(len)
        .map(|x| x * x)
        .sum()
}

pub fn budget() {
    println!("gap,delay,case,contacts,lamp_energy,stage,previous,contrast,left,right,heat_a,heat_b,relative_error");
    for gap in [1, 2] {
        let seed = parent(gap);
        for delay in [13, 28] {
            let mut serial = seed.clone();
            let mut spent = 0.;
            for i in 1..=8 {
                let start = (2 * i - 1) * END;
                let mut p = pass(serial, 2, 0.25, delay, start);
                serial = p.specimens.pop().unwrap();
                spent += p.lamps + dose(start + END, END);
                let (prev, last, error) = optical::inspect(&mut serial, &lamp(start + END), END);
                let [a, b] = serial.arms().each_ref().map(|c| c.stock().heat);
                let rel = error.max(p.error) / (1. + p.lamps);
                println!("{gap},{delay},serial,{},{spent:.14e},{i},{},{},{:.14e},{:.14e},{a:.14e},{b:.14e},{rel:.5e}",2*i*END,
                    contrast(&prev),contrast(&last),last.left,last.right);
            }
            for (case, length) in [("similar_energy", 5 * END / 3), ("same_time", 15 * END)] {
                let mut p = timed(seed.clone(), 9, 0.25, delay, END, length);
                let start = END + length;
                let spent = p.lamps + 9. * dose(start, END);
                for (i, m) in p.specimens.iter_mut().enumerate() {
                    let (prev, last, error) = optical::inspect(m, &lamp(start), END);
                    let [a, b] = m.arms().each_ref().map(|c| c.stock().heat);
                    let rel = error.max(p.error) / (1. + p.lamps);
                    println!("{gap},{delay},{case},{start},{spent:.14e},{i},{},{},{:.14e},{:.14e},{a:.14e},{b:.14e},{rel:.5e}",contrast(&prev),contrast(&last),last.left,last.right);
                }
            }
        }
    }
}

pub fn independent(phase: bool) {
    use std::f64::consts::TAU;
    println!("gap,transmission,delay,shift,ppm,previous,contrast,left,right,incident,heat_a,heat_b,error");
    for gap in [1, 2] {
        let seed = parent(gap);
        for gain in [0.25, 0.5] {
            for delay in [13, 28] {
                let values: Vec<i32> = if phase {
                    (0..PERIOD as i32).collect()
                } else {
                    vec![
                        -2000, -1000, -500, -250, -100, -50, -10, 0, 10, 50, 100, 250, 500, 1000,
                        2000,
                    ]
                };
                for v in values {
                    let (shift, ppm) = if phase { (v as usize, 0) } else { (0, v) };
                    let mut rig = Cascade::connect(
                        vec![seed.clone(), Pair::new(optical::law()).0],
                        gain,
                        delay,
                    )
                    .unwrap();
                    let near = lamp(END);
                    let far = lamp(END + shift);
                    let receiver = |k: usize| {
                        if ppm == 0 {
                            far[k % PERIOD]
                        } else {
                            let cycles = (((END + k) % PERIOD) as f64
                                + k as f64 * ppm as f64 * 1e-6)
                                / PERIOD as f64;
                            PEAK * (TAU * cycles).sin()
                        }
                    };
                    let mut balance = rig.stored();
                    for k in 0..END {
                        let f = rig.step(&[near[k % PERIOD], receiver(k)]).unwrap();
                        balance += f.incident - f.escaped - f.light.energy() - f.cooled;
                    }
                    let residual = (balance - rig.stored()).abs();
                    let (mut specimens, _) = rig.disconnect();
                    let mut child = specimens.pop().unwrap();
                    let tape: Vec<_> = (END..2 * END).map(receiver).collect();
                    let (prev, last, error) = optical::windows(&mut child, &tape, END, PERIOD);
                    let [a, b] = child.arms().each_ref().map(|c| c.stock().heat);
                    println!("{gap},{gain},{delay},{shift},{ppm},{},{},{:.14e},{:.14e},{:.14e},{a:.14e},{b:.14e},{:.5e}",
                        contrast(&prev),contrast(&last),last.left,last.right,last.incident,residual.max(error));
                }
            }
        }
    }
}
