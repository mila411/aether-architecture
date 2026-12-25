use aether_swell::{
    crossing::power,
    ellipse::{
        Arm::{Empty, Filled},
        Orbit,
    },
    loop_line::{
        Loop,
        Shape::{Double, Single},
        CONTRAST as C,
    },
    tap::{
        Tap::{Calibrated, Mixed, Proportional, Quartic},
        Train,
    },
};
use std::f64::consts::{PI, TAU};

pub fn ring() {
    println!("frame,time,r_one,l_one,r_two,l_two,body_one,body_two,kinetic,transfer");
    let x = Loop::new(3).unwrap();
    for i in 0..=384 {
        let t = f64::from(i) * TAU / 128.;
        let a = x.at(Single, C, t).unwrap();
        let b = x.at(Double, C, t).unwrap();
        println!(
            "{i},{t:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12}",
            a.incoming[0],
            a.incoming[1],
            b.incoming[0],
            b.incoming[1],
            a.velocity,
            b.velocity,
            a.kinetic(),
            a.transfer()
        );
    }
}
pub fn places() {
    println!("position,x,rms,centered_rms");
    let line = Loop::new(5).unwrap();
    for j in 0..=64 {
        let x = f64::from(j) * PI / 64.;
        let mut ms = 0.;
        let mut mirror = 0.;
        for i in 0..128 {
            let t = TAU * (3. + f64::from(i) / 128.);
            let diff = |s| {
                let v = |shape| line.inside(shape, C, t, s).unwrap().iter().sum::<f64>();
                v(Single) - v(Double)
            };
            let a = diff(x);
            ms += a * a / 128.;
            mirror += ((a + diff(TAU - x)) / 2.).powi(2) / 128.;
        }
        println!("{j},{x:.12},{:.12},{:.12}", ms.sqrt(), mirror.sqrt());
    }
}
pub fn taps() {
    println!("shape,c,kind,strength,tau,age,mean_gap,min_gap,max_gap,high,left,right,spent_min,spent_max");
    for shape in [Single, Double] {
        for c in [-C, 0.2, C] {
            for tap in [Proportional, Quartic, Mixed, Calibrated] {
                for power in [0., 0.125, 1.] {
                    for tau in [0.25, 1., 8., 256.] {
                        let r = Train::new(shape, c, tap, power, tau).unwrap();
                        let [a, b] = r.mean();
                        for age in [0.4, 2. * tau] {
                            let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
                            let (mut xmin, mut xmax) = (f64::INFINITY, f64::NEG_INFINITY);
                            let (mut high, mut left, mut right) = (0, 0, 0);
                            for j in 0..128 {
                                let s = r.cold(TAU * f64::from(j) / 128., age).unwrap();
                                let gap = s.gap();
                                lo = lo.min(gap);
                                hi = hi.max(gap);
                                xmin = xmin.min(s.incident - s.through);
                                xmax = xmax.max(s.incident - s.through);
                                high += usize::from(gap.abs() > 0.125);
                                left += usize::from(gap > 1e-10);
                                right += usize::from(gap < -1e-10);
                            }
                            println!("{shape:?},{c},{tap:?},{power},{tau},{age},{:.10},{lo:.10},{hi:.10},{high},{left},{right},{xmin:.10},{xmax:.10}",a-b);
                        }
                    }
                }
            }
        }
    }
}

pub fn orbit() {
    println!("frame,time,right_one,right_two,left_one,left_two,vx,vy,mass,ring");
    let a = Orbit::new(Single, 0., PI / 3., Empty).unwrap();
    let b = Orbit::new(Double, 0., PI / 3., Empty).unwrap();
    for i in 0..=288 {
        let t = TAU * f64::from(i) / 96.;
        let u = a.at(t).unwrap();
        let v = b.at(t).unwrap();
        assert_eq!(u.velocity, v.velocity);
        println!(
            "{i},{t:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12}",
            power(u.incoming[0]),
            power(v.incoming[0]),
            power(u.incoming[1]),
            power(v.incoming[1]),
            u.velocity[0],
            u.velocity[1],
            u.kinetic,
            u.on_ring
        );
    }
}
pub fn direction() {
    println!("arm,tap,time,one,two,net_one,net_two,kinetic,on_ring,in_arm,left_store,right_store,left_paid,right_paid,total");
    for arm in [Empty, Filled] {
        for eta in [0., 0.125, 0.5, 0.75, 0.96] {
            let a = Orbit::new(Single, eta, PI / 3., arm).unwrap();
            let b = Orbit::new(Double, eta, PI / 3., arm).unwrap();
            for i in 0..=162 {
                let t = match i {
                    161 => 80.,
                    162 => 120.,
                    _ => f64::from(i) * 0.25,
                };
                let x = a.at(t).unwrap();
                let y = b.at(t).unwrap();
                println!("{arm:?},{eta},{t},{:.14},{:.14},{:.12},{:.12},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10}",
                    x.contrast(),y.contrast(),x.travel(),y.travel(),y.kinetic,y.on_ring,y.in_arm,y.stored[0],y.stored[1],y.radiated[0],y.radiated[1],y.total());
            }
        }
    }
}
pub fn steering() {
    println!("arm,step,length,one_4,two_4,one_infinite,two_infinite");
    for arm in [Empty, Filled] {
        for j in 0..=96 {
            let l = TAU * f64::from(j) / 96.;
            let path = |m| Orbit::new(m, 0.75, l, arm).unwrap();
            let (a, b) = (path(Single), path(Double));
            println!(
                "{arm:?},{j},{l:.12},{:.12},{:.12},{:.12},{:.12}",
                a.at(4.).unwrap().contrast(),
                b.at(4.).unwrap().contrast(),
                a.lifetime_travel(),
                b.lifetime_travel()
            );
        }
    }
}
pub fn duration() {
    println!("arm,budget,tap,odd,decay,age_4,age_12,age_40,age_120,asymptote,total");
    for arm in [Empty, Filled] {
        for j in 0..=96 {
            let eta = f64::from(j) / 100.;
            let x = Orbit::new(Double, eta, PI / 3., arm).unwrap();
            for (budget, x) in [("amplitude", x), ("energy", x.matched())] {
                println!("{arm:?},{budget},{eta},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12}",x.prepared_odd(),x.decay(),
                x.at(4.).unwrap().travel(),x.at(12.).unwrap().travel(),x.at(40.).unwrap().travel(),
                x.at(120.).unwrap().travel(),x.lifetime_travel(),x.at(0.).unwrap().total());
            }
        }
    }
}

pub fn late() {
    println!("frame,time,right_one,right_two,left_one,left_two,vx,vy,one,two");
    let a = Orbit::new(Single, 0.75, PI / 3., Empty).unwrap();
    let b = Orbit::new(Double, 0.75, PI / 3., Empty).unwrap();
    for i in 0..=480 {
        let t = 120. + TAU * f64::from(i) / 160.;
        let u = a.at(t).unwrap();
        let v = b.at(t).unwrap();
        println!(
            "{i},{t:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.14},{:.14}",
            power(u.incoming[0]),
            power(v.incoming[0]),
            power(u.incoming[1]),
            power(v.incoming[1]),
            u.velocity[0],
            u.velocity[1],
            u.contrast(),
            v.contrast()
        );
    }
}
