use aether_vigil::{lab::*, *};
use aether_wake::{
    guide::FLIGHT as D,
    history::{
        bench::LAST,
        order::{transmit, Order, Setup},
        *,
    },
};
const PRE: usize = 23;

/// Withdraw the supplied origin of time. Compare the actual former test,
/// its counterfactual open-inlet version, and a permanently live reader.
pub fn wake() {
    println!("case,gap,old_prior,old_after,old_by16,first,positive,episodes,before_end,live_by16,peak,emitted,left,error");
    let start = Worker::new();
    let gate = start.motion.energy() * 0.001;
    let eye = Eye {
        enabled: false,
        ..Eye::default()
    };
    let flat = [1; 12];
    let notch = std::array::from_fn(|i| if LAST >> i & 1 == 0 { 1 } else { -1 });
    for gap in 1..=48 {
        for (kind, a, b, old) in [
            ("early", notch, flat, Some(Order::Early)),
            ("late", flat, notch, Some(Order::Late)),
            ("both_even", flat, flat, Some(Order::Even)),
            ("both_uneven", notch, notch, Some(Order::Uneven)),
            ("one", notch, NOTHING, None),
            ("second", NOTHING, notch, None),
            ("flat", flat, NOTHING, None),
            ("dark", NOTHING, NOTHING, None),
        ] {
            let mut w = start.clone();
            let mut first = 0;
            let mut crossings = 0;
            let mut runs = 0;
            let mut up = false;
            let mut peak = 0f64;
            let mut window = false;
            let mut original = 0;
            let mut prior = 0;
            for j in 0..END {
                let entry = if j == D {
                    a
                } else if j == D + gap {
                    b
                } else {
                    NOTHING
                };
                let r = w.receive(entry, false, eye);
                if j == D + gap {
                    if let Some(o) = old {
                        let (mut copy, h) = transmit(o, gap, Setup::default());
                        assert_eq!(copy, w.motion);
                        prior = h.first;
                        original = (1..=128)
                            .find(|_| copy.step(eye.law).energy() >= gate)
                            .unwrap_or_default();
                    }
                }
                peak = peak.max(r.light);
                let active = r.light >= gate;
                if active {
                    if first == 0 {
                        first = j + 1;
                    }
                    crossings += 1;
                    runs += usize::from(!up);
                    window |= j > D + gap && j <= D + gap + 16;
                }
                up = active;
            }
            let post = if old.is_some() {
                original.to_string()
            } else {
                "na".into()
            };
            let field = |v: String| if old.is_some() { v } else { "na".into() };
            let prior = field(prior.to_string());
            println!("{kind},{gap},{prior},{post},{},{first},{crossings},{runs},{},{window},{peak:.12e},{:.12e},{:.12e},{:.4e}",field((1..=16).contains(&original).to_string()),first>0&&first<=D+gap+1,w.observed.bonds-start.observed.bonds,w.motion.energy(),w.check());
        }
    }
}

pub fn orders() {
    println!("law,gap,case,verdict,first,last,positive,negative,episodes,plus,minus,peak,at,input,reflected,dump,left,error");
    let m = Material::default();
    for (label, material) in [
        ("live", m),
        ("linear", Material { twist: 0., ..m }),
        (
            "still",
            Material {
                turn: 0.,
                twist: 0.,
                ..m
            },
        ),
        (
            "reverse",
            Material {
                turn: -m.turn,
                twist: -m.twist,
                ..m
            },
        ),
        ("separate", Material { exchange: 0., ..m }),
    ] {
        for gap in 0..=96 {
            for (name, x, y) in [
                ("hv", H, V),
                ("vh", V, H),
                ("hh", H, H),
                ("vv", V, V),
                ("h", H, DARK),
                ("v", DARK, V),
                ("dark", DARK, DARK),
            ] {
                let w = Witness {
                    material,
                    ..Witness::default()
                };
                let (r, b, end) = run(w, |t| packet(t, PRE, gap, x, y), END, |_, _, _, _, _| {});
                println!("{label},{gap},{name},{},{},{},{},{},{},{:.12e},{:.12e},{:.12e},{},{:.12e},{:.12e},{:.12e},{:.12e},{:.5e}",r.label(),r.first,r.last,r.positive,r.negative,r.runs,r.plus,r.minus,r.peak,r.at,b.input,b.reflected,b.dumped,end.energy(),b.error);
            }
        }
    }
}

pub fn motion() {
    println!("case,gap,t,h,v,nx,ny,nu,nv,fx,fy,fu,fv,r,l,out_plus,out_minus,arm,escaped,input,left,error");
    for gap in [0, 1, 4, 8, 12, 16, 24, 32, 40, 48, 64, 80, 96] {
        for (label, x, y) in [("hv", H, V), ("vh", V, H), ("hh", H, H), ("h", H, DARK)] {
            run(
                Witness::default(),
                |t| packet(t, PRE, gap, x, y),
                184,
                |t, ray, out, m, b| {
                    let c = out.tap.circular();
                    print!("{label},{gap},{t},{},{}", ray.0 .0, ray.1 .0);
                    for z in [m.near, m.far] {
                        for u in z.components() {
                            print!(",{u:.10e}");
                        }
                    }
                    println!(
                        ",{:.10e},{:.10e},{:.10e},{:.10e},{},{:.10e},{:.10e},{:.10e},{:.4e}",
                        c.0.power(),
                        c.1.power(),
                        out.report.0.power(),
                        out.report.1.power(),
                        out.arm(),
                        b.reflected + b.report + b.dumped,
                        b.input,
                        m.energy(),
                        b.error
                    );
                },
            );
        }
    }
}
