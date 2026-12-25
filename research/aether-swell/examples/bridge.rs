use aether_swell::melt::{
    Fluid,
    Transport::{self, Linear, Pairs},
};
use aether_weft::{harvest::Sweep, Material, Ring};

fn run(word: &str, transport: Transport, n: usize) -> [f64; 5] {
    let mut f = Fluid::prepare(word, transport, 0.25).unwrap();
    let start = f.snapshot();
    let mut top = 0.;
    let mut when = 0.;
    let mut error = 0.0_f64;
    let mut last = start;
    f.evolve(1. / n as f64, 12 * n, |i, f| {
        let s = f.snapshot();
        assert!(s.entropy_cost <= last.entropy_cost + 1e-11);
        if s.height > top {
            top = s.height;
            when = i as f64 / n as f64
        }
        error = error
            .max((s.energy2 - start.energy2).abs())
            .max((s.count - start.count).abs())
            .max(s.momentum.abs());
        last = s;
    })
    .unwrap();
    assert!(error < 1e-10);
    [
        top,
        when,
        last.height,
        start.entropy_cost - last.entropy_cost,
        error,
    ]
}
pub fn bridge() {
    println!("word,weft_delay,weft_shift,weft_turns,linear,pair_top,at,tail_12,drop,max_error");
    for i in 0..128 {
        let word: String = (0..7)
            .rev()
            .map(|j| if (i >> j) & 1 == 0 { 'a' } else { 'b' })
            .collect();
        let old = Ring::prepare(&word, Material::Free)
            .unwrap()
            .orbit(128)
            .unwrap();
        let (time, shift) = old.drift().unwrap_or_default();
        let work = Sweep::new(&word, "1111111").unwrap().hits.len();
        let [linear, ..] = run(&word, Linear, 100);
        let [top, when, end, drop, error] = run(&word, Pairs, 100);
        println!("{word},{time},{shift},{work},{linear:.12},{top:.12},{when:.2},{end:.12},{drop:.12},{error:.12}");
    }
}
pub fn flux() {
    println!("word,transport,reaction,time,local,peak,cost,energy2");
    for word in ["abab", "aaabbab", "aaaa"] {
        for law in [Linear, Pairs] {
            for rate in [0., 0.25] {
                let mut f = Fluid::prepare(word, law, rate).unwrap();
                f.evolve(0.01, 1200, |i, f| {
                    if i < 100 && i % 2 == 0 || i % 20 == 0 {
                        let s = f.snapshot();
                        println!(
                            "{word},{law:?},{rate},{:.2},{:.12},{:.12},{:.12},{:.12}",
                            i as f64 / 100.,
                            f.light()[0],
                            s.height,
                            s.entropy_cost,
                            s.energy2
                        );
                    }
                })
                .unwrap();
            }
        }
    }
}
pub fn refine() {
    println!("word,per_unit,top,at,tail_12,drop,max_error,local_1");
    for word in ["abab", "aaabbab", "ababbba"] {
        for n in [40, 80, 160, 320, 640] {
            let [top, when, end, drop, error] = run(word, Pairs, n);
            let mut f = Fluid::prepare(word, Pairs, 0.25).unwrap();
            f.evolve(1. / n as f64, n, |_, _| {}).unwrap();
            println!(
                "{word},{n},{top:.12},{when:.10},{end:.12},{drop:.12},{error:.12},{:.12}",
                f.light()[0]
            );
        }
    }
}
