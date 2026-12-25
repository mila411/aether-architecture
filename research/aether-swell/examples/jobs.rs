use aether_swell::{
    crossing::{power, Crossing as Line, Load, Passage},
    enclosure::{prove, Region::*, SCALE},
    shaft::{Motor, Route::*},
};
fn passed(p: Passage) -> String {
    match p {
        Passage::Reached(t) => format!("{t:.10}"),
        Passage::Short => "short".into(),
        Passage::Boundary => "boundary".into(),
    }
}

pub fn lengths() {
    println!("length,k,overlap,share,first,second,through,other,first_turn,second_turn");
    for j in 0..=80 {
        let d = f64::from(j) / 8.;
        for k in [0., 0.25, 0.5, 0.75, 1.] {
            for p in [-0.8, 0., 0.8] {
                let c = Line::new(k, d, p, 0.5).unwrap();
                let b = c.lifetime();
                println!(
                    "{d},{k},{p},0.5,{:.12},{:.12},{:.12},{:.12},{},{}",
                    b.a,
                    b.b,
                    b.through,
                    b.other,
                    passed(c.passage(Load::First, 1.).unwrap()),
                    passed(c.passage(Load::Second, 1.).unwrap())
                );
            }
        }
    }
}
pub fn crossing() {
    println!("length,k,overlap,time,a,b,reaction,first,second,through,other,travelling,held,remaining,second_power,total");
    for (d, k, p) in [
        (3., 0., 0.8),
        (3., 0.5, 0.8),
        (8., 0.5, 0.8),
        (3., 0.5, 0.),
        (3., 1., 0.8),
        (3., 0.5, -0.8),
    ] {
        let c = Line::new(k, d, p, 0.5).unwrap();
        for j in 0..=160 {
            let t = f64::from(j) / 10.;
            let m = c.at(t).unwrap();
            let s = c.balance(t).unwrap();
            println!("{d},{k},{p},{t:.1},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10}",m.a,m.b,m.arrived,s.a,s.b,s.through,s.other,s.travelling,s.held,s.remaining,power(m.drive_b),s.total());
        }
    }
}
pub fn regions() {
    println!("k,share,first,second,first_turn,second_turn");
    for i in 0..=40 {
        for j in 0..=40 {
            let k = f64::from(i) / 40.;
            let s = f64::from(j) / 40.;
            let c = Line::new(k, 3., 0.8, s).unwrap();
            let z = c.lifetime();
            println!(
                "{k},{s},{:.12},{:.12},{},{}",
                z.a,
                z.b,
                passed(c.passage(Load::First, 1.).unwrap()),
                passed(c.passage(Load::Second, 1.).unwrap())
            );
        }
    }
}

pub fn shafts() {
    println!("route,z,length,time,speed,arrived,second_in,second_power,first,second,travelling,escaped,diverted,remaining,held,total");
    for (path, z, d) in [
        (Coupled, 1., 4.),
        (Locked, 1., 4.),
        (Diverted, 1., 4.),
        (Coupled, 0.1, 4.),
        (Coupled, 3., 4.),
        (Coupled, 1., 10.),
    ] {
        let line = Motor::new(z, d, 0.9, 0.45, path).unwrap();
        for j in 0..=160 {
            let t = f64::from(j) / 10.;
            let x = line.at(t).unwrap();
            let y = line.measure(t, 512).unwrap();
            println!("{path:?},{z},{d},{t:.1},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10}",
                x.speed,x.arrived,x.b,power(x.drive_b),y.first,y.second,y.travelling,y.escaped,y.diverted,y.remaining,y.held,y.total());
        }
    }
}
pub fn motors() {
    println!("z,length,overlap,first_at_front,second_at_front,first_48,second_48,lower_a,upper_a,lower_b,upper_b");
    for j in 0..=80 {
        let z = f64::from(j) / 20.;
        for (d, p) in [
            (0., 0.9),
            (3., 0.9),
            (4., 0.9),
            (4., 0.),
            (4., -0.9),
            (10., 0.9),
        ] {
            let m = Motor::new(z, d, p, 0.45, Coupled).unwrap();
            let x = m.measure(d, 512).unwrap();
            let y = m.measure(48., 2048).unwrap();
            let r = m.limits(4096).unwrap();
            println!(
                "{z},{d},{p},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12}",
                x.first,
                x.second,
                y.first,
                y.second,
                r.first.low,
                r.first.high,
                r.second.low,
                r.second.high
            )
        }
    }
}
pub fn boxes() {
    println!("region,per_unit,scale,at_four_low,at_four_high,first_low,first_high,second_low,second_high,locked_low,locked_high");
    for region in [Nominal, Box, Weak, Heavy, Long] {
        for n in [64, 128, 256, 512, 1024] {
            let c = prove(region, n).unwrap();
            println!(
                "{region:?},{n},{SCALE},{},{},{},{},{},{},{},{}",
                c.first_by_four.low,
                c.first_by_four.high,
                c.first.low,
                c.first.high,
                c.second.low,
                c.second.high,
                c.locked_second.low,
                c.locked_second.high
            );
        }
    }
}
