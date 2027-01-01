#![forbid(unsafe_code)]
//! The complete grid and both treatments for each setting. See SETTING.md.
mod common;
use aether_notch::{
    carry::{candidates, Trace},
    study::write,
    Machine, TEMP,
};
use common::Run;
use std::fmt::Write;

fn main() {
    let run = Run::start();
    let mut s=String::from("id,ridge,lever,omega,ratio,nu,n,like,strict,blank,blank_strict,like_mark,blank_mark,like_end,blank_end,score,error\n");
    let n = if run.small { 2 } else { 16 };
    for (id, d) in candidates().enumerate() {
        if run.small && ![0, 95, 191].contains(&id) {
            continue;
        }
        let w = Machine::new(d).unwrap();
        let o = d.reader.unwrap();
        let mut results = [[0_i32; 4]; 2];
        let mut error = 0.0_f64;
        for seed in 4096..4096 + n {
            let z = w.warm(seed, TEMP, true);
            for (counts, name) in results.iter_mut().zip(["like", "blank"]) {
                let t = Trace::finish(&w, &mut write(&w, &z, name));
                error = error.max(t.watch.error);
                for (v, yes) in counts.iter_mut().zip([
                    t.purchase.is_some(),
                    t.strict.is_some(),
                    t.watch.first.is_some(),
                    t.at_end,
                ]) {
                    *v += i32::from(yes);
                }
            }
        }
        let [[like, strict, m, e], [blank, sb, mb, eb]] = results;
        let score = 4 * strict + like - 2 * blank;
        writeln!(s,"{id},{},{},{},{},{},{n},{like},{strict},{blank},{sb},{m},{mb},{e},{eb},{score},{error:.6e}",d.ridge,d.lever,d.omega,o.ratio,o.omega).unwrap();
    }
    run.write("fit", &s);
}
