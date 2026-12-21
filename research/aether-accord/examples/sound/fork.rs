use super::*;

pub fn balance() {
    println!(
        "drive,flight,mode,block,initial_gap,gap,side1,side2,minus,total,fraction,moving,error"
    );
    for drive in ["tone", "change", "phase", "loss", "crossed"] {
        for flight in [2, 8, 13, 34] {
            let (initial, audit) = prepared(Wiring::Cross, flight, [48, 16]);
            for mode in ["cross", "reverse", "local", "cut", "equal"] {
                let mut c = initial.clone();
                let mut book = audit;
                c.wiring = match mode {
                    "reverse" => Wiring::Reverse,
                    "local" => Wiring::Local,
                    "cut" => Wiring::Cut,
                    "equal" => Wiring::Equal,
                    _ => Wiring::Cross,
                };
                let delta = |r: &Circuit| r.paths[0].q - r.paths[1].q;
                for k in 0..BLOCKS {
                    let mut b = Block::new(&c);
                    let (mut l, mut r) = (0., 0.);
                    for n in k * WIDTH + 1..=(k + 1) * WIDTH {
                        let x = readout(drive, n);
                        let out = book.run(&mut c, x);
                        b.add(&c, out);
                        l += out.launched[0].energy();
                        r += out.launched[1].energy();
                    }
                    println!(
                        "{drive},{flight},{mode},{},{},{},{l},{r},{},{},{},{},{}",
                        k + 1,
                        delta(&initial),
                        delta(&c),
                        b.minus,
                        b.total(),
                        frac(b.minus, b.total()),
                        b.matched() as u8,
                        book.peak
                    );
                }
            }
        }
    }
}

pub fn readback() {
    println!("drive,after,continuation,side,shape,amplitude,gap,du,dv,dminus,fraction,spent,error");
    for drive in ["tone", "change", "loss", "phase"] {
        let (mut setup, mut audit) = prepared(Wiring::Cross, 2, [48, 16]);
        for k in 0..=BLOCKS {
            if k > 0 {
                advance(&mut setup, &mut audit, k - 1, |n| readout(drive, n));
            }
            if ![0, 1, 2, 4, 16].contains(&k) {
                continue;
            }
            for continuation in ["same", "dark"] {
                for side in ["live", "held"] {
                    for (shape, y) in [
                        ("iH", H.turn(1.)),
                        ("-iH", -H.turn(1.)),
                        ("V", V),
                        ("-V", -V),
                    ] {
                        for a in [1. / 128., 0.25] {
                            let mut book = audit;
                            let (mut base, mut sample) = (setup.clone(), setup.clone());
                            let (mut u, mut v, mut m, mut spend) = (0., 0., 0., 0.);
                            for j in 1..=192 {
                                let x = if continuation == "same" {
                                    readout(drive, k * WIDTH + j)
                                } else {
                                    [DARK; 2]
                                };
                                let refout = book.run(&mut base, x);
                                let input = x.map(|r| if j == 1 { r + y * a } else { r });
                                let out = if side == "held" {
                                    let before = sample.energy();
                                    let r = sample.replace_taps(input, refout.launched);
                                    let extra = power(refout.launched);
                                    book.book(
                                        before,
                                        power(input) + extra,
                                        sample.energy(),
                                        r.exported(),
                                    );
                                    spend += extra;
                                    r
                                } else {
                                    book.run(&mut sample, input)
                                };
                                let [x1, x2] =
                                    std::array::from_fn(|i| out.arms[i] + -refout.arms[i]);
                                u += x1.energy();
                                v += x2.energy();
                                m += 0.5 * (x1 + -x2).energy();
                            }
                            println!("{drive},{},{continuation},{side},{shape},{a},{},{u},{v},{m},{},{spend},{}", k*WIDTH,setup.paths[0].q-setup.paths[1].q,frac(m,u+v),book.peak);
                        }
                    }
                }
            }
        }
    }
}
