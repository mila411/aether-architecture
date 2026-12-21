use aether_wake::{
    history::{order::*, *},
    *,
};

fn conditions() -> [(&'static str, Setup); 9] {
    let s = Setup::default();
    [
        ("warm", s),
        ("cold", Setup { cold: true, ..s }),
        (
            "fixed",
            Setup {
                law: Law::linear(),
                ..s
            },
        ),
        ("younger", Setup { age: 384, ..s }),
        ("older", Setup { age: 640, ..s }),
        (
            "turned",
            Setup {
                orientation: 1.,
                ..s
            },
        ),
        (
            "reverse",
            Setup {
                law: Law {
                    reverse: true,
                    ..s.law
                },
                ..s
            },
        ),
        (
            "quarter",
            Setup {
                orientation: -1.,
                ..s
            },
        ),
        ("day", Setup { age: 513, ..s }),
    ]
}

pub fn ordering() {
    let price = Worker::new().motion.energy() * 0.001;
    println!("case,gap,order,start,incident,emitted,reflected,detector,prior_first,motion,common,weak,first,strong,peak,peak_at,light16,light64,light128,remaining,grants,error");
    for (name, setup) in conditions() {
        for gap in 1..=48 {
            for order in [Order::Early, Order::Late, Order::Even, Order::Uneven] {
                let (motion, past) = transmit(order, gap, setup);
                let mut copy = Ring(motion.0);
                let (mut first, mut peak, mut at, mut total) = ([0; 3], 0., 0, 0.);
                let (mut a, mut b) = (0., 0.);
                for t in 1..=128 {
                    let light = copy.step(setup.law).energy();
                    total += light;
                    if light > peak {
                        peak = light;
                        at = t;
                    }
                    for (j, cut) in [0.1, 1., 10.].into_iter().enumerate() {
                        if first[j] == 0 && light >= price * cut {
                            first[j] = t;
                        }
                    }
                    if t == 16 {
                        a = total;
                    }
                    if t == 64 {
                        b = total;
                    }
                }
                let err = past
                    .error
                    .max((copy.energy() + total - motion.energy()).abs());
                assert!(err < 1e-9);
                println!("{name},{gap},{},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{},{:.12e},{:.12e},{},{},{},{peak:.12e},{at},{a:.12e},{b:.12e},{total:.12e},{:.12e},{},{err:.5e}",order.name(),past.start,past.incident,past.emitted,past.reflected,past.detector,past.first,motion.energy(),motion.common(),first[0],first[1],first[2],copy.energy(),service(motion,setup.law));
            }
        }
    }
}
