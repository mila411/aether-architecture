use aether_wake::{guide::*, lab::*, opposite::*, *};

pub fn relay(trace: bool) {
    if trace {
        println!("mask,case,t,x,y,incident,reflected,emitted,motion,common,error");
    } else {
        println!("mask,case,protected,source_first,source_left,source_other,incident,initial,first,peak,peak_at,reflected,emitted,left,error");
    }
    let (warm, gate) = reference();
    let law = Law::default();
    for m in std::iter::once(0).chain(balanced()) {
        if trace && !matches!(m, 0 | 63 | 95 | 111 | 483) {
            continue;
        }
        let (detector, rays, stock, err) = observe(
            if m == 0 { Line::still() } else { signs(m) },
            tapped(),
            false,
        );
        let (a, b) = opposite::<N>(m as u32);
        for (case, initial, material, port) in [
            ("matched", warm, law, Inlet::Matched),
            ("alone", warm, law, Inlet::One),
            ("flat", warm, law, Inlet::Uniform),
            ("cold", Line::still(), law, Inlet::Matched),
            ("frozen", warm, Law::linear(), Inlet::Matched),
        ] {
            let mut first = 0;
            let mut peak = 0.;
            let mut peak_at = 0;
            let mut light = 0.;
            let mut reflection = 0.;
            let mut worst = err;
            let data = listen(&rays, initial, material, port);
            for (j, r) in data.iter().enumerate() {
                if r.emitted >= gate && first == 0 {
                    first = j + 1;
                }
                if r.emitted > peak {
                    peak = r.emitted;
                    peak_at = j + 1;
                }
                light += r.emitted;
                reflection += r.reflected;
                worst = worst.max(r.residual);
                if trace {
                    let Pair(x, y) = j
                        .checked_sub(FLIGHT)
                        .and_then(|i| rays.get(i))
                        .copied()
                        .unwrap_or(ZERO);
                    println!("{m:012b},{case},{},{x:.12e},{y:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.5e}",j+1,r.received,r.reflected,r.emitted,r.motion,r.common,r.residual);
                }
            }
            if !trace {
                let outside = if m == 0 {
                    0.
                } else {
                    N as f64 - stock - detector.total
                };
                println!("{m:012b},{case},{},{},{stock:.12e},{outside:.12e},{:.12e},{:.12e},{first},{peak:.12e},{peak_at},{reflection:.12e},{light:.12e},{:.12e},{worst:.4e}",a||b,detector.first,detector.total,initial.energy(),data[DURATION-1].motion);
            }
        }
    }
}

pub fn cascade() {
    relay(false)
}
pub fn guide() {
    relay(true)
}
