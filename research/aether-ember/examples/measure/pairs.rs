use aether_ember::{
    duet::{Duet, Record},
    transport::UNIT,
};

pub const END: u64 = 32768 * UNIT;
const HEADER:&str="turns_a,turns_b,power_a,power_b,frequency_a,frequency_b,low,high,drift,excursion,early,late,visible,bounded,free_excursion,credit,stored,in_flight,escape,missed,bath,error";

fn summary(r: &Record, start: u64, end: u64, control: f64) -> String {
    let p = r.phase(start, end);
    let q = r.phase(start, (start + end) / 2);
    let s = r.phase((start + end) / 2, end);
    let visible = q.visible() && s.visible();
    let bounded = visible && p.excursion() <= 0.125;
    let credit = bounded && control >= 2.;
    format!("{},{},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{visible},{bounded},{control:.12e},{credit},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.5e}",
        p.cycles[0],p.cycles[1],p.power[0],p.power[1],p.means[0],p.means[1],p.min,p.max,p.change,p.excursion(),q.excursion(),s.excursion(),r.stored,r.flight,r.escaped,r.mismatch,r.cooled,r.error())
}

pub fn grid() {
    println!("detune,delay,transmission,{HEADER}");
    for detune in [-40, -20, 0, 10, 20, 40, 80] {
        let mut law = Duet::default();
        law.sources[1].material.link =
            law.sources[0].material.link * (1. + f64::from(detune) / 1000.);
        let free = law.run(END, |_, _| 0.).unwrap();
        let drift = free.phase(END / 2, END).excursion();
        for delay in [1, 4, 8, 12, 16, 20, 24, 28, 32] {
            law.flight = UNIT * delay;
            for t in [0., 0.125, 0.25, 0.5, 0.75, 0.9] {
                law.transmission = t;
                let run = law.run(END, |_, x| x).unwrap();
                println!(
                    "{detune},{delay},{t},{}",
                    summary(&run, END / 2, END, drift)
                );
            }
        }
    }
}
