//! The cost of a measurement and the travel time of a response.
use crate::{
    lab::{fusion::ALL, replay},
    Check,
};
use aether_sea::{
    continuity::local::{Budget, Cell, Coupling, Law, Medium},
    Result,
};
use std::f64::consts::{PI, TAU};

pub mod afterlight;
mod blackout;
mod contact;
mod detector;
mod field;
mod legacy;
mod optics;
mod trials;
use detector::*;
use field::*;

fn law(name: &str) -> Result<Law> {
    let base = Law::default();
    Ok(match name {
        "instant" => Law { lag: 0, ..base },
        "wave" => base,
        "fast" => Law {
            rate: 8 * base.cells,
            ..base
        },
        _ => return Err("choose instant, wave or fast"),
    })
}
const LAWS: [&str; 3] = ["instant", "wave", "fast"];

fn action(side: &str, dose: &str, protocol: &str) -> Check<Action> {
    let side = match side {
        "a" => "a",
        "b" => "b",
        "both" => "both",
        _ => return Err("expected a, b or both".into()),
    };
    let fraction: f64 = dose.parse()?;
    if !(0. ..=1.).contains(&fraction) {
        return Err("expected a fraction in [0,1]".into());
    }
    let protocol = match protocol {
        "once" => Protocol::Once,
        "blind" => Protocol::Blind,
        "train" => Protocol::Train,
        "bright" => Protocol::Bright,
        "ask" => Protocol::Ask,
        "reply" => Protocol::Reply,
        _ => return Err("expected once, blind, train, bright, ask or reply".into()),
    };
    Ok(Action {
        side,
        fraction,
        protocol,
    })
}

pub fn run(args: &[String]) -> Check {
    let words = args.iter().map(String::as_str).collect::<Vec<_>>();
    match words.as_slice() {
        [] | ["course"] => trials::course(false)?,
        ["profiles"] => trials::course(true)?,
        ["run", code, channel, side, dose, protocol, extra @ ..]
            if extra.is_empty() || extra == ["stop"] =>
        {
            let exposure = action(side, dose, protocol)?;
            let start = Prep::new(law(channel)?).start(code)?;
            trials::header(false);
            trials::record(&start, code, channel, exposure, !extra.is_empty(), false)?;
        }
        ["matrix"] => trials::matrix()?,
        ["controls"] => trials::controls()?,
        ["equal"] => optics::feedback::equal()?,
        ["stops"] => optics::feedback::stops()?,
        ["transfer"] => optics::feedback::transfer()?,
        ["reach"] => trials::reach()?,
        ["echo"] => blackout::refinement()?,
        ["dense"] => trials::dense()?,
        ["long"] => trials::long()?,
        ["legacy"] => legacy::run()?,
        ["blackout"] => blackout::run()?,
        ["cone"] => contact::cone()?,
        ["effects"] => contact::effects()?,
        ["measure", code, port, dose] => {
            optics::measure(code, port, action("both", dose, "once")?)?
        }
        ["read", rest @ ..] if rest.len() <= 1 => {
            optics::read(rest.first().copied().unwrap_or("5").parse()?)?
        }
        ["receipts"] => optics::receipts_table()?,
        ["feedback"] => optics::feedback::feedback()?,
        ["trials"] => optics::trials()?,
        ["report", rest @ ..] if rest.len() <= 1 => replay::compile(
            rest.first().copied().unwrap_or("docs"),
            include_str!("backaction/observatory.html"),
            &[
                "backaction/course",
                "backaction/profiles",
                "backaction/cone",
                "backaction/long",
                "backaction/blackout",
                "backaction/feedback",
                "backaction/stops",
                "backaction/equal",
            ],
            |p, n| {
                let data = replay::table(p, n, None)?;
                // The display only needs one blackout port and the final
                // decision per listener. Keep the full tapes in the archive.
                if !matches!(n, "backaction/blackout" | "backaction/feedback") {
                    return Ok(data);
                }
                let mut compact = String::new();
                for (i, line) in data.lines().enumerate() {
                    let keep = if n == "backaction/blackout" {
                        line.split(',').nth(8) == Some("a") && !line.contains(",none,")
                    } else {
                        line.split(',').nth(5) == Some("1")
                    };
                    if i == 0 || keep {
                        compact.push_str(line);
                        compact.push('\n');
                    }
                }
                Ok(compact)
            },
        )?,
        _ => return Err("unknown backaction command or arguments, see sea help".into()),
    }
    Ok(())
}
