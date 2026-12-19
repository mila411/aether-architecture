//! Two independent clocks, two nonidentical emitters, one field.
//! See docs/notes/EXCHANGE.md for the assumptions and playback commands.
#![forbid(unsafe_code)]
#[path = "ether_exchange/birth.rs"]
mod birth;
#[path = "ether_exchange/experiment.rs"]
mod experiment;
#[path = "ether_exchange/judge.rs"]
mod judge;
#[path = "ether_exchange/late.rs"]
mod late;
#[path = "ether_exchange/medium.rs"]
mod medium;
#[path = "ether_exchange/message.rs"]
mod message;
#[path = "ether_exchange/reflection.rs"]
mod reflection;
#[path = "ether_exchange/scatter.rs"]
mod scatter;
#[path = "ether_exchange/station.rs"]
mod station;
#[path = "ether_exchange/table.rs"]
mod table;
#[path = "ether_exchange/trace.rs"]
mod trace;
#[path = "ether_exchange/trials.rs"]
mod trials;
#[path = "ether_exchange/world.rs"]
mod world;
type Result<T = ()> = std::result::Result<T, &'static str>;

const HELP: &str = "Usage: ether_exchange [a|b|lab|both] [trial]
  check (small default), book-check, series, repeat, audit, cuts, near, fine-cuts,
  coarse, fine, finer, time, wide, free, cube, cube-fine,
  left, right, faded, drift
  In both mode only: growth, birth-check, birth, echo-check, echo, band-check, band, reverse,
  scatter-check, scatter, late-check, late, talk-check, talk, talk-fine, talk-wide,
  talk-again-small, talk-again-faded, talk-again, talk-again-fine,
  talk-verify, talk-verify-faded (append to the corresponding small book)
Full trials can take minutes or longer.";

fn main() -> Result {
    let mut args = std::env::args().skip(1);
    let mode = args.next().unwrap_or_else(|| "both".into());
    if matches!(mode.as_str(), "-h" | "--help") {
        println!("{HELP}");
        return Ok(());
    }
    let trial = args.next().unwrap_or_else(|| "check".into());
    if args.next().is_some() {
        return Err(HELP);
    }
    if matches!(
        trial.as_str(),
        "echo" | "echo-check" | "band" | "band-check"
    ) && mode == "both"
    {
        return reflection::run(&trial);
    }
    if matches!(trial.as_str(), "scatter" | "scatter-check") && mode == "both" {
        return scatter::run(trial == "scatter-check");
    }
    if matches!(trial.as_str(), "late" | "late-check") && mode == "both" {
        return late::run(trial == "late-check");
    }
    if trial == "reverse" && mode == "both" {
        return reflection::reverse();
    }
    if trial == "growth" && mode == "both" {
        return experiment::growth();
    }
    if trial.starts_with("talk") && mode == "both" {
        return message::run(&trial);
    }
    if matches!(trial.as_str(), "birth" | "birth-check") && mode == "both" {
        return birth::run(trial == "birth-check");
    }
    if trial == "drift" {
        return experiment::drift(&mode);
    }
    experiment::run(&mode, &trial)
}

#[cfg(test)]
#[path = "ether_exchange/checks.rs"]
mod checks;
