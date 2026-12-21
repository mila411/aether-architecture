#![forbid(unsafe_code)]
use aether_kindling::{optics::*, *};
#[path = "measure/field.rs"]
mod field;
#[path = "measure/heat.rs"]
mod heat;
#[path = "measure/loss.rs"]
mod loss;
#[path = "measure/series.rs"]
mod series;
#[path = "measure/wave.rs"]
mod wave;
#[path = "measure/work.rs"]
mod work;

fn main() {
    match std::env::args().nth(1).as_deref().unwrap_or("") {
        "thermal" => heat::thermal(),
        "seams" => heat::seams(),
        "repeat" => heat::repeat(false),
        "calibrate" => heat::repeat(true),
        "reuse" => heat::reuse(),
        "grid" => series::grid(),
        "paths" => series::paths(),
        "isolate" => series::isolate(),
        "change" => series::change(),
        "profile" => series::profile(),
        "scale" => series::scale(),
        "breaks" => loss::breaks(),
        "unequal" => loss::unequal(loss::Readout::Unequal),
        "endings" => loss::unequal(loss::Readout::Endings),
        "halfway" => loss::unequal(loss::Readout::Halfway),
        "balance" => loss::balance(),
        "cutoffs" => loss::cutoffs(),
        "cadence" => work::cadence(),
        "field" => field::measure(),
        "turns" => wave::run(false),
        "waveform" => wave::run(true),
        _ => {
            eprintln!("Choose a table listed in docs/kindling/README.md");
            std::process::exit(2)
        }
    }
}
