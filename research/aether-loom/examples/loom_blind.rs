#![forbid(unsafe_code)]
mod common;
use aether_loom::{
    flight::{prior, N},
    lab::{date, First, RATE, READ},
    reader::{compare, read},
    shuttle::{middle, selected, Launch, WINDOW},
    Motion,
};
use common::Run;
use std::fmt::Write;
fn record(f: Option<First>) -> String {
    let q = f.unwrap_or_default();
    format!(
        "{},{},{},{}",
        date(f.map(|p| p.t)),
        q.ties,
        date((q.ties == 1).then_some(q.i)),
        q.side
    )
}
fn main() {
    let run = Run::start();
    let m = Motion::new(1., RATE).unwrap();
    let mut rows=String::from("seed,temp,start,shift,copy,first,n1,i,a,second,n2,j,b,gap,lower,absent,gain,result,pair,error\n");
    for t in [0., 1. / 65536., 1. / 4096., 1. / 256., 1.] {
        for seed in 12288..if t == 0. {
            12289
        } else if run.small {
            12290
        } else {
            12544
        } {
            let local = middle::<N>(selected(), seed, t, Launch::Both);
            let direct = local.map(|w| prior(&m, w, RATE * WINDOW / READ));
            let unlit = middle::<N>(selected(), seed, t, Launch::None);
            let shift = seed as usize % N;
            for (name, states) in [("prepared", direct), ("local", local), ("thermal", unlit)] {
                let [a, b] = states.map(|w| read(w.rotated(shift), |_, _, _, _| {}));
                for (k, r) in [a, b].into_iter().enumerate() {
                    writeln!(
                        rows,
                        "{seed},{t},{name},{shift},{k},{},{},{},{:.12},{},{:.12},{},{},{:.6e}",
                        record(r.first),
                        record(r.second),
                        date(r.quiet),
                        r.lower,
                        r.absent,
                        r.gain,
                        r.result(),
                        compare(a, b),
                        r.error
                    )
                    .unwrap();
                }
            }
        }
    }
    run.write("blind", &rows);
}
