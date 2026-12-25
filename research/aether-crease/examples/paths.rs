use aether_crease::arms::{Pair, EXTRA, TAP};
use aether_swell::{
    ellipse::{Arm, Orbit},
    loop_line::Shape,
};
const ARMS: [(&str, Option<f64>, Option<f64>); 6] = [
    ("pinned", None, None),
    ("slow", Some(20.), Some(20.)),
    ("four", Some(4.), Some(4.)),
    ("two", Some(2.), Some(2.)),
    ("one", Some(1.), Some(1.)),
    ("unequal", Some(4.), Some(2.)),
];
pub fn responses() {
    println!("case,age,lag,short,long,power_one,power_two,store_one,store_two,turn_one,turn_two,heat,absorbed,pending");
    for (name, g, h) in ARMS {
        for a in Pair::new(g, h).unwrap().observe(32, 8).unwrap() {
            if a.time > 42. {
                continue;
            }
            let [s, l] = a.delays;
            let [p, q] = a.contrast;
            let [x, y] = a.stored;
            let [u, v] = a.travel;
            println!("{name},{:.9},{:.9},{s:.9},{l:.9},{p:.9},{q:.9},{x:.9},{y:.9},{u:.9},{v:.9},{:.9},{:.9},{:.9}",
                a.time,a.lag,a.heat,a.absorbed,a.remaining)
        }
    }
}
pub fn lengths() {
    println!("case,steps,short,long,first_lag,one,two,stored_one,stored_two,pending,heat,balance");
    for (name, g, h) in ARMS {
        let pair = Pair::new(g, h).unwrap();
        for n in [8, 16, 32, 64] {
            let data = pair.observe(n, n).unwrap();
            let y = data.last().unwrap();
            let [s, l] = pair.ends();
            let [a, b] = y.travel;
            let [x, z] = y.stored;
            println!("{name},{n},{s:.10},{l:.10},{:.10},{a:.10},{b:.10},{x:.3e},{z:.3e},{:.3e},{:.10},{:.3e}",
                data[0].lag,y.remaining,y.heat,y.residual())
        }
    }
}
pub fn pinned() {
    println!("history,age,old_store,store,old_travel,travel");
    let data = Pair::new(None, None).unwrap().observe(64, 32).unwrap();
    for (i, h) in [Shape::Single, Shape::Double].into_iter().enumerate() {
        let orbit = Orbit::new(h, TAP, EXTRA, Arm::Empty).unwrap();
        for s in data.iter().take(101) {
            let t = s.time - 1.;
            let a = orbit.at(t).unwrap();
            println!(
                "{},{t:.10},{:.12},{:.12},{:.12},{:.12}",
                if i == 0 { "one" } else { "two" },
                a.stored[0] - a.stored[1],
                s.stored[i],
                a.travel(),
                s.travel[i]
            )
        }
    }
}
pub fn drag() {
    println!("drag,short,long,lag_at_front,one,two,heat");
    for j in 0..=95 {
        let g = 0.5 + j as f64 / 10.;
        let pair = Pair::new(Some(g), Some(g)).unwrap();
        let data = pair.observe(16, 4096).unwrap();
        let end = data.last().unwrap();
        let [s, l] = pair.ends();
        println!(
            "{g:.1},{s:.9},{l:.9},{:.9},{:.9},{:.9},{:.9}",
            data[0].lag, end.travel[0], end.travel[1], end.heat
        )
    }
}
