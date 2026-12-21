use super::*;

pub fn trace() {
    println!("contact,first,second,q1,q2,p1,p2,h1,h2,side1,side2,arrive1,arrive2,u,v,plus,minus,heat,dump,retained,error");
    let mut c = Circuit::default();
    let mut audit = Audit::default();
    for i in 1..=PAST + LENGTH {
        let x = if i <= PAST { past(i, [48, 16]) } else { [H; 2] };
        let r = audit.run(&mut c, x);
        let [a, b] = c.paths;
        println!(
            "{i},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
            x[0].energy(),
            x[1].energy(),
            a.q,
            b.q,
            a.p,
            b.p,
            a.held.energy(),
            b.held.energy(),
            r.launched[0].energy(),
            r.launched[1].energy(),
            r.arrived[0].energy(),
            r.arrived[1].energy(),
            r.arms[0].energy(),
            r.arms[1].energy(),
            r.plus.energy(),
            r.minus.energy(),
            r.heat,
            r.dump,
            c.energy(),
            audit.peak
        );
    }
}

pub fn blocks() {
    println!("wire,past1,past2,drive,block,q1,q2,d1,d2,p_gap,k_gap,u,v,plus,minus,fraction,moving,retained,error");
    for w in Wiring::INITIAL {
        for lengths in [[48, 16], [16, 48], [48, 48]] {
            for name in ["tone", "change", "phase", "loss", "late", "crossed", "dark"] {
                let (mut c, mut audit) = prepared(w, 2, lengths);
                for k in 0..BLOCKS {
                    let b = advance(&mut c, &mut audit, k, |n| readout(name, n));
                    let [a, t] = c.paths;
                    println!(
                        "{},{},{},{name},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
                        w.name(),
                        lengths[0],
                        lengths[1],
                        k + 1,
                        a.q,
                        t.q,
                        b.delta[0],
                        b.delta[1],
                        a.p - t.p,
                        a.coupling() - t.coupling(),
                        b.first,
                        b.second,
                        b.plus,
                        b.minus,
                        frac(b.minus, b.total()),
                        b.matched() as u8,
                        c.energy(),
                        audit.peak
                    );
                }
            }
        }
    }
}

pub fn domain() {
    println!("wire,flight,past1,past2,drive,amplitude,initial_gap,final_gap,first_block,matched_blocks,last_four,u,v,minus,fraction,final_fraction,retained,error");
    for w in [Wiring::Cross, Wiring::Reverse, Wiring::Cut] {
        for flight in [1, 2, 3, 4, 6, 8, 13, 21, 34] {
            for lengths in [[48, 16], [16, 48], [48, 48], [96, 0], [128, 0]] {
                for name in ["tone", "change"] {
                    for amp in [0.25, 0.5, 0.75, 1., 1.25, 1.5, 2.] {
                        let (mut c, mut audit) = prepared(w, flight, lengths);
                        let gap = c.paths[0].q - c.paths[1].q;
                        let mut matches = 0;
                        let mut tail = 0;
                        let mut first = String::new();
                        let mut b = Block::default();
                        let (mut u, mut v, mut m) = (0., 0., 0.);
                        for k in 0..BLOCKS {
                            b = advance(&mut c, &mut audit, k, |n| {
                                readout(name, n).map(|x| x * amp)
                            });
                            if k >= BLOCKS - 4 {
                                u += b.first;
                                v += b.second;
                                m += b.minus;
                            }
                            if b.matched() {
                                if first.is_empty() {
                                    first = (k + 1).to_string();
                                }
                                matches += 1;
                                tail += 1;
                            } else {
                                tail = 0;
                            }
                        }
                        println!("{},{flight},{},{},{name},{amp},{gap},{},{first},{matches},{},{u},{v},{m},{},{},{},{}",
                            w.name(),lengths[0],lengths[1],c.paths[0].q-c.paths[1].q,(tail>=4) as u8,frac(m,u+v),frac(b.minus,b.total()),c.energy(),audit.peak);
                    }
                }
            }
        }
    }
}
