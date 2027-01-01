#![forbid(unsafe_code)]
mod common;
use aether_loom::lab::date;
use aether_purl::{
    lab::{observe, thermal, Report, END, RATE},
    Medium, Sea,
};
use std::fmt::Write;
fn field(r: Option<Report>) -> String {
    let p = r.unwrap_or_default();
    let z = p.event;
    let i = if z.ties == 1 { z.i as i64 } else { -1 };
    format!(
        "{},{},{i},{},{},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10}",
        date(r.map(|_| z.t)),
        z.ties,
        z.side,
        date((i >= 0).then_some(z.at)),
        z.depth,
        p.force,
        p.min,
        p.max,
        p.shear,
        p.power
    )
}
fn main() {
    let run = common::Run::start();
    for name in ["warm", "free", "still"] {
        let mut out=String::from("seed,energy,third,initial,first,ties1,i,side1,born1,depth1,f1,min1,max1,shear1,power1,second,ties2,j,side2,born2,depth2,f2,min2,max2,shear2,power2,gap,floor,gone,result,error,violation\n");
        let m = Medium::new(0.25, 1., if name == "free" { 0. } else { 2. }, RATE).unwrap();
        for seed in 0..if run.small { 16 } else { 2048 } {
            let mut w = thermal::<16>(seed, 1.);
            if name == "still" {
                w = Sea::resting(w.line);
            }
            let (h, b) = observe(m, w, END, |_, _, _| {});
            writeln!(
                out,
                "{seed},{:.10},{:.10},{},{},{},{},{:.10e},{},{},{:.4e},{:.4e}",
                b.initial,
                w.third(),
                h.initial,
                field(h.first),
                field(h.second),
                date(h.gap),
                h.floor,
                h.old_gone,
                h.result::<16>(),
                b.error,
                b.violation
            )
            .unwrap();
        }
        run.write(name, &out);
    }
}
