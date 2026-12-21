use super::*;
use aether_spindrift::bench::*;

pub fn meetings() {
    println!("case,t,pulse,initial,paid,west,east,here,jobs,primary,offer,even,odd,loaded,loose,here_heat,here_hit,here_gain,landed,flight,supply,motion,kinetic,heat,light,reflection,escape,removed,ceiling,error");
    for &name in CASES {
        let mut s = prepare(name);
        let mut lab = Lab::new(&s);
        let mut first = 0;
        for t in 0..=80 {
            let (mut w, mut e, mut x, mut k) = (false, false, Event::default(), Impact::default());
            let loaded = s.sites[MID].loose;
            lab.quench = t == 0 && name == "cold";
            let f = lab.tick(
                &mut s,
                |i| input(name, i, t),
                |i, y| {
                    if i == WEST {
                        w = y.paid()
                    }
                    if i == EAST + usize::from(name == "stagger") {
                        e = y.paid()
                    }
                    if i == MID {
                        x = y
                    }
                    if y.paid() && input(name, i, t).0.ray.energy() > 0. {
                        first += 1
                    }
                },
                |i, y| {
                    if i == MID {
                        k = y
                    }
                },
            );
            let a = s.sites[MID];
            let z = f.end;
            println!("{name},{t},{},{},{},{},{},{},{},{first},{},{},{},{loaded},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
            f.input,lab.initial.energy(),f.paid,bit(w),bit(e),bit(x.paid()),lab.jobs,x.offer,x.light.even,x.light.odd,a.loose,a.heat,k.amount,k.gain(),f.landed,z.flying,z.loose,z.motion,z.kinetic,z.heat,f.light,f.reflection,lab.out,f.removed,s.law().foam.ceiling(z.usable()),lab.error);
        }
    }
}

pub fn swaps() {
    println!("t,paid,prepared,jobs,control_jobs,light_gap,retained_equal,initial_gap,motion_gap,heat_gap,parts_gap,paid_input,prepared_input,error");
    let mut a = prepare("warm");
    let mut b = prepare("substitute");
    let mut l = Lab::new(&a);
    let mut r = Lab::new(&b);
    assert_ne!(a, b);
    assert_eq!(l.initial.energy(), r.initial.energy());
    assert_eq!(l.initial.amount(), r.initial.amount());
    for t in 0..=80 {
        let mut record = [Event::default(); SIZE];
        let f = l.tick(
            &mut a,
            |i| input("warm", i, t),
            |i, e| record[i] = e,
            |_, _| {},
        );
        let mut gap = 0_f64;
        let g = r.tick(
            &mut b,
            |i| input("substitute", i, t),
            |i, y| {
                let x = record[i];
                for (j, k) in x
                    .reflected
                    .components()
                    .into_iter()
                    .zip(y.reflected.components())
                {
                    gap = gap.max((j - k).abs());
                }
                gap = gap
                    .max((x.light.even - y.light.even).abs())
                    .max((x.light.odd - y.light.odd).abs());
            },
            |_, _| {},
        );
        let mut motion = 0_f64;
        let mut heat = 0_f64;
        let mut parts = 0;
        for (x, y) in a.sites.iter().zip(&b.sites) {
            motion = motion
                .max((x.motion.right - y.motion.right).abs())
                .max((x.motion.left - y.motion.left).abs());
            heat = heat.max((x.heat - y.heat).abs());
            parts += x.loose.abs_diff(y.loose);
        }
        for (x, y) in a.stream.iter().zip(&b.stream) {
            parts += HALF * (x.right.abs_diff(y.right) + x.left.abs_diff(y.left))
        }
        println!(
            "{t},{},{},{},{},{gap},{},{},{motion},{heat},{parts},{},{},{}",
            f.paid,
            g.paid,
            l.jobs,
            r.jobs,
            bit(a == b),
            l.initial.energy() - r.initial.energy(),
            l.input,
            r.input,
            l.error.max(r.error)
        );
    }
}
