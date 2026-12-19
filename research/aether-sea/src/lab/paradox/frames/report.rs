//! Compile a portable replay from the published tables. No simulator,
//! file picker, JavaScript dependency or server is needed at viewing time.
//! Keep the full precision tables separate from this presentation copy.
use super::Check;
use crate::lab::replay;
use std::io::Write;
use std::path::Path;

const TABLES: &[&str] = &[
    "frames/slide",
    "frames/grid",
    "frames/strips",
    "frames/free",
    "frames/order",
    "frames/clocks",
    "frames/waits",
    "frames/grains",
    "frames/relays",
    "frames/balance",
    "frames/surface",
    "frames/signals",
    "frames/recurrence",
    "frames/continuous",
    "frames/body",
    "paradox/pulse",
    "paradox/heat",
    "paradox/contact",
    "paradox/torque",
    "paradox/classes",
    "paradox/identity",
];

fn data(docs: &Path, name: &str) -> Check<String> {
    let sample = match name {
        "frames/strips" => Some((4, 2)),
        "frames/surface" => Some((4, 8)),
        _ => None,
    };
    replay::table(docs, name, sample)
}

pub(super) fn compile(docs: &str) -> Check {
    replay::compile(docs, include_str!("observatory.html"), TABLES, data)
}

// A static view for readers without JavaScript. All arrows, endpoint
// counts and times are taken from the same movie as the interactive view.
pub(super) fn figure(docs: &str) -> Check {
    use std::fmt::Write as _;
    let log = data(Path::new(docs), "frames/waits")?;
    let cuts: Vec<_> = log
        .lines()
        .filter(|r| r.starts_with("aligned,0.0002,211,"))
        .collect();
    if cuts.len() < 3 {
        return Err("incomplete waiting sequence".into());
    }
    let mut svg = String::from(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 960 378" role="img" aria-labelledby="title desc" lang="en">
<title id="title">Which of 32 grains can move next?</title>
<desc id="desc">Each arrow selects a partner. Only mutual choices can interact. In the final sample everyone waits to the right.</desc>
<defs>
<path id="arrow" d="M-7 -116H7 M2 -121L7 -116L2 -111" fill="none" stroke="currentColor" stroke-linecap="round" stroke-width="2.3"/>
<circle id="grain" cy="-102" r="3.7" fill="#e8f1f0"/>
</defs>
<rect width="960" height="378" rx="12" fill="#091a24"/>
<g font-family="system-ui, sans-serif" fill="#e8f1f0" text-anchor="middle">
<text x="480" y="34" font-size="19">Only mutual choices can move. Each arrow points to the partner a grain awaits.</text>
"##,
    );
    for (index, row) in [cuts[0], cuts[cuts.len() - 2], cuts[cuts.len() - 1]]
        .iter()
        .enumerate()
    {
        let fields = row.split(',').collect::<Vec<_>>();
        let [_, _, _, events, turn, _, ready, last, choices] = fields.as_slice() else {
            return Err("missing waiting fields".into());
        };
        let events = events.parse::<usize>()?;
        let turn = turn.parse::<f64>()?;
        let ready = ready.parse::<usize>()?;
        let choices = choices.as_bytes();
        let right = |i: usize| choices[i % 32] == b'R';
        if !turn.is_finite()
            || choices.len() != 32
            || !choices.iter().all(|v| matches!(v, b'R' | b'L'))
            || (0..32).filter(|&i| right(i) && !right(i + 1)).count() != ready
            || (index == 2 && (*last != "true" || !choices.iter().all(|&v| v == b'R')))
        {
            return Err("inconsistent waiting graph".into());
        }
        let color = if ready == 0 { "#ffb578" } else { "#75e3db" };
        let cx = 160 + index * 320;
        writeln!(
            svg,
            r##"<g transform="translate({cx} 183)">
<circle r="102" stroke="#34525d" fill="none" stroke-width="2"/>
<text y="-32" fill="#b4cbd2" font-size="15">Ready pairs</text>
<text y="13" fill="{color}" font-size="38" font-weight="600">{ready}</text>
<text y="43" font-size="16">{turn:.4} turns</text>
<text y="159" font-size="19">{events} contacts</text>"##
        )?;
        for i in 0..32 {
            let angle = i as f64 * 360. / 32.;
            let pair = if right(i) {
                !right(i + 1)
            } else {
                right(i + 31)
            };
            let ink = if pair || ready == 0 { color } else { "#90acb5" };
            let dir = if right(i) { 1 } else { -1 };
            writeln!(
                svg,
                r##"<g transform="rotate({angle})" color="{ink}"><use href="#grain"/><use href="#arrow" transform="scale({dir} 1)"/></g>"##
            )?;
        }
        svg.push_str("</g>\n");
    }
    svg.push_str("</g>\n</svg>\n");
    std::io::stdout().lock().write_all(svg.as_bytes())?;
    Ok(())
}
