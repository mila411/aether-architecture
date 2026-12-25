#![forbid(unsafe_code)]
//! All sampling, counts and thresholds live downstream of the flow.
mod bridge;
mod cost;
mod jobs;
mod optics;
mod peers;
fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    assert_eq!(args.len(), 1, "expected a table name");
    match args[0].as_str() {
        "bridge" => bridge::bridge(),
        "flux" => bridge::flux(),
        "refine" => bridge::refine(),
        "ring" => optics::ring(),
        "places" => optics::places(),
        "taps" => optics::taps(),
        "orbit" => optics::orbit(),
        "direction" => optics::direction(),
        "steering" => optics::steering(),
        "late" => optics::late(),
        "duration" => optics::duration(),
        "fork" => cost::fork(),
        "extrema" => cost::extrema(),
        "resonance" => cost::resonance(),
        "marginal" => cost::marginal(),
        "tracks" => cost::tracks(),
        "travel" => cost::travel(),
        "steps" => cost::steps(),
        "lengths" => jobs::lengths(),
        "crossing" => jobs::crossing(),
        "regions" => jobs::regions(),
        "shafts" => jobs::shafts(),
        "motors" => jobs::motors(),
        "boxes" => jobs::boxes(),
        "rises" | "rises-native" => peers::rises(args[0].ends_with("-native")),
        "meters" | "meters-native" => peers::meters(args[0].ends_with("-native")),
        "standby" | "standby-native" => peers::standby(args[0].ends_with("-native")),
        _ => panic!("unknown table"),
    }
}
