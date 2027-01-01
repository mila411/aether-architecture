#![forbid(unsafe_code)]
//! Produce just the 15 numbers at one present. The producer is a
//! laboratory. It neither writes to the subject nor reads a table.
use aether_purl::{
    design::Setting,
    lab::{advance, substeps, RATE},
    press::{read, turn, Mode},
    twins::{past, Swap},
    Medium,
};
fn main() -> Result<(), &'static str> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let [name] = args.as_slice() else {
        return Err("choose return, first, other, twin, replay or restart");
    };
    let m = Medium::usual(RATE);
    let (s, [a, b]) = Setting::for_seed(80).unwrap().prepare(0, 0);
    let mut w = a;
    let h = read(m, a, true);
    let event = h.second.unwrap().event;
    let n = substeps(m);
    let j = event.i;
    let ends = event.t * n;
    match name.as_str() {
        "return" => advance(m, &mut w, ends),
        "first" | "other" => {
            w = if name == "first" {
                b
            } else {
                turn(a, s.i, Mode::Axial, 5)
            };
            let e = read(m, w, false).first.unwrap().event;
            assert_eq!((e.i, e.side), (j, event.side));
            advance(m, &mut w, e.t * n);
        }
        "twin" | "replay" => {
            advance(m, &mut w, ends);
            w = Swap::Axial.change(w, j);
            let start = past(m, w, event.t);
            let e = read(m, start, false).first.unwrap().event;
            assert_eq!((e.i, e.t, e.side), (j, event.t, event.side));
            if name == "replay" {
                w = start;
                advance(m, &mut w, ends);
            }
        }
        "restart" => {
            let t = h.gap.unwrap();
            advance(m, &mut w, t * n);
            let e = read(m, w, false).first.unwrap().event;
            assert_eq!((e.i, e.t + t, e.side), (j, event.t, event.side));
            advance(m, &mut w, e.t * n);
        }
        _ => return Err("unknown experiment"),
    }
    let numbers = w.local(j).values().map(|x| format!("{x:.17e}"));
    println!("{}", numbers.join(" "));
    Ok(())
}
