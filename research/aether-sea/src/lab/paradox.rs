//! Alternative constitutions and instruments on one moving support.
//! No experiment can change a trajectory after seeing its readout.
use aether_sea::continuum::{Model, World};
use aether_sea::{Axes, Law, Sea, Shear, Turn};

mod field;
pub mod frames;
mod harbour;
mod heat;
mod loopback;
mod mechanics;
mod memory;
mod optics;
type Check<T = ()> = Result<T, Box<dyn std::error::Error>>;

fn num(x: Option<f64>) -> String {
    x.map_or_else(String::new, |v| format!("{v:.10e}"))
}

fn law() -> Law {
    Law::default().conservative().with_shear(Shear {
        density: 0.25,
        rigidity: 1.,
        tau: 2.,
        axes: Axes::All,
        thinning: Some(1.6e-5),
    })
}
fn empty(n: usize, width: f64) -> Check<Sea> {
    Ok(Sea::new([n; 2], width / n as f64, law(), |_, _| {
        Turn::default()
    })?)
}
fn material() -> Model {
    use aether_sea::continuum::Gravity;
    Model {
        longitudinal: 1.5,
        gravity: Gravity::Contrast(0.008),
        dilation: 0.09,
        drag: 0.012,
        induction: 0.4,
        ..Model::default()
    }
}

pub fn run(args: &[String]) -> Check {
    let tokens = args.iter().map(String::as_str).collect::<Vec<_>>();
    match tokens.as_slice() {
        [] => harbour::identity(false),
        ["identity"] => harbour::identity(true),
        ["modes"] => mechanics::modes(),
        ["orbit"] => optics::orbit(),
        ["cycle"] => loopback::cycle(),
        ["intervals"] => loopback::intervals(),
        ["ring", args @ ..] => loopback::record(args),
        ["periods"] => loopback::periods(),
        ["colours"] => optics::colours(),
        ["memory"] => memory::memory(),
        ["transport"] => optics::transport(),
        ["calibrate"] => optics::calibrate(),
        ["classes"] => optics::classes(),
        ["gravity"] => mechanics::gravity(),
        ["pressure"] => mechanics::pressure(),
        ["wind"] => mechanics::wind(),
        ["exterior"] => mechanics::exterior(),
        ["contact"] => mechanics::contact(),
        ["witness"] => harbour::witness(),
        ["heat"] => heat::heat(),
        ["recycle"] => harbour::recycle(),
        ["torque"] => field::torque(),
        _ => harbour::instrument(&tokens),
    }
}
