use aether_ember::{Emitter, Source};
pub fn run() {
    println!("case,sites,link,fuel,end,crossings,cycles_per_step,power,exchange,remaining,motion,heat,bath,spent_at,last_detected,error");
    for name in [
        "base",
        "passive",
        "still",
        "cut",
        "longer",
        "slow",
        "fast",
        "no_heat_effect",
        "small",
        "short",
        "reverse",
    ] {
        let mut s = Source::default();
        match name {
            "passive" => s.gain = 0.,
            "still" => s.kick = 0.,
            "cut" => s.material.cut = Some(1),
            "longer" => s.material.sites = 3,
            "slow" => s.material.link = 0.07,
            "fast" => s.material.link = 0.09,
            "no_heat_effect" => s.material.softening = 0.,
            "small" => s.kick = 1e-5,
            "short" => s.fuel = 2.,
            "reverse" => s.kick = -s.kick,
            _ => {}
        }
        let mut m = Emitter::new(s).unwrap();
        let start = m.stored();
        let (mut previous, mut escaped, mut bath) = (0., 0., 0.);
        let (mut spent, mut last) = (String::new(), String::new());
        for block in 0..64 {
            let mut crossings = vec![];
            let (mut light, mut exchange) = (0., 0.);
            for k in block * 4096..(block + 1) * 4096 {
                let o = m.step(0.).unwrap();
                let y = o.free;
                if previous <= 0. && y > 0. {
                    crossings.push(k as f64 - previous / (y - previous));
                }
                previous = y;
                light += y * y;
                exchange += o.exchange * o.exchange;
                bath += o.cooled;
                if y * y > 1e-7 {
                    last = (k + 1).to_string();
                }
                if m.fuel() == 0. && spent.is_empty() {
                    spent = (k + 1).to_string();
                }
            }
            escaped += light + exchange;
            let n = crossings.len();
            let frequency = if n >= 2 {
                format!(
                    "{:.12e}",
                    (n - 1) as f64 / (crossings[n - 1] - crossings[0])
                )
            } else {
                String::new()
            };
            let error = (start - escaped - bath - m.stored()).abs();
            println!("{name},{},{},{},{},{n},{frequency},{:.12e},{exchange:.12e},{:.12e},{:.12e},{:.12e},{bath:.12e},{spent},{last},{error:.5e}",
            s.material.sites,s.material.link,s.fuel,(block+1)*4096,light/4096.,m.fuel(),m.stock().motion,m.stock().heat);
        }
    }
}
