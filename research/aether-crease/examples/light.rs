//! Measurements at the observer. Histories are launched separately.
use aether_crease::{
    alias::{combine, History, Reader},
    echo::Echo,
    inertia,
    instruments::powers,
};
use History::*;
fn label(h: History) -> &'static str {
    h.label()
}
pub fn profiles() {
    println!("history,x,launch,incident,arrival,primary,length,speed,witness,charge1,charge2,positive,negative");
    for h in History::ALL {
        for p in Reader::new(0.5, 0.1)
            .unwrap()
            .observe(h, 32, 512, 32)
            .unwrap()
        {
            if p.x.abs() > 8. {
                continue;
            }
            let [a, b] = p.drive.charge;
            let [x, y] = p.drive.turns;
            println!("{},{:.5},{:.10},{:.10},{:.10},{:.12},{:.10},{:.10},{:.10},{a:.10},{b:.10},{x:.10},{y:.10}",
                label(h),p.x,p.launch.s,p.launch.amp,p.arrival,-p.field,4.+2.*p.energy.extension,p.ray.speed,p.second_power)
        }
    }
}
pub fn emitters() {
    println!("x,launch,first,second,joined,side");
    for i in -128..=128 {
        let x = i as f64 / 32.;
        let p = combine(x).unwrap();
        let u = Two.launch(x).unwrap();
        println!(
            "{x:.5},{:.10},{:.10},{:.10},{:.10},{:.10}",
            u.s, p.emitters[0], p.emitters[1], p.launch, p.side
        );
    }
}
pub fn orders() {
    println!("history,matched,leak,ideal_input,input,returned,heat,signal,advance,positive,negative,travel,charge,unused,leaked,imbalance");
    for h in History::ALL {
        for f in [0., 0.5, 1.] {
            for rate in [0., 0.025, 0.05, 0.1, 0.2, 0.4, 1., 2., 4.] {
                let r = Reader::new(f, rate)
                    .unwrap()
                    .observe(h, 32, 256, 100_000)
                    .unwrap();
                let p = r.last().unwrap();
                let e = p.energy;
                let d = p.drive;
                let err = e
                    .error()
                    .abs()
                    .max((d.total() - e.witness - e.returned).abs());
                println!("{},{f},{rate},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.3e}",
                    label(h),h.energy(),e.input,e.returned,e.heat,e.witness,e.extension,d.turns[0],d.turns[1],d.net(),
                    d.charge.iter().sum::<f64>(),d.unused,d.leakage,err)
            }
        }
    }
}
pub fn equivalence() {
    println!("first,second,radius,steps,peak_drift,clock_drift,extension_gap,heat_gap,order_first,order_second");
    for h in [One, OneTwo] {
        for (radius, n) in [
            (8, 128),
            (16, 128),
            (32, 128),
            (32, 256),
            (32, 512),
            (64, 512),
            (128, 512),
        ] {
            let reader = Reader::new(0.5, 0.1).unwrap();
            let left = reader.observe(h, radius, n, 1).unwrap();
            let right = reader.observe(h.partner(), radius, n, 1).unwrap();
            let mut peak: f64 = 0.;
            let mut time: f64 = 0.;
            for (a, b) in left.iter().zip(&right) {
                peak = peak.max((a.field - b.field).abs());
                time = time.max((a.arrival - b.arrival).abs());
            }
            let (a, b) = (left.last().unwrap(), right.last().unwrap());
            println!(
                "{},{},{radius},{n},{peak:.3e},{time:.3e},{:.12},{:.12},{:.10},{:.10}",
                label(h),
                label(h.partner()),
                a.energy.extension - b.energy.extension,
                a.energy.heat - b.energy.heat,
                a.drive.net(),
                b.drive.net()
            )
        }
    }
}
pub fn masses() {
    println!("first,second,mass,steps,start,last,peak,rms,balance");
    for h in [One, OneTwo] {
        for i in 0..=6 {
            let m = 1. / (1 << i) as f64;
            for n in [4096, 8192] {
                let d = inertia::compare(h, m, n).unwrap();
                println!(
                    "{},{},{m},{n},{:.8},{:.8},{:.10},{:.10},{:.3e}",
                    label(h),
                    label(h.partner()),
                    d.first,
                    d.last,
                    d.peak,
                    d.rms,
                    d.balance
                )
            }
        }
    }
}
pub fn echo() {
    println!("history,fraction,steps,front,path,dose,recirculated,drag,primary,echo,motor,balance,feed_gap");
    for h in History::ALL {
        for f in [0., 0.125, 0.25, 0.5, 0.75, 1.] {
            for n in [128, 512] {
                let a = Echo::new(h, f, n).unwrap();
                let q = a.last();
                println!(
                    "{},{f},{n},{},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.3e},{:.12}",
                    label(h),
                    super::mark(a.first_echo()),
                    q.length,
                    q.dose,
                    q.sent_back,
                    q.heat,
                    q.first_out * (1. - f),
                    q.echo_out,
                    q.motor,
                    q.residual(),
                    f * q.first_out - q.sent_back
                )
            }
        }
    }
}
pub fn arrivals() {
    println!("history,age,primary,echo");
    for h in History::ALL {
        let line = Echo::new(h, 0.5, 512).unwrap();
        for j in 0..=512 {
            let t = 8. + j as f64 / 8.;
            let [a, b] = line.receive(t).unwrap();
            println!("{},{t:.3},{a:.10},{b:.10}", label(h))
        }
    }
}
pub fn ports(native: bool) {
    use aether_swell::interface::Reader as Previous;
    println!("history,matched,primary,signal,reply");
    for h in History::ALL {
        for f in [0., 0.5, 1.] {
            let [a, b] = powers(h, f).unwrap();
            let line = format!("{a:.12} {b:.12}\n");
            let answer = Previous::Order.read([a, b]).unwrap();
            if native {
                let raw = super::execute("crease", &["powers", label(h), &f.to_string()], "");
                assert_eq!(raw, line);
                assert_eq!(
                    super::execute("swell", &["read", "order"], &raw),
                    format!("{answer}\n")
                );
            }
            println!("{},{f},{a:.12},{b:.12},{answer}", label(h))
        }
    }
}
