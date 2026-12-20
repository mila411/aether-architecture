use super::pairs::END;
use aether_ember::{duet::Duet, junction::Pair, transport::UNIT};
use aether_undertone::apparatus::{PEAK, PERIOD};
pub fn law(factor: f64, fuel: f64) -> Duet {
    let mut d = Duet::default();
    for s in &mut d.sources {
        s.material.link *= factor;
        s.fuel = fuel;
    }
    d
}
pub fn run() {
    println!("scale,free_drift,excursion,visible,bright,dark,frequency,error_from_old,field_split,eligible,balance");
    let target = 3. * PEAK * PEAK / 4.;
    for code in 1000..=1100 {
        let scale = f64::from(code) / 1000.;
        let d = law(scale, 900.);
        let free = d
            .run(END, |_, _| 0.)
            .unwrap()
            .phase(END / 2, END)
            .excursion();
        let record = d.run(END, |_, t| t).unwrap();
        let visible = record.phase(END / 2, 3 * END / 4).visible()
            && record.phase(3 * END / 4, END).visible();
        let drift = record.phase(END / 2, END).excursion();
        let mut src = Pair::new(d, [UNIT; 2]).unwrap();
        let mut check = src.stored();
        let (mut bright, mut dark, mut last) = (0., 0., 0.);
        let mut t = vec![];
        for k in 1..=END / UNIT {
            let b = src.receive().unwrap();
            check -= b.bright.powi(2) + b.dark.powi(2);
            if k > END / UNIT / 2 {
                bright += b.bright.powi(2);
                dark += b.dark.powi(2);
                if last <= 0. && b.bright > 0. {
                    t.push(k as f64 - 1. - last / (b.bright - last));
                }
            }
            last = b.bright;
        }
        let residual = (check - src.stored() - src.exported).abs();
        assert!(residual < 1e-8);
        bright /= (END / UNIT / 2) as f64;
        dark /= (END / UNIT / 2) as f64;
        let freq = (t.len() - 1) as f64 / (t.last().unwrap() - t[0]);
        let err = (freq - 1. / PERIOD as f64).abs();
        let split = (target / bright).sqrt();
        let good = visible && free >= 2. && drift <= 0.125 && bright >= target;
        println!("{scale:.3},{free:.10e},{drift:.10e},{visible},{bright:.12e},{dark:.12e},{freq:.12e},{err:.12e},{split:.12e},{good},{residual:.5e}");
    }
}
