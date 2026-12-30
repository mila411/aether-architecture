#![forbid(unsafe_code)]
//! Matched controls, including experiments that only change the load.
#[path = "book/files.rs"]
mod files;
#[path = "book/record.rs"]
mod record;
#[path = "book/screen.rs"]
mod screen;
use aether_lamella::{
    bench::Past,
    cases::{prepare, CASES, MODES},
    MARK, MESHES,
};
fn main() {
    let (dir, sample) = files::output();
    let mut b = record::Book::new(sample);
    for case in CASES {
        for q in MESHES {
            for mode in MODES {
                if mode != "normal" && ![4, 16, 32].contains(&q) {
                    continue;
                }
                for past in Past::ALL {
                    if past != Past::Mixed
                        && (!matches!(mode, "normal" | "skew" | "other")
                            || ![4, 16, 32].contains(&q))
                    {
                        continue;
                    }
                    let t = prepare(case, q, past.name(), mode).unwrap();
                    let small = q == 4
                        && ((mode == "normal" && past == Past::Mixed)
                            || (case == "soft" && past == Past::Equal)
                            || (case == "firm" && mode == "elastic"));
                    b.run(case, mode, t, small);
                }
            }
        }
    }
    for case in ["firm", "soft"] {
        for q in [8, 16, 32] {
            let t = prepare(case, q, "mixed", "normal").unwrap();
            for n in 2..=20 {
                let mut u = t;
                u.setup.bridge.length = [n; 3];
                b.run(case, "length", u, n == 16 && q == 8);
            }
            for i in -4..=12 {
                if i == 0 {
                    continue;
                }
                let mut u = t;
                u.setup.bridge.load.mass *= 2_f64.powi(i);
                b.run(case, "mass", u, i == 1 && q == 8);
            }
            for i in -4..=12 {
                if i == 0 {
                    continue;
                }
                let mut u = t;
                u.setup.bridge.load.limit = MARK * 2_f64.powi(i - 12);
                b.run(case, "limit", u, i == 6 && q == 8);
            }
        }
    }
    b.save(&dir, ["trials", "events", "costs"]);
}
