use aether_swell::{
    crossing::power,
    fork::{at, peaks, Origin::*},
    rack::{
        Beam::{self, *},
        Rack::{self, *},
        Track,
    },
    resonator::{self, Contact, Port::*},
};
pub fn fork() {
    println!("separation,time,one,two_early,two_late,arm_a,arm_b,bright,dark,pair_bright,pair_dark,peaks");
    for d in [1., 1.5, 4.] {
        for i in -40..=120 {
            let t = f64::from(i) / 10.;
            let a = at(Split, d, t).unwrap();
            let b = at(Independent, d, t).unwrap();
            assert_eq!(a.arms, b.arms);
            println!(
                "{d},{t:.1},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{}",
                a.sources[0],
                b.sources[0],
                b.sources[1],
                a.arms[0],
                a.arms[1],
                a.ports[0],
                a.ports[1],
                b.ports[0],
                b.ports[1],
                peaks(d).unwrap().len()
            );
        }
    }
}
pub fn extrema() {
    println!("numerator,port,index,age,kind,power");
    for n in [12, 24, 31, 36] {
        for port in [Input, Through] {
            for (i, e) in resonator::extrema(n, port).unwrap().iter().enumerate() {
                println!(
                    "{n},{port:?},{i},{:.12},{},{:.12}",
                    e.age,
                    if e.maximum { "top" } else { "bottom" },
                    e.power
                )
            }
        }
    }
}
pub fn resonance() {
    println!("numerator,time,input,through,side,closed,held,bought,alone,increment");
    let bare = Contact::new(1., 0., 0.).unwrap();
    for n in [12, 24, 31, 36] {
        let c = f64::from(n) / 12.;
        let line = Contact::new(1., c, c).unwrap();
        for i in 0..=200 {
            let t = if i <= 150 {
                f64::from(i) / 50.
            } else {
                3. + f64::from(i - 150) * 0.2
            };
            let a = line.at(t).unwrap();
            let b = line.budget(Some(t)).unwrap();
            let x = bare.budget(Some(t)).unwrap().through;
            println!(
                "{n},{t:.2},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{x:.12},{:.12}",
                power(a.input),
                power(a.through),
                power(a.side),
                power(line.closed_through(t).unwrap()),
                b.held,
                b.through,
                b.through - x
            );
        }
    }
}
pub fn marginal() {
    println!("numerator,re,im,added_input,added_alone,total_input,through,side,increment,closed_increment");
    let bare = Contact::new(1., 0., 0.).unwrap().budget(None).unwrap();
    for n in -48..=48 {
        let c = f64::from(n) / 12.;
        let x = Contact::new(0., c, c).unwrap().budget(None).unwrap();
        let t = Contact::new(1., c, c).unwrap().budget(None).unwrap();
        println!(
            "{n},{c:.12},{c:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12}",
            x.input,
            x.through,
            t.input,
            t.through,
            t.side,
            t.through - bare.through,
            t.input - bare.input
        );
    }
}
fn time(t: Option<f64>) -> String {
    t.map_or_else(|| "unseen".into(), |x| format!("{x:.9}"))
}
pub fn tracks() {
    println!("separation,beam,rack,time,amplitude,q,speed,incident,reflected,delivered");
    for d in [1.5, 6.] {
        for (beam, rack) in [
            (Sum, Teeth),
            (Early, Teeth),
            (Late, Teeth),
            (RootSumSquares, Teeth),
            (Sum, Gap),
            (Sum, Linear),
        ] {
            let x = Track::new(beam, rack, 0.3, 0.54, d).unwrap();
            x.run(16., 6400, |i, s| {
                if i % 40 == 0 {
                    println!(
                        "{d},{beam:?},{rack:?},{:.1},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10}",
                        s.time,
                        x.profile(s.time),
                        s.travel,
                        s.speed,
                        s.input,
                        s.reflected,
                        s.delivered
                    );
                }
            })
            .unwrap();
        }
    }
}
fn row(beam: Beam, rack: Rack, d: f64, n: usize) {
    let x = Track::new(beam, rack, 0.3, 0.54, d)
        .unwrap()
        .run(24., 24 * n, |_, _| {})
        .unwrap();
    let y = x.last;
    println!(
        "{d:.2},{beam:?},{rack:?},{n},{:.12},{:.8e},{},{},{:.12},{:.12},{:.12},{:.8e}",
        y.travel,
        x.rest,
        time(x.first),
        time(x.second),
        y.input,
        y.reflected,
        y.delivered,
        x.error
    );
}
const COLS:&str="separation,beam,rack,per_unit,travel,tail_bound,first,second,incident,reflected,delivered,error";
pub fn travel() {
    println!("{COLS}");
    for j in 0..=60 {
        let d = f64::from(j) * 0.1;
        for (beam, rack) in [
            (Sum, Teeth),
            (Early, Teeth),
            (Late, Teeth),
            (RootSumSquares, Teeth),
            (Sum, Gap),
            (Sum, Linear),
            (Sum, Free),
            (Sum, Uniform),
        ] {
            row(beam, rack, d, 400)
        }
    }
}
pub fn steps() {
    println!("{COLS}");
    for rack in [Teeth, Gap, Linear, Free, Uniform] {
        for n in [50, 100, 200, 400, 800, 1600] {
            row(Sum, rack, 1.5, n)
        }
    }
}
