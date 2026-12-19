//! Reduce the unquoted CSV from plastic_lab. No simulation or Cargo dependencies.
//! Usage: plastic_summary pairs|focus|flux|aperture|widths|connectivity A.csv B.csv [A2.csv B2.csv ...]
//!        plastic_summary readouts|exchange|sections|history FILE.csv ...
#[path = "thermal/records.rs"]
mod records;
use records::{mesh_scale, number, span, Result, Table};
use std::io::{self, Write};

const USAGE: &str = concat!(
    "plastic_summary pairs|focus|flux|aperture|widths|connectivity A.csv B.csv [A2.csv B2.csv ...]\n",
    "plastic_summary readouts|exchange|sections|history FILE.csv ..."
);
const PAIRS: &str = concat!(
    "case_a,case_b,wait,background,input,share_aa,share_ab,half_pp,band_pp,",
    "x7_pp,x11_pp,x15_pp,x19_pp,matched,opposite,peak_aa,peak_ba,peak_ab,peak_bb"
);
const FLUX: &str = concat!(
    "case_a,case_b,wait,background,input,n_half,n_band,min_half_pp,max_half_pp,lateral,",
    "half6_pp,half12_pp,half18_pp,band6_pp,band12_pp,band18_pp,matched18,opposite18"
);
const APERTURE: &str = concat!(
    "case_a,case_b,wait,background,x,blank_a,blank_b,same_a,same_b,other_a,other_b,",
    "band_vs_blank_pp,band_vs_other_pp,half_vs_blank_pp,total_vs_blank_pp,share_vs_blank_pp"
);
const WIDTHS: &str = concat!(
    "case_a,case_b,wait,background,x,kind,",
    "blank_weight,blank_band,blank_offset,blank_width,blank_radius,",
    "same_weight,same_band,same_offset,same_width,same_radius,",
    "other_weight,other_band,other_offset,other_width,other_radius"
);
const FOCUS: &str =
    "case_a,case_b,wait,background,half_same,half_other,band_same,band_other,peak_same,peak_other";
const EXCHANGE: &str = "case,wait,path,samples,mismatch,forward_rms,reverse_rms";
const SECTIONS: &str = "case,wait,x,excess_a,excess_b,rest_a,rest_b,compact_a,compact_b";
const HISTORY: &str = "case,quiet_5,quiet_6,max_abs_error,max_momentum,max_angular,min_sampled_j";

// Hold the source waveform fixed. Exchange only the side that wrote the sheet.
fn pairs(a: &Table, b: &Table, out: &mut impl Write) -> Result<()> {
    if a.header != b.header {
        return Err("different schemas".into());
    }
    let w = a.column("wait")?;
    let g = a.column("background")?;
    let input = a.column("input")?;
    let peak = [a.column("peak_a")?, a.column("peak_b")?];
    let mut count = 0;
    for x in &a.rows {
        if !matches!(x[input].as_str(), "broad" | "fixed") {
            continue;
        }
        let Some(y) = b
            .rows
            .iter()
            .find(|y| x[w] == y[w] && x[g] == y[g] && x[input] == y[input])
        else {
            continue;
        };
        write!(out, "{},{},{},{},{}", a.name, b.name, x[w], x[g], x[input])?;
        for key in ["half", "band", "x7", "x11", "x15", "x19"] {
            let i = a.column(&format!("{key}_a"))?;
            let j = a.column(&format!("{key}_b"))?;
            let fraction = |row: &[String]| -> Result<f64> {
                let (p, q) = (number(&row[i]), number(&row[j]));
                if p < 0. || q < 0. || p + q <= 0. {
                    return Err("no positive measured signal".into());
                }
                Ok(p / (p + q))
            };
            let (u, v) = (fraction(x)?, fraction(y)?);
            if key == "half" {
                write!(out, ",{u},{v}")?;
            }
            write!(out, ",{}", 50. * (u - v))?;
        }
        let (i, j) = (a.column("half_a")?, a.column("half_b")?);
        let same = 0.5 * (number(&x[i]) + number(&y[j]));
        let other = 0.5 * (number(&x[j]) + number(&y[i]));
        let [u, v] = peak;
        writeln!(out, ",{same},{other},{},{},{},{}", x[u], x[v], y[u], y[v])?;
        count += 1;
    }
    if count == 0 {
        return Err("no common broad readouts".into());
    }
    Ok(())
}

// Keep each focused emitter and the matching receiving aperture fixed.
// A single through-column value is signed energy divided by the input
// work. Compare the same physical measurement after three histories.
#[derive(Clone, Copy)]
struct Aperture {
    half: [usize; 2],
    band: [usize; 2],
}

impl Aperture {
    fn measure(&self, rows: &[Vec<String>], x: usize, side: usize) -> Result<[f64; 4]> {
        let row = &rows[4 * x + 2 + side]; // fixed_a or fixed_b
        let band = number(&row[self.band[side]]);
        let half = number(&row[self.half[side]]);
        let total = half + number(&row[self.half[1 - side]]);
        if !(total.is_finite() && total > 0.) {
            return Err("nonpositive net forward transport".into());
        }
        Ok([band, half, total, band / total])
    }

    fn write(
        &self,
        out: &mut impl Write,
        label: &str,
        blank: &[Vec<String>],
        a: &[Vec<String>],
        b: &[Vec<String>],
    ) -> Result<()> {
        for x in 6..19 {
            let sides = |left, right| -> Result<_> {
                Ok([self.measure(left, x, 0)?, self.measure(right, x, 1)?])
            };
            let base = sides(blank, blank)?;
            let same = sides(a, b)?;
            let other = sides(b, a)?;
            write!(out, "{label},{x}")?;
            for [u, v] in [base, same, other] {
                write!(out, ",{},{}", u[0], v[0])?;
            }
            // Subtract the appropriate reference for each emitter BEFORE
            // averaging, so identical histories yield an exact zero.
            let delta = |i: usize, reference: [[f64; 4]; 2]| {
                50. * ((same[0][i] - reference[0][i]) + (same[1][i] - reference[1][i]))
            };
            writeln!(
                out,
                ",{},{},{},{},{}",
                delta(0, base),
                delta(0, other),
                delta(1, base),
                delta(2, base),
                delta(3, base)
            )?;
        }
        Ok(())
    }
}

// Net transfer through columns 6..18, entirely outside the emitting and
// absorbing strips. A positive lateral transfer points toward the side
// that wrote the medium, irrespective of its location on the grid.
fn flux(a: &Table, b: &Table, focused: bool, out: &mut impl Write) -> Result<()> {
    if a.header != b.header || a.rows.len() != b.rows.len() {
        return Err("unequal flux tables".into());
    }
    let w = a.column("wait")?;
    let g = a.column("background")?;
    let input = a.column("input")?;
    let x = a.column("x")?;
    let cross = a.column("to_b")?;
    let halves = [a.column("half_a")?, a.column("half_b")?];
    let bands = [a.column("band_a")?, a.column("band_b")?];
    let mut reference = None;
    let aperture = Aperture {
        half: halves,
        band: bands,
    };
    for (u, v) in a.rows.chunks(24 * 4).zip(b.rows.chunks(24 * 4)) {
        if u.len() != 24 * 4 {
            return Err("incomplete flux sample".into());
        }
        for (k, (p, q)) in u.iter().zip(v).enumerate() {
            if p[w] != u[0][w]
                || p[g] != u[0][g]
                || p[input] != ["broad", "fixed", "fixed_a", "fixed_b"][k % 4]
                || p[x].parse::<usize>()? != k / 4
                || [w, g, input, x].iter().any(|&i| p[i] != q[i])
            {
                return Err("unordered or mismatched flux samples".into());
            }
        }
        if focused {
            if u[0][g] == "regular" {
                if u != v {
                    return Err("inconsistent blank specimens".into());
                }
                reference = Some(u);
            }
            let blank = reference
                .filter(|rows| rows[0][w] == u[0][w])
                .ok_or("expected regular specimen first at this wait")?;
            let label = format!("{},{},{},{}", a.name, b.name, u[0][w], u[0][g]);
            aperture.write(out, &label, blank, u, v)?;
            continue;
        }
        for beam in 0..2 {
            let mut half = [0.; 13];
            let mut band = [0.; 13];
            let mut lateral = 0.;
            for k in 6..19 {
                let idx = 4 * k + beam;
                let delta = |[left, right]: [usize; 2]| -> Result<f64> {
                    let frac = |r: &[String]| -> Result<f64> {
                        let (m, n) = (number(&r[left]), number(&r[right]));
                        if !(m + n > 0. && (m + n).is_finite()) {
                            return Err("nonpositive net forward transport".into());
                        }
                        Ok(m / (m + n))
                    };
                    Ok(50. * (frac(&u[idx])? - frac(&v[idx])?))
                };
                half[k - 6] = delta(halves)?;
                band[k - 6] = delta(bands)?;
                lateral += 0.5 * (number(&v[idx][cross]) - number(&u[idx][cross]));
            }
            let counts = |z: &[f64]| z.iter().filter(|p| **p > 0.).count();
            let low = half.into_iter().fold(f64::INFINITY, f64::min);
            let high = half.into_iter().fold(f64::NEG_INFINITY, f64::max);
            write!(
                out,
                "{},{},{},{},{},{},{},{low},{high},{lateral}",
                a.name,
                b.name,
                u[0][w],
                u[0][g],
                u[beam][input],
                counts(&half),
                counts(&band)
            )?;
            for z in [half, band] {
                write!(out, ",{},{},{}", z[0], z[6], z[12])?;
            }
            let end = 18 * 4 + beam;
            let [i, j] = halves;
            writeln!(
                out,
                ",{},{}",
                0.5 * (number(&u[end][i]) + number(&v[end][j])),
                0.5 * (number(&u[end][j]) + number(&v[end][i]))
            )?;
        }
    }
    Ok(())
}

// Kinetic energy integrated in time and energy absorbed in the final
// strip are nonnegative. Signed flux cannot be used as a probability
// weight for a beam width. Offsets are positive toward the midline.
#[derive(Clone, Copy, Default)]
struct Moments {
    weight: f64,
    first: f64,
    second: f64,
    band: f64,
}

impl Moments {
    fn add(&mut self, distance: f64, value: f64) -> Result<()> {
        if value < 0. {
            return Err("negative profile weight".into());
        }
        self.weight += value;
        self.first += distance * value;
        self.second += distance * distance * value;
        if distance.abs() < 2. {
            self.band += value;
        } else if distance.abs() == 2. {
            self.band += 0.5 * value;
        }
        Ok(())
    }

    fn measure(self) -> Result<[f64; 5]> {
        if self.weight <= 0. {
            return Err("empty profile".into());
        }
        let offset = self.first / self.weight;
        let square = self.second / self.weight;
        let width = (square - offset * offset).max(0.).sqrt();
        let result = [self.weight, self.band, offset, width, square.sqrt()];
        if !result.iter().all(|v| v.is_finite()) {
            return Err("profile outside numerical range".into());
        }
        Ok(result)
    }
}

// Each column contains alternating input profiles at successive material
// heights. Take each profile's width about its own centre before averaging
// over the two histories. Combining the beams first would count the gap.
fn widths(a: &Table, b: &Table, out: &mut impl Write) -> Result<()> {
    if a.header != b.header || a.rows.len() != b.rows.len() {
        return Err("unequal profile tables".into());
    }
    let (w, g, x, y) = (
        a.column("wait")?,
        a.column("background")?,
        a.column("x")?,
        a.column("y")?,
    );
    let (input, kin, abs) = (
        a.column("input")?,
        a.column("kinetic")?,
        a.column("absorbed")?,
    );
    let mut base = [None; 15];
    let mut start = 0;
    for left in a
        .rows
        .chunk_by(|p, q| p[w] == q[w] && p[g] == q[g] && p[x] == q[x])
    {
        let first = &left[0];
        let right = &b.rows[start..start + left.len()];
        start += left.len();
        let col = first[x].parse::<usize>()?;
        let scale = [1, 2, 4]
            .into_iter()
            .find(|s| left.len() == 2 * (14 * s + 1))
            .ok_or("incomplete profile")?;
        if !(6..=19).contains(&col) || (first[g] == "regular" && left != right) {
            return Err("inconsistent section or blank".into());
        }
        let mut samples = [[[Moments::default(); 2]; 2]; 2];
        for (i, (p, q)) in left.iter().zip(right).enumerate() {
            let side = i % 2;
            let h = number(&p[y]);
            if [w, g, x, y, input].iter().any(|&k| p[k] != q[k])
                || p[input] != ["fixed_a", "fixed_b"][side]
                || h != (i / 2) as f64 / scale as f64
            {
                return Err("unordered or mismatched profiles".into());
            }
            let d = if side == 0 { h - 4. } else { 10. - h };
            for (row, history) in [p, q].into_iter().zip(&mut samples) {
                history[side][0].add(d, number(&row[kin]))?;
                let absorbed = number(&row[abs]);
                if col != 19 && absorbed != 0. {
                    return Err("unexpected absorption before the strip".into());
                }
                history[side][1].add(d, absorbed)?;
            }
        }
        for (i, kind) in ["section", "absorption"].into_iter().enumerate() {
            if i != 0 && col != 19 {
                continue;
            }
            let pair = |j: usize| -> Result<[f64; 5]> {
                let p = samples[j][0][i].measure()?;
                let q = samples[1 - j][1][i].measure()?;
                Ok(std::array::from_fn(|k| 0.5 * (p[k] + q[k])))
            };
            let (same, other) = (pair(0)?, pair(1)?);
            let reference = &mut base[col - 6 + i];
            if first[g] == "regular" {
                *reference = Some((&first[w], scale, same));
            }
            let (_, _, blank) = reference
                .filter(|&(wait, s, _)| wait == &first[w] && s == scale)
                .ok_or("need a blank for this profile")?;
            write!(
                out,
                "{},{},{},{},{col},{kind}",
                a.name, b.name, first[w], first[g]
            )?;
            for measure in [blank, same, other] {
                for v in measure {
                    write!(out, ",{v}")?;
                }
            }
            writeln!(out)?;
        }
    }
    Ok(())
}

// Focus the next beam on each side in turn. Compare the same source
// and the same receiver after a matched or an opposite history.
fn focus(a: &Table, b: &Table, out: &mut impl Write) -> Result<()> {
    if a.header != b.header {
        return Err("different schemas".into());
    }
    let w = a.column("wait")?;
    let g = a.column("background")?;
    let input = a.column("input")?;
    let mut count = 0;
    for p in &a.rows {
        let label = match p[input].as_str() {
            "fixed_a" => "fixed_b",
            "a" => "b",
            _ => continue,
        };
        let find = |table: &Table, which: &str| {
            table
                .rows
                .iter()
                .position(|q| p[w] == q[w] && p[g] == q[g] && q[input] == which)
        };
        let Some(q) = find(b, &p[input]) else {
            continue;
        };
        let r = find(a, label).ok_or("missing focus B")?;
        let s = find(b, label).ok_or("missing focus B")?;
        write!(out, "{},{},{},{}", a.name, b.name, p[w], p[g])?;
        for key in ["half", "band", "peak"] {
            let i = a.column(&format!("{key}_a"))?;
            let j = a.column(&format!("{key}_b"))?;
            let same = 0.5 * (number(&p[i]) + number(&b.rows[s][j]));
            let other = 0.5 * (number(&b.rows[q][i]) + number(&a.rows[r][j]));
            write!(out, ",{same},{other}")?;
        }
        writeln!(out)?;
        count += 1;
    }
    if count == 0 {
        return Err("no common focused readouts".into());
    }
    Ok(())
}

fn exchange(t: &Table, out: &mut impl Write) -> Result<()> {
    let w = t.column("wait")?;
    for rows in t.groups("wait")? {
        for key in ["aa", "ab", "ba", "bb"] {
            let f = t.column(key)?;
            let r = t.column(&format!("{key}_rev"))?;
            let (mut sum, mut a, mut b) = (0., 0., 0.);
            for row in rows {
                let (x, y) = (number(&row[f]), number(&row[r]));
                sum += (x - y).powi(2);
                a += x * x;
                b += y * y;
            }
            if !(a + b > 0. && (a + b).is_finite()) {
                return Err("no finite exchange".into());
            }
            let n = rows.len() as f64;
            writeln!(
                out,
                "{},{},{key},{},{},{},{}",
                t.name,
                rows[0][w],
                rows.len(),
                (2. * sum / (a + b)).sqrt(),
                (a / n).sqrt(),
                (b / n).sqrt()
            )?;
        }
    }
    Ok(())
}

fn connectivity(a: &Table, b: &Table, out: &mut impl Write) -> Result<()> {
    if a.header != b.header || a.rows.len() != b.rows.len() {
        return Err("unequal maps".into());
    }
    let w = a.column("wait")?;
    let j = a.column("j")?;
    for (p, q) in a.groups("wait")?.zip(b.groups("wait")?) {
        let s = mesh_scale(a, p, "j")?;
        if s != mesh_scale(b, q, "j")? || p[0][w] != q[0][w] {
            return Err("mismatched maps".into());
        }
        let rho = |map: &[Vec<String>], x, y| {
            let i: usize = 2 * (24 * s * y + x);
            2. / (number(&map[i][j]) + number(&map[i + 1][j]))
        };
        let mut score = Vec::new();
        for y in 2 * s..6 * s {
            for x in 6 * s..19 * s {
                let z = 14 * s - 1 - y;
                let (u, v) = (rho(p, x, y), rho(q, x, z));
                // Both written sides must exceed the original density
                // AND both unwritten sides of this mirrored cell pair.
                let background = rho(p, x, z).max(rho(q, x, y));
                score.push([u.min(v) - 1., u.min(v) - background.max(1.)]);
            }
        }
        let measure = |k: usize| {
            span(
                13 * s,
                &score.iter().map(|row| row[k]).collect::<Vec<f64>>(),
            )
        };
        let (above, _) = measure(0);
        let (margin, path) = measure(1);
        let coordinates = path
            .iter()
            .map(|&i| format!("{}_{}", 6 * s + i % (13 * s), 2 * s + i / (13 * s)))
            .collect::<Vec<_>>()
            .join("/");
        writeln!(
            out,
            "{},{},{},{s},{above},{margin},{},{coordinates}",
            a.name,
            b.name,
            p[0][w],
            path.len()
        )?;
    }
    Ok(())
}

// Average each physical column and each aperture over the *original*
// material triangles. Scale is read from the complete 24 by 14 mesh.
fn sections(t: &Table, out: &mut impl Write) -> Result<()> {
    let w = t.column("wait")?;
    let (j, rest, p) = (t.column("j")?, t.column("rest")?, t.column("rest_j")?);
    for rows in t.groups("wait")? {
        let s = mesh_scale(t, rows, "j")?;
        let mut sums = [[[0.; 3]; 2]; 24];
        for (k, row) in rows.iter().enumerate() {
            let (a, b) = (k / 2 % (24 * s), k / 2 / (24 * s));
            let band = match b / s {
                2..6 => 0,
                8..12 => 1,
                _ => continue,
            };
            let area = number(&row[j]);
            let col = &mut sums[a / s][band];
            col[0] += area.recip() - 1.;
            col[1] += number(&row[rest]).powi(2);
            col[2] += 1. - number(&row[p]);
        }
        let n = (8 * s * s) as f64;
        for (x, [a, b]) in sums.into_iter().enumerate() {
            writeln!(
                out,
                "{},{},{x},{},{},{},{},{},{}",
                t.name,
                rows[0][w],
                a[0] / n,
                b[0] / n,
                (a[1] / n).sqrt(),
                (b[1] / n).sqrt(),
                a[2] / n,
                b[2] / n
            )?;
        }
    }
    Ok(())
}

// Preserve the full pre-read state once per wait, together with the
// broad input following the material, on the live or the cold sheet.
fn readouts(t: &Table, out: &mut impl Write) -> Result<()> {
    let g = t.column("background")?;
    let input = t.column("input")?;
    for block in t.groups("wait")? {
        let mut seen = false;
        for row in block {
            if matches!(row[g].as_str(), "live" | "cold") && row[input] == "broad" {
                if seen {
                    return Err("duplicate readout".into());
                }
                seen = true;
                writeln!(out, "{},{}", t.name, row.join(","))?;
            }
        }
        if !seen {
            return Err("missing readout".into());
        }
    }
    Ok(())
}

fn history(t: &Table, out: &mut impl Write) -> Result<()> {
    let (w, o, v, temp) = (
        t.column("wait")?,
        t.column("optical")?,
        t.column("wind")?,
        t.column("max_temperature")?,
    );
    let mut quiet = [""; 2];
    for row in &t.rows {
        if number(&row[w]) < 0. {
            continue;
        }
        for (value, eps) in quiet.iter_mut().zip([1e-5, 1e-6]) {
            if number(&row[o]) >= 1e-8 || number(&row[v]) >= eps || number(&row[temp]) >= eps {
                *value = "";
            } else if value.is_empty() {
                *value = &row[w];
            }
        }
    }
    let max = |key: &str| -> Result<f64> {
        let col = t.column(key)?;
        Ok(t.rows
            .iter()
            .map(|r| number(&r[col]).abs())
            .fold(0., f64::max))
    };
    let (j, x, y) = (t.column("min_j")?, t.column("px")?, t.column("py")?);
    let min = t
        .rows
        .iter()
        .map(|r| number(&r[j]))
        .fold(f64::INFINITY, f64::min);
    let momentum = t
        .rows
        .iter()
        .map(|r| number(&r[x]).hypot(number(&r[y])))
        .fold(0., f64::max);
    write!(
        out,
        "{},{},{},{},{momentum},{},{min}",
        t.name,
        quiet[0],
        quiet[1],
        max("balance_error")?,
        max("angular")?
    )?;
    writeln!(out, ",{}", t.rows.last().unwrap().join(","))?;
    Ok(())
}

fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let mode = args.next().ok_or(USAGE)?;
    if mode == "--help" {
        println!("{USAGE}");
        return Ok(());
    }
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut first = true;
    let mut header = Vec::new();
    while let Some(file) = args.next() {
        let t = Table::read(&file)?;
        if first {
            let label = match mode.as_str() {
                "pairs" => PAIRS.to_string(),
                "focus" => FOCUS.to_string(),
                "flux" => FLUX.to_string(),
                "aperture" => APERTURE.to_string(),
                "widths" => WIDTHS.to_string(),
                "connectivity" => {
                    "case_a,case_b,wait,scale,above_initial,margin,cells,path".to_string()
                }
                "exchange" => EXCHANGE.to_string(),
                "sections" => SECTIONS.to_string(),
                "readouts" => format!("case,{}", t.header.join(",")),
                "history" => format!("{HISTORY},{}", t.header.join(",")),
                _ => return Err(USAGE.into()),
            };
            writeln!(out, "{label}")?;
            header.clone_from(&t.header);
            first = false;
        }
        if header != t.header {
            return Err("mixed schemas".into());
        }
        match mode.as_str() {
            "pairs" | "focus" | "flux" | "aperture" | "widths" | "connectivity" => {
                let other = Table::read(&args.next().ok_or("expected B file")?)?;
                match mode.as_str() {
                    "pairs" => pairs(&t, &other, &mut out)?,
                    "focus" => focus(&t, &other, &mut out)?,
                    "widths" => widths(&t, &other, &mut out)?,
                    "flux" | "aperture" => flux(&t, &other, mode == "aperture", &mut out)?,
                    _ => connectivity(&t, &other, &mut out)?,
                }
            }
            "exchange" => exchange(&t, &mut out)?,
            "sections" => sections(&t, &mut out)?,
            "readouts" => readouts(&t, &mut out)?,
            "history" => history(&t, &mut out)?,
            _ => unreachable!(),
        }
    }
    if first {
        return Err(USAGE.into());
    }
    Ok(out.flush()?)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pair_subtraction_rejects_a_fixed_side_bias_and_matches_by_name() -> Result<()> {
        let header = concat!(
            "wait,background,input,half_a,half_b,band_a,band_b,x7_a,x7_b,",
            "x11_a,x11_b,x15_a,x15_b,x19_a,x19_b,peak_a,peak_b"
        );
        let line = "1,live,broad,3,1,1,1,1,1,1,1,1,1,1,1,1,1";
        let a = Table::parse("a", &format!("{header}\n{line}"))?;
        let b = Table::parse(
            "b",
            &format!("{header}\n{}\n{line}", line.replace("live", "lab")),
        )?;
        let mut buf = Vec::new();
        pairs(&a, &b, &mut buf)?;
        let output = String::from_utf8(buf)?;
        let fields: Vec<_> = output.trim().split(',').collect();
        assert_eq!(fields.len(), PAIRS.split(',').count());
        assert_eq!(&fields[5..8], ["0.75", "0.75", "0"]);
        Ok(())
    }

    #[test]
    fn zero_crossings_do_not_end_the_cooling_interval() -> Result<()> {
        let input = concat!(
            "wait,optical,wind,max_temperature,balance_error,px,py,angular,min_j\n",
            "0,0,0,0,0,0,0,0,1\n",
            "1,0,0.1,0,0,0,0,0,1\n",
            "2,0,0.000002,0,0,0,0,0,1\n",
            "3,0,0,0,0,0,0,0,1"
        );
        let t = Table::parse("run", input)?;
        let mut out = Vec::new();
        history(&t, &mut out)?;
        assert!(String::from_utf8(out)?.starts_with("run,2,3,"));
        Ok(())
    }

    #[test]
    fn a_stronger_fixed_beam_is_compared_on_the_same_receiver() -> Result<()> {
        let h = "wait,background,input,half_a,half_b,band_a,band_b,peak_a,peak_b";
        let a = Table::parse(
            "a",
            &format!("{h}\n0,cold,fixed_a,4,3,4,3,4,3\n0,cold,fixed_b,3,2,3,2,3,2"),
        )?;
        let b = Table::parse(
            "b",
            &format!("{h}\n0,cold,fixed_b,2,8,2,8,2,8\n0,cold,fixed_a,6,7,6,7,6,7"),
        )?;
        let mut bytes = Vec::new();
        focus(&a, &b, &mut bytes)?;
        assert_eq!(String::from_utf8(bytes)?.trim(), "a,b,0,cold,6,4,6,4,6,4");
        Ok(())
    }

    #[test]
    fn flux_reverses_the_signed_crossing_and_requires_all_columns() -> Result<()> {
        let sample = |side| -> Result<Table> {
            let mut rows =
                String::from("wait,background,input,x,half_a,half_b,band_a,band_b,to_b\n");
            for x in 0..24 {
                for label in ["broad", "fixed", "fixed_a", "fixed_b"] {
                    let data = if side { "3,1,3,1,-1" } else { "1,3,1,3,1" };
                    rows.push_str(&format!("0,cold,{label},{x},{data}\n"));
                }
            }
            Table::parse("table", &rows)
        };
        let mut a = sample(true)?;
        let b = sample(false)?;
        let mut out = Vec::new();
        flux(&a, &b, false, &mut out)?;
        let words = String::from_utf8(out)?;
        let first = words.lines().next().unwrap();
        assert_eq!(first.split(',').count(), FLUX.split(',').count());
        assert_eq!(
            first,
            "table,table,0,cold,broad,13,13,25,25,13,25,25,25,25,25,25,3,1"
        );
        a.rows.pop();
        assert!(flux(&a, &b, false, &mut Vec::new()).is_err());
        Ok(())
    }

    #[test]
    fn focused_flux_distinguishes_a_bigger_share_from_more_energy() -> Result<()> {
        // Both matching bands carry 3/4 instead of 4/8 of total flux.
        // The received energy nevertheless drops from 4 to 3 in both.
        let sample = |writer: &str| -> Result<Table> {
            let mut rows =
                String::from("wait,background,input,x,half_a,half_b,band_a,band_b,to_b\n");
            for target in ["regular", "path"] {
                for x in 0..24 {
                    for label in ["broad", "fixed", "fixed_a", "fixed_b"] {
                        let cells = if target == "regular" {
                            "4,4,4,4"
                        } else if label != writer {
                            "3,3,2,2"
                        } else if label == "fixed_a" {
                            "3,1,3,0"
                        } else {
                            "1,3,0,3"
                        };
                        rows.push_str(&format!("0,{target},{label},{x},{cells},0\n"));
                    }
                }
            }
            Table::parse("table", &rows)
        };
        let a = sample("fixed_a")?;
        let mut b = sample("fixed_b")?;
        let mut out = Vec::new();
        flux(&a, &b, true, &mut out)?;
        let words = String::from_utf8(out)?;
        assert_eq!(words.lines().count(), 26);
        let first = words.lines().next().unwrap();
        assert_eq!(first.split(',').count(), APERTURE.split(',').count());
        assert_eq!(first, "table,table,0,regular,6,4,4,4,4,4,4,0,0,0,0,0");
        assert_eq!(
            words.lines().last().unwrap(),
            "table,table,0,path,18,4,4,3,3,2,2,-100,100,-100,-400,25"
        );
        b.rows[2][6] = "0".into();
        assert!(flux(&a, &b, true, &mut Vec::new()).is_err());
        Ok(())
    }

    #[test]
    fn a_shifted_profile_need_not_be_wider() -> Result<()> {
        let mut before = Moments::default();
        let mut shifted = before;
        assert!(before.measure().is_err());
        assert!(before.add(0., -1.).is_err());
        for d in [-1., 1.] {
            before.add(d, 0.5)?;
            shifted.add(d + 2., 0.5)?;
        }
        assert_eq!(before.measure()?, [1., 1., 0., 1., 1.]);
        assert_eq!(shifted.measure()?, [1., 0.5, 2., 1., 5_f64.sqrt()]);
        Ok(())
    }

    #[test]
    fn mirrored_beams_are_measured_about_their_own_centres() -> Result<()> {
        let sample = |writer: &str| -> Result<Table> {
            let mut rows = String::from("wait,background,input,x,y,kinetic,absorbed\n");
            for label in ["regular", "path"] {
                for y in 0..=14 {
                    for (input, distance) in [("fixed_a", y - 4), ("fixed_b", 10 - y)] {
                        let target = i32::from(label == "path" && input == writer);
                        let value = usize::from(distance == target);
                        rows.push_str(&format!(
                            "10,{label},{input},19,{y},{value},{}\n",
                            2 * value
                        ));
                    }
                }
            }
            Table::parse("mirror", &rows)
        };
        let a = sample("fixed_a")?;
        let mut b = sample("fixed_b")?;
        let mut bytes = vec![];
        widths(&a, &b, &mut bytes)?;
        let text = String::from_utf8(bytes)?;
        assert_eq!(text.lines().count(), 4);
        let last = text.lines().last().unwrap();
        assert_eq!(last.split(',').count(), WIDTHS.split(',').count());
        assert_eq!(
            last,
            "mirror,mirror,10,path,19,absorption,2,2,0,0,0,2,2,1,0,1,2,2,0,0,0"
        );
        b.rows[33][4] = "2".into();
        assert!(widths(&a, &b, &mut vec![]).is_err());
        Ok(())
    }

    #[test]
    fn a_density_path_must_use_edges_and_cannot_wrap_to_another_row() {
        let (level, path) = span(3, &[3., 2., -1., -2., 4., 5.]);
        assert_eq!(level, 2.);
        assert_eq!(path, [0, 1, 4, 5]);
        assert_eq!(span(2, &[0., 1., 1., 0.]).0, 0.);
        assert_eq!(span(3, &[1., -2., 1., -1., 3., -1.]).0, -1.);
    }

    #[test]
    fn an_empty_transfer_or_malformed_table_is_not_a_reciprocal_signal() -> Result<()> {
        let t = Table::parse("run", "wait,aa,aa_rev\n0,0,0")?;
        assert!(exchange(&t, &mut Vec::new()).is_err());
        for bad in ["", "wait\n", "wait,wait\n1,2", "wait\nNaN", "wait,x\n0"] {
            assert!(Table::parse("run", bad).is_err());
        }
        Ok(())
    }
}
