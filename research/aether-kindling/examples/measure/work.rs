use super::*;
/// Replay of the original isolated tap. The job history has no path
/// back into the emitting body until the return experiment.
pub fn cadence() {
    println!("case,price,period,phase,jobs,empty,overlap,first0,last0,first1,last1,first2,last2,ordered,continuous");
    for name in ["first", "relay", "death", "tied"] {
        let mut q = flash();
        if name == "tied" {
            q = [q[0]; 3];
        }
        let mut a = World::new(
            if name == "first" {
                Law::default()
            } else {
                relay()
            },
            Route::Forward,
            FLIGHT,
            q,
        );
        let mut stream = Vec::new();
        for t in 0..1024 {
            // After death: divert every new launch, never erase a packet.
            let c = a.expose([name != "death" || t < 256, true, true]);
            stream.push(c.output.map(|r| TAP * energy(&r.field)));
        }
        for price in [1e-6, 1e-5, 1e-4] {
            for period in [1, 8, 16, 32, 64, 128] {
                for phase in 1..=period {
                    let (mut local, mut first, mut last) = ([0.; 3], [0; 3], [0; 3]);
                    let (mut empty, mut overlap, mut jobs, mut last_blank) = (0, 0, 0, 0);
                    let mut gap = false;
                    let mut started = false;
                    for (index, r) in stream.iter().enumerate() {
                        let t = index + 1;
                        for i in 0..3 {
                            local[i] = 0.75 * local[i] + r[i];
                        }
                        if index % period + 1 != phase {
                            continue;
                        }
                        jobs += 1;
                        let mut n = 0;
                        for i in 0..3 {
                            if name == "death" && t > 256 && i == 0 {
                                continue;
                            }
                            if local[i] >= price {
                                n += 1;
                                local[i] -= price;
                                if first[i] == 0 {
                                    first[i] = t;
                                }
                                last[i] = t;
                            }
                        }
                        if n == 0 {
                            empty += 1;
                            last_blank = t;
                        } else {
                            if started && last_blank > 0 {
                                gap = true;
                            }
                            started = true;
                            last_blank = 0;
                        }
                        overlap += usize::from(n > 1);
                    }
                    let ordered =
                        first[0] > 0 && last[0] < first[1] && last[1] < first[2] && overlap == 0;
                    println!("{name},{price},{period},{phase},{jobs},{empty},{overlap},{},{},{},{},{},{},{ordered},{}",first[0],last[0],first[1],last[1],first[2],last[2],ordered&&!gap);
                }
            }
        }
    }
}
