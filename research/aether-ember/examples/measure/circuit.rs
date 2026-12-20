use super::pairs::END;
use aether_ember::{
    circuit::{Circuit, Inspection},
    device::LIT,
    transport::UNIT,
};

fn score(name: &str, c: Circuit, trace: bool) {
    let mut rig = c.build().unwrap();
    let mut audit = Inspection::default();
    let (mut wake, mut last, mut expired) = (0, 0, 0);
    let mut peak = 0_f64;
    let (mut after_in, mut after_out, mut after_work) = (0., 0., 0.);
    let mut ports = [0.; 3];
    let mut old = None;
    let mut changes = 0;
    let mut length = 0;
    let mut long = [0; 3];
    let mut record = [0.; 6];
    for k in 1..=180224 {
        let y = rig
            .step(
                |p| {
                    if name == "cut" && (4096 * UNIT..6144 * UNIT).contains(&p.end) {
                        0.
                    } else {
                        1.
                    }
                },
                |i, x, _| audit.observe(i, x),
            )
            .unwrap();
        let g = y.reading.glow;
        if g.load >= LIT {
            if wake == 0 {
                wake = k;
            }
            last = k;
        }
        peak = peak.max(g.load);
        if expired == 0 && y.reserve == 0. && g.work > 0. {
            expired = k;
        }
        if rig.spent.iter().all(|&t| t > 0 && t + 1024 * UNIT < y.at) {
            after_in += y.beams.dark.powi(2);
            after_out += g.field.powi(2);
            after_work += g.work;
        }
        let p = y.reading.ports;
        if trace {
            for (v, x) in
                record
                    .iter_mut()
                    .zip([y.beams.bright, y.beams.dark, g.field, p[0], p[1], p[2]])
            {
                *v += x * x;
            }
            if k % 128 == 0 {
                let [u, v, z, a, b, d] = record;
                println!("{name},{k},{u:.11e},{v:.11e},{z:.11e},{a:.11e},{b:.11e},{d:.11e},{:.11e},{:.11e},{:.11e}",g.load,y.active,y.reserve);
                record = [0.; 6];
            }
        }
        if rig.spent == [0; 2] {
            for (e, x) in ports.iter_mut().zip(p) {
                *e += x * x;
            }
            if k % 240 == 0 {
                let top = (0..3)
                    .find(|&i| (0..3).all(|j| i == j || ports[i] - ports[j] > 3.2958984375e-8))
                    .filter(|_| ports.iter().sum::<f64>() > 240. * 1e-7);
                if top != old {
                    if old.is_some() && top.is_some() {
                        changes += 1;
                    }
                    length = 0;
                }
                if let Some(i) = top {
                    length += 240;
                    if length == 2160 {
                        long[i] += 1;
                    }
                }
                old = top;
                ports = [0.; 3];
            }
        }
    }
    if trace {
        return;
    }
    let [a, b] = audit.first;
    let p = audit.ports.phase(END / 2, END);
    let visible = audit.ports.phase(END / 2, 3 * END / 4).visible()
        && audit.ports.phase(3 * END / 4, END).visible();
    let lock = visible && p.excursion() <= 0.125;
    let [l, r] = rig.spent;
    let [s, t, u] = long;
    assert!(rig.error() < 1e-7);
    println!("{name},{},{},{},{a},{b},{visible},{:.12e},{:.12e},{:.12e},{lock},{changes},{s},{t},{u},{l},{r},{wake},{last},{expired},{peak:.12e},{after_in:.12e},{after_out:.12e},{after_work:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{:.5e}",
    c.speed,c.fraction,c.path,p.min,p.max,p.excursion(),rig.diverted,rig.initial,rig.exports,rig.stored(),rig.error());
}

pub fn run(trace: bool) {
    if trace {
        println!("case,end,bright,dark,glow,p0,p1,p2,load,pair_fuel,witness_fuel");
        for label in ["base", "cut"] {
            score(label, Circuit::default(), true);
        }
        return;
    }
    println!("case,speed,return_fraction,flight,first_a,first_b,visible,low,high,excursion,bounded,changes,long_a,long_b,long_c,spent_a,spent_b,woke,last,spent_witness,peak,after_input,after_glow,after_work,returned,initial,exports,stored,error");
    for h in [0., 1. / 256., 1. / 64., 1. / 32., 0.125, 0.5, 1.] {
        for path in [1, 4, 8, 12, 16, 24, 32] {
            score(
                "grid",
                Circuit {
                    fraction: h,
                    path,
                    ..Default::default()
                },
                false,
            );
        }
    }
    for name in [
        "base",
        "cut",
        "still",
        "opposite",
        "weak",
        "no_exchange",
        "passive",
        "reverse",
        "jitter",
        "rough",
    ] {
        let mut s = Circuit::default();
        match name {
            "still" => s.speed = 0.,
            "opposite" => s.speed *= -1.,
            "weak" => s.speed *= 1e-4,
            "no_exchange" => s.sources.transmission = 0.,
            "passive" => {
                for q in &mut s.sources.sources {
                    q.fuel = 0.;
                }
                s.receiver_work = 0.;
            }
            "reverse" => s.sources.reverse_ties = true,
            "jitter" | "rough" => {
                for (p, seed) in s.sources.paces.iter_mut().zip([7, 871]) {
                    p.seed = seed;
                    p.jitter = if name == "rough" { 120 } else { 12 };
                }
            }
            _ => {}
        }
        score(name, s, false);
    }
}

pub fn onset() {
    println!("case,floor,arrival_a,arrival_b,visible_a,visible_b");
    for label in ["base", "reverse", "weak", "jitter", "still"] {
        let mut s = Circuit::default();
        match label {
            "reverse" => s.sources.reverse_ties = true,
            "weak" => s.speed *= 1e-4,
            "jitter" => {
                for (p, seed) in s.sources.paces.iter_mut().zip([7, 871]) {
                    p.seed = seed;
                    p.jitter = 12;
                }
            }
            "still" => s.speed = 0.,
            _ => {}
        }
        let mut rig = s.build().unwrap();
        let mut beams = [vec![], vec![]];
        let mut arrival = [0; 2];
        for _ in 0..32768 {
            rig.step(
                |_| 1.,
                |i, y, x| {
                    if x != 0. && arrival[i] == 0 {
                        arrival[i] = y.at;
                    }
                    beams[i].push(y);
                },
            )
            .unwrap();
        }
        for floor in std::iter::once(0.).chain((-18..=-3).map(|e| 10_f64.powi(e))) {
            let [a, b] = beams.each_ref().map(|v| {
                v.iter()
                    .find(|y| y.field.powi(2) > floor)
                    .map_or(0, |y| y.at)
            });
            println!("{label},{floor:.1e},{},{},{a},{b}", arrival[0], arrival[1]);
        }
    }
}
