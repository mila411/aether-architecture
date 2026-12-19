//! The same stress must carry a wave and resist the passage of a core.
use aether_sea::{Axes, Law, Shear};

mod bodies;
mod exchange;
#[cfg(unix)]
mod process;
mod waves;

type Check<T = ()> = Result<T, Box<dyn std::error::Error>>;

const LINEAR: Shear = Shear {
    density: 0.25,
    rigidity: 4.,
    tau: 2.,
    axes: Axes::All,
    thinning: None,
};
const FLOW: Shear = Shear {
    thinning: Some(2e-6),
    ..LINEAR
};

fn law(s: Shear) -> Law {
    Law::default().conservative().with_shear(s)
}

fn num(x: Option<f64>) -> String {
    x.map_or_else(String::new, |v| format!("{v:.10e}"))
}

fn material(s: Shear) -> String {
    format!(
        "{:?},{},{},{},{},{:.9e}",
        s.axes,
        s.density,
        s.rigidity,
        s.tau,
        num(s.thinning),
        s.speed()
    )
}

const COLUMNS: &str = "axes,rho,g,tau,thin,c_inf";

pub fn run(args: &[String]) -> Check {
    let words = args.iter().map(String::as_str).collect::<Vec<_>>();
    match words.as_slice() {
        [] => compare(),
        ["limit"] => waves::limits(),
        ["limit", rho, g, w, l, f, probe] => waves::limit(
            rho.parse()?,
            g.parse()?,
            w.parse()?,
            l.parse()?,
            f.parse()?,
            probe.parse()?,
        ),
        ["trial", rho, g, tau, rest @ ..] if rest.len() <= 1 => {
            let s = Shear {
                density: rho.parse()?,
                rigidity: g.parse()?,
                tau: tau.parse()?,
                axes: Axes::All,
                thinning: rest.first().map(|x| x.parse()).transpose()?,
            };
            if !(0.75..=16.).contains(&s.speed()) || !(0.25..=1e6).contains(&s.tau) {
                return Err("the short trial resolves speeds 0.75..16 and tau 0.25..1e6".into());
            }
            println!("{HEADER}");
            sample("custom", s)
        }
        #[cfg(unix)]
        ["launch", out, amp @ ..] if amp.len() <= 1 => {
            process::launch(out, amp.first().map_or(Ok(1e-5), |v| v.parse())?)
        }
        #[cfg(unix)]
        ["inspect", path, mode] => process::inspect(path, mode),
        #[cfg(unix)]
        ["sail", path, out, t, mode, seed @ ..] if seed.len() <= 1 => process::sail(
            path,
            out,
            t.parse()?,
            mode,
            seed.first().map_or(Ok(211), |v| v.parse())?,
        ),
        #[cfg(unix)]
        ["peers"] => process::peers(),
        #[cfg(unix)]
        ["echo"] => process::echo(),
        ["slow"] => bodies::slow(),
        ["lifetime"] => bodies::lifetime(false),
        ["lifetime", "fine"] => bodies::lifetime(true),
        ["scale"] => scale(),
        ["modes"] => waves::modes(),
        ["windows"] => exchange::windows(),
        ["pulses"] => waves::pulses(),
        ["bodies"] => bodies::cases(),
        _ => Err("invalid dilemma command or argument count (see sea help)".into()),
    }
}

const HEADER: &str = "case,axes,rho,g,tau,thin,c_inf,eta,impedance,ticks,x24,spin_fraction,\
     heat,error,weak_speed,weak_flux,strong_flux";

// Three independent specimens of the same material. A separate process
// experiment below puts matter and the optical signal into a single tank.
fn sample(name: &str, s: Shear) -> Check {
    let ticks = (8. * s.speed()).ceil().max(40.) as usize;
    let moving = bodies::Trial {
        ticks,
        ..bodies::Trial::default()
    }
    .follow(s, None)?;
    let weak = waves::packet(s, 1e-9, 10, 640)?;
    let strong = waves::packet(s, 1e-4, 10, 640)?;
    println!(
        "{name},{},{:.10e},{:.10e},{ticks},{},{:.9e},{:.9e},{:.9e},{},{:.9e},{:.9e}",
        material(s),
        s.rigidity * s.tau,
        (s.rigidity * s.density).sqrt(),
        num(moving.x),
        moving.spin,
        moving.heat,
        moving.error,
        num(weak.speed),
        weak.flux,
        strong.flux
    );
    Ok(())
}

fn compare() -> Check {
    println!("{HEADER}");
    for (name, s) in [
        (
            "bypass",
            Shear {
                axes: Axes::Light,
                ..LINEAR
            },
        ),
        (
            "surface",
            Shear {
                axes: Axes::Surface,
                ..LINEAR
            },
        ),
        ("all", LINEAR),
        ("flow", FLOW),
        (
            "more_flow",
            Shear {
                thinning: Some(2e-7),
                ..FLOW
            },
        ),
    ] {
        sample(name, s)?;
    }
    Ok(())
}

fn scale() -> Check {
    println!("{HEADER}");
    for c in [1_f64, 2., 4., 8., 16.] {
        let s = Shear {
            density: 1. / c,
            rigidity: c,
            ..LINEAR
        };
        sample("linear", s)?;
        sample(
            "fixed",
            Shear {
                thinning: FLOW.thinning,
                ..s
            },
        )?;
        sample(
            "scaled",
            Shear {
                thinning: Some(2e-6 * (4. / c).powi(3)),
                ..s
            },
        )?;
    }
    Ok(())
}
