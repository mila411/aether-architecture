use super::*;
use encounters::Word;

pub fn alone() {
    println!("gain,amplitude,lag,first,second,rest,q1,gap1,residue,travel,out2,after,gap2,later,final_eye,dose,escaped,heat,stored,error");
    for g in [1., 0., -1.] {
        for amp in [1., 2., 4., 6., 8., 10., 12., 16.] {
            for lag in [0, 1, 2, 3, 4, 8, 16, 32, 64] {
                for (first, second) in [(1, 1), (1, -1), (-1, -1), (-1, 1)] {
                    let mut b = Vane::new(g);
                    let mut cost = Book::default();
                    let word = Word {
                        lag,
                        order: first,
                        rest: 1024,
                        pulse: H * amp,
                    };
                    for n in 0..word.len() {
                        cost.step(&mut b, word.light(n));
                    }
                    let q = b.mouths[0].q;
                    let delta = gap(&b);
                    let res = b.energy();
                    let mut power = 0.;
                    let next = Word {
                        order: second,
                        ..word
                    };
                    for n in 0..next.len() {
                        power += cost.step(&mut b, next.light(n))[0].energy();
                    }
                    let travel = b.mouths[0].q - q;
                    let after = b.energy();
                    let delta2 = gap(&b);
                    let mut later = 0.;
                    for n in 0..=256 {
                        let x = if n == 0 { encounters::HERE } else { QUIET };
                        later += cost.step(&mut b, x)[0].energy();
                    }
                    println!("{g},{amp},{lag},{first},{second},1024,{q},{delta},{res},{travel},{power},{after},{delta2},{later},{},{},{},{},{},{}",
                       b.mouths[0].q,cost.dose,cost.out,cost.heat,b.energy(),cost.peak);
                }
            }
        }
    }
}
