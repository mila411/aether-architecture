//! Vorticity in an ideal liquid and phase defects in an elastic aether.
//! See docs/notes/THREADS.md for the two hypotheses and their observables.
#[path = "ether3/aperture.rs"]
mod aperture;
#[path = "ether3/audit.rs"]
mod audit;
#[path = "ether3/birth.rs"]
mod birth;
#[path = "ether3/classic.rs"]
mod classic;
#[path = "ether3/curve.rs"]
mod curve;
#[path = "ether3/diagram.rs"]
mod diagram;
#[path = "ether3/echo.rs"]
mod echo;
#[path = "ether3/event.rs"]
mod event;
#[path = "ether3/flash.rs"]
mod flash;
#[path = "ether3/gauss.rs"]
mod gauss;
#[path = "ether3/light.rs"]
mod light;
#[path = "ether3/math.rs"]
mod math;
#[path = "ether3/medium.rs"]
mod medium;
#[path = "ether3/snapshot.rs"]
mod snapshot;

type Result<T = ()> = std::result::Result<T, &'static str>;

const HELP: &str = "Usage: ether3 EXPERIMENT [TRIAL]
With no trial each experiment runs its small check. Larger trials can
take minutes and over a GiB of RAM. See docs/notes/THREADS.md for saved output.

  fluid      check | initial | coarse | fine | resolve
  knots      check | initial | coarse | fine | verify
  birth      check | sample | coarse | fine | offset | offset48 | offset72
             radial | radial48 | radial72 | witness-check | witness
             projection-check | projection
  event      check | sample | coarse | fine | verify | high | time | shift
             radial-check | radial
  audit      check | box | padded | fine | state-check | state
             radial-check | radial | presence-check | presence | onset
  echo       check | coarse | fine | verify
  aperture   check | initial | later
  gauss      check | candidates
  flash      check | sample | coarse | fine | verify | site-check | site
             baseline | read-check | read | read-verify | read-time
  light      check | coarse | fine | verify | padded | memory";

fn main() -> Result {
    let mut args = std::env::args().skip(1);
    let mode = args.next();
    let trial = args.next();
    if args.next().is_some() {
        return Err("too many arguments");
    }
    match mode.as_deref() {
        None | Some("-h" | "--help" | "help") => {
            println!("{HELP}");
            Ok(())
        }
        Some("fluid") => classic::experiment(trial.as_deref()),
        Some("knots") => medium::experiment(trial.as_deref()),
        Some("birth") => birth::experiment(trial.as_deref()),
        Some("gauss") => gauss::experiment(trial.as_deref()),
        Some("flash") => flash::experiment(trial.as_deref()),
        Some("light") => light::experiment(trial.as_deref()),
        Some("echo") => echo::experiment(trial.as_deref()),
        Some("aperture") => aperture::experiment(trial.as_deref()),
        Some("audit") => audit::experiment(trial.as_deref()),
        Some("event") => event::experiment(trial.as_deref()),
        _ => Err("choose fluid, knots, birth, gauss, flash, light, echo, aperture, audit or event"),
    }
}
