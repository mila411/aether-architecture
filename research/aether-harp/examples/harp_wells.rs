#![forbid(unsafe_code)]
//! Follow selected wells from the exploratory map. Never start a
//! propagation at the measured arrival time. The three copies share
//! precisely the same prefix up to and including section 16*n.
use aether_harp::{lab::Lab, Intervention, Setup, Spring, Sum};
use std::{env, fmt::Write, fs, path::PathBuf};
const CUTS: [usize; 13] = [13, 16, 20, 21, 24, 28, 29, 37, 45, 53, 61, 69, 77];
const MODES: [(&str, Intervention); 3] = [
    ("keep", Intervention::Untouched),
    ("replace", Intervention::Replace),
    ("loose", Intervention::Disconnect),
];

struct Tables {
    fate: String,
    trace: String,
    profile: String,
    variants: String,
}
impl Tables {
    fn new() -> Self {
        Self{
 fate:"frequency_id,width_id,n,mode,t,q,p,energy,side,first_right,crossings,first_capture,first_release,positive,negative,net,strip,carried,left,free,right,contacts,light,energy_error,p_error,work_error,unresolved\n".into(),
 trace:"frequency_id,width_id,n,mode,tick,q,p,energy,side,strip,transfer,drive\n".into(),
 profile:"frequency_id,width_id,n,t,site,x,q,p,energy,side\n".into(),
 variants:"frequency_id,width_id,n,variant,mu,gear,yield_speed,dose,tap,bias,d,first_energy,first_side,before_q,before_p,second_q,second_energy,second_side,crossings,at_28,third_energy,third_side,contacts,light,error,unresolved\n".into()
 }
    }
}
fn setup(f: usize, w: usize, n: usize) -> Setup {
    let mut s = Setup {
        n,
        ..Setup::default()
    };
    let omega = f as f64 / 16.;
    s.load.spring = Spring::Wells {
        omega,
        d: w as f64 / (2000. * omega),
    };
    s
}

#[derive(Clone, Default)]
struct History {
    crossed: usize,
    first: usize,
    capture: usize,
    release: usize,
    was_right: bool,
    positive: Sum,
    negative: Sum,
}
impl History {
    fn see(&mut self, k: usize, q: f64, side: i32, w: f64) {
        if self.was_right != (q > 0.) {
            self.crossed += 1;
        }
        self.was_right = q > 0.;
        if self.was_right && self.first == 0 {
            self.first = k
        }
        if side == 1 && self.capture == 0 {
            self.capture = k
        }
        if side != 1 && self.capture > 0 && self.release == 0 {
            self.release = k
        }
        if w > 0. {
            self.positive.add(w)
        } else {
            self.negative.add(-w)
        }
    }
}

fn follow(f: usize, w: usize, n: usize, tables: &mut Tables) {
    let s = setup(f, w, n);
    let a = s.load;
    let b = a.barrier().unwrap();
    let Spring::Wells { d, omega } = a.spring else {
        unreachable!()
    };
    let i = n - 1;
    // Prepare a single physical prefix, with no experimental intervention.
    let mut prefix = Lab::new(s);
    let mut hp = History::default();
    for (name, mode) in MODES {
        let mut l = prefix.branch(mode);
        let mut history = if mode == Intervention::Replace {
            History::default()
        } else {
            hp.clone()
        };
        let mut old = history.positive.get() - history.negative.get();
        while l.tick < 77 * n {
            let r = l.step();
            let k = l.tick;
            let pair = l.world().pairs()[i];
            let q = pair.q / d;
            let p = pair.p / (a.mu * omega * d);
            let e = a.density(pair) / b;
            let side = a.confined(pair);
            let transfer = r.cells[i].work / b;
            history.see(k, q, side, transfer);
            if k == 16 * n && mode == Intervention::Untouched {
                prefix = l.clone();
                hp = history.clone();
            }
            if n == 64 && k >= 11 * n && k <= 53 * n && (k % 4 == 0 || r.cells[i].gain != 0.) {
                let total = l.world().receiver_energy();
                writeln!(tables.trace,"{f},{w},{n},{name},{k},{q:.10e},{p:.10e},{e:.10e},{side},{total:.10e},{transfer:.10e},{:.10e}",r.cells[i].drive/(a.mu*omega*d)).unwrap();
            }
            if k % n != 0 {
                continue;
            }
            let v = l.audit();
            assert!(k < 12 * n || v.light() == 0.);
            let t = k / n;
            if !CUTS.contains(&t) {
                continue;
            }
            let mut counts = [0; 3];
            for (j, &z) in l.world().pairs().iter().enumerate() {
                let well = a.confined(z);
                counts[(well + 1) as usize] += 1;
                if n == 64
                    && mode == Intervention::Untouched
                    && matches!(t, 13 | 21 | 28 | 29 | 37 | 45 | 53)
                {
                    let x = (j as f64 + 0.5) / n as f64 - 1.;
                    writeln!(
                        tables.profile,
                        "{f},{w},{n},{t},{j},{x},{:.10e},{:.10e},{:.10e},{well}",
                        z.q / d,
                        z.p / (a.mu * omega * d),
                        a.density(z) / b
                    )
                    .unwrap();
                }
            }
            let pos = history.positive.get();
            let neg = history.negative.get();
            assert!((pos - neg - e).abs() < 1e-8);
            let net = pos - neg - old;
            old = pos - neg;
            let h = &history;
            writeln!(tables.fate,"{f},{w},{n},{name},{t},{q:.16e},{p:.16e},{e:.16e},{side},{},{},{},{},{pos:.16e},{neg:.16e},{net:.16e},{:.16e},{:.16e},{},{},{},{},{:.6e},{:.6e},{:.6e},{:.6e},{:.6e}",h.first,h.crossed,h.capture,h.release,v.receiver,l.carried.get(),counts[0],counts[1],counts[2],l.contacts.len(),v.light(),l.balance_error,l.momentum_error,l.work_error,l.unresolved.get()).unwrap();
        }
    }
}
fn variant(f: usize, w: usize, n: usize, name: &str, t: &mut Tables) {
    let mut s = setup(f, w, n);
    match name {
        "base" => (),
        "light" => s.load.mu = 0.9,
        "heavy" => s.load.mu = 1.1,
        "half" => s.load.mu = 0.5,
        "double" => s.load.mu = 2.,
        "loose" => s.load.gear = 0.9,
        "tight" => s.load.gear = 1.1,
        "left" => s.bias = Some(-0.01),
        "right" => s.bias = Some(0.01),
        "paired" => s.bias = Some(0.),
        "dim" => s.dose = 0.245,
        "bright" => s.dose = 0.255,
        "sensitive" => s.load.yield_speed = 0.12,
        "stiff" => s.load.yield_speed = 0.13,
        "listen" => s.tap = 0.01,
        "take" => s.tap = 1.,
        "pass" => s.gap = None,
        "invert" => s.load.gear = -1.,
        "none" => s.load.gear = 0.,
        _ => panic!(),
    }
    let i = n - 1;
    let a = s.load;
    let b = a.barrier().unwrap();
    let Spring::Wells { d, omega } = a.spring else {
        unreachable!()
    };
    let mut l = Lab::new(s);
    let mut h = History::default();
    write!(
        t.variants,
        "{f},{w},{n},{name},{},{},{},{},{},{},{:.16e}",
        a.mu,
        a.gear,
        a.yield_speed,
        s.dose,
        s.tap,
        s.bias.map_or("sampled".into(), |v| v.to_string()),
        d
    )
    .unwrap();
    for k in 1..=29 * n {
        let r = l.step();
        let pair = l.world().pairs()[i];
        if k % n == 0 {
            l.audit();
        }
        let side = a.confined(pair);
        let q = pair.q / d;
        let e = a.density(pair) / b;
        h.see(k, q, side, r.cells[i].work / b);
        if k % n != 0 {
            continue;
        }
        match k / n {
            13 => write!(t.variants, ",{e:.10e},{side}"),
            20 => write!(t.variants, ",{q:.10e},{:.10e}", pair.p / (a.mu * omega * d)),
            21 => write!(t.variants, ",{q:.10e},{e:.10e},{side}"),
            28 => write!(t.variants, ",{},{side}", h.crossed),
            29 => write!(t.variants, ",{e:.10e},{side}"),
            _ => continue,
        }
        .unwrap();
    }
    let light = l.audit().light();
    writeln!(
        t.variants,
        ",{},{light:.10e},{:.6e},{:.6e}",
        l.contacts.len(),
        l.balance_error.max(l.momentum_error).max(l.work_error),
        l.unresolved.get()
    )
    .unwrap();
}
fn main() {
    let mut args = env::args_os().skip(1);
    let first = args.next().expect("harp_wells [--sample] NEW_DIRECTORY");
    let sample = first == "--sample";
    let out = PathBuf::from(if sample { args.next().unwrap() } else { first });
    assert!(args.next().is_none());
    fs::create_dir(&out).unwrap();
    let mut t = Tables::new();
    for (f, w) in [(14, 22), (14, 40), (19, 19)] {
        for n in [16, 24, 32, 48, 64, 96, 128, 192, 256] {
            if !sample || n == 64 {
                follow(f, w, n, &mut t);
            }
        }
        for n in [32, 64, 128] {
            if sample && n != 64 {
                continue;
            }
            for df in -2..=2 {
                for dw in -2..=2 {
                    variant(
                        f.checked_add_signed(df).unwrap(),
                        w.checked_add_signed(dw).unwrap(),
                        n,
                        "base",
                        &mut t,
                    );
                }
            }
            for variant_name in [
                "light",
                "heavy",
                "half",
                "double",
                "loose",
                "tight",
                "left",
                "right",
                "paired",
                "dim",
                "bright",
                "sensitive",
                "stiff",
                "listen",
                "take",
                "pass",
                "invert",
                "none",
            ] {
                variant(f, w, n, variant_name, &mut t);
            }
        }
        if sample {
            break;
        }
    }
    for (name, data) in [
        ("wells", t.fate),
        ("well_trace", t.trace),
        ("well_sites", t.profile),
        ("well_changes", t.variants),
    ] {
        assert!(data.len() < 1_480_000);
        fs::write(out.join(format!("{name}.csv")), data).unwrap();
    }
}
