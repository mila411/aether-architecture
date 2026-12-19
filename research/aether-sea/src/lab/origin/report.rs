//! Offline views of the archived observations. No simulation in the browser.
use super::Check;
use crate::lab::replay;
use std::fmt::Write as _;
use std::io::Write;
use std::path::Path;

const TABLES: &[&str] = &[
    "origin/bonds",
    "origin/scale",
    "origin/leak",
    "origin/causal",
    "origin/release",
    "origin/cover",
    "origin/twins",
    "origin/voices",
    "origin/radar",
    "origin/clocks",
    "origin/silence",
    "origin/service",
];

pub(super) fn compile(docs: &str) -> Check {
    replay::compile(
        docs,
        include_str!("observatory.html"),
        TABLES,
        |path, name| replay::table(path, name, None),
    )
}

struct Mark {
    k: usize,
    red: f64,
    writing: bool,
    primary: usize,
    conflict: usize,
    same: bool,
}

fn window(input: &str, case: &str) -> Check<Vec<Mark>> {
    let mut rows = Vec::new();
    for line in input.lines().skip(1) {
        let columns = line.split(',').collect::<Vec<_>>();
        let [name, seed, k, _, _, _, _, _, red, _, _, writing, primary, conflict, same] =
            columns[..]
        else {
            return Err("expected the silence table".into());
        };
        if name == case && seed == "2" {
            let k = k.parse()?;
            let red: f64 = red.parse()?;
            if k != rows.len() + 1 || !red.is_finite() || red < 0. {
                return Err("invalid light record".into());
            }
            rows.push(Mark {
                k,
                red,
                writing: writing.parse()?,
                primary: primary.parse()?,
                conflict: conflict.parse()?,
                same: same.parse()?,
            });
        }
    }
    if rows.len() != 80 {
        return Err("incomplete silence record".into());
    }
    Ok(rows)
}

pub(super) fn figure(docs: &str) -> Check {
    let input = replay::table(Path::new(docs), "origin/silence", None)?;
    let pause = window(&input, "pause")?;
    let crash = window(&input, "crash")?;
    let shared = pause.iter().take_while(|p| p.same).count();
    let at = pause
        .iter()
        .find(|m| m.k > 48 && m.conflict > 0)
        .ok_or("no conflicting write")?
        .k;
    let mut svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 960 390" role="img" aria-labelledby="title desc" lang="en">
<title id="title">The standby saw the same light as after permanent failure while both sides wrote</title>
<desc id="desc">Trial 2. At emission {at} of the standby, two writes have no causal order. Its records still agree through emission {shared}.</desc>
<rect width="960" height="390" rx="12" fill="#0b1924"/>
<g font-family="system-ui,sans-serif" fill="#e6f1f2">
<text x="32" y="43" font-size="23" font-weight="600">Two writes, one optical record</text>
<text x="926" y="41" font-size="14" text-anchor="end" fill="#a3bdc9">Trial 02 · Emissions by standby A</text>
<path d="M32 78h37" stroke="#72e4ce" stroke-width="3"/>
<text x="80" y="83" font-size="15">Pause</text>
<path d="M183 78h37" stroke="#ffba70" stroke-dasharray="6 4" stroke-width="3"/>
<text x="231" y="83" font-size="15">Permanent stop</text>
<text x="926" y="83" text-anchor="end" font-size="15">Identical readings through emission {shared} of A</text>
"##
    );
    let x = |k: usize| 145. + (k as f64 - 25.) * 22.;
    let y = |v: f64| 109. + (-1. - v.max(1e-7).log10()).clamp(0., 6.) * 21.;
    let end = x(60) + 10.;
    writeln!(
        svg,
        r##"<rect x="134" y="104" width="{}" height="206" fill="#182f3c"/>
<text x="32" y="123" font-size="14">Light</text>
<text x="32" y="146" font-size="13" fill="#a3bdc9">Log scale</text>"##,
        x(48) + 11. - 134.
    )?;
    for power in [1, 3, 5, 7] {
        let py = y(10f64.powi(-power));
        let color = if power == 3 { "#a3bdc9" } else { "#344955" };
        writeln!(
            svg,
            r##"<path d="M134 {py}H{end}" stroke="{color}" stroke-dasharray="3 4"/>
<text x="123" y="{}" text-anchor="end" font-size="13" fill="#bdd2db">1e−{power}</text>"##,
            py + 4.
        )?;
    }
    for (series, color, dash) in [(&pause, "#72e4ce", "none"), (&crash, "#ffba70", "6 5")] {
        write!(
            svg,
            r##"<polyline fill="none" stroke="{color}" stroke-width="3" stroke-dasharray="{dash}" points=""##
        )?;
        for m in &series[24..60] {
            write!(svg, "{:.1},{:.1} ", x(m.k), y(m.red))?;
        }
        svg.push_str("\"/>\n");
    }
    for (py, who) in [(258, "Standby A"), (284, "Primary B")] {
        writeln!(
            svg,
            r##"<text x="32" y="{}" font-size="15">{who}</text>"##,
            py + 13
        )?;
        for m in &pause[24..60] {
            let fill = match (py, m.writing, m.primary > 0) {
                (258, true, _) => "#72e4ce",
                (284, _, true) => "#92bffa",
                _ => "#283e4d",
            };
            writeln!(
                svg,
                r##"<rect x="{}" y="{py}" width="17" height="16" rx="2" fill="{fill}"/>"##,
                x(m.k) - 8.5
            )?;
        }
    }
    for k in (25..=60).step_by(5) {
        writeln!(
            svg,
            r##"<text x="{}" y="330" font-size="14" text-anchor="middle">{k}</text>"##,
            x(k)
        )?;
    }
    writeln!(
        svg,
        r##"<rect x="{}" y="253" width="22" height="52" rx="4" stroke="#ffba70" stroke-width="2" fill="none"/>
<text x="32" y="367" font-size="15" fill="#bdd2db">Bottom rows show writes during the pause trial. B stopped at 25–48. Both wrote at {at}.</text>
</g>
</svg>"##,
        x(at) - 11.
    )?;
    std::io::stdout().lock().write_all(svg.as_bytes())?;
    Ok(())
}
