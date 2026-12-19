//! Summarize completed flow CSVs without running the simulator. See ../docs/notes/FLOW.md.
//! rustc --edition 2021 aether-core/examples/flow_summary.rs -o flow_summary
//! ./flow_summary motion train.csv split.csv
use std::{
    env, fs,
    io::{self, Write},
    path::Path,
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

// The generators produce simple delimited numeric records, without quoting.
// Keep field names explicit so that a change to the schema fails visibly.
struct Rows<'a> {
    columns: Vec<&'a str>,
    lines: std::str::Lines<'a>,
}

struct Row<'a, 'b> {
    columns: &'b [&'a str],
    values: Vec<&'a str>,
}

impl<'a> Rows<'a> {
    fn new(input: &'a str) -> Result<Self> {
        let mut lines = input.lines();
        let columns: Vec<_> = lines.next().ok_or("missing header")?.split(',').collect();
        for (i, c) in columns.iter().enumerate() {
            if c.is_empty() || columns[..i].contains(c) {
                return Err("bad column name".into());
            }
        }
        if lines.clone().next().is_none() {
            return Err("no records".into());
        }
        Ok(Self { columns, lines })
    }
    fn take(&mut self) -> Result<Option<Row<'a, '_>>> {
        let Some(line) = self.lines.next() else {
            return Ok(None);
        };
        let values: Vec<_> = line.split(',').collect();
        if values.len() != self.columns.len() {
            return Err("incomplete CSV record".into());
        }
        Ok(Some(Row {
            columns: &self.columns,
            values,
        }))
    }
}

impl<'a> Row<'a, '_> {
    fn get(&self, key: &str) -> Result<&'a str> {
        let i = self
            .columns
            .iter()
            .position(|&k| k == key)
            .ok_or_else(|| format!("missing {key}"))?;
        Ok(self.values[i])
    }
    fn num(&self, key: &str) -> Result<f64> {
        let value = self.get(key)?.parse::<f64>()?;
        if !value.is_finite() {
            return Err(format!("non-finite {key}").into());
        }
        Ok(value)
    }
    fn maximum(&self, keys: [&str; 4]) -> Result<f64> {
        let mut maximum = 0_f64;
        for k in keys {
            maximum = maximum.max(self.num(k)?.abs());
        }
        Ok(maximum)
    }
}

fn value(x: Option<f64>) -> String {
    x.map(|v| v.to_string()).unwrap_or_default()
}

#[derive(Clone, Copy, Default)]
struct Motion {
    t: f64,
    v: f64,
    curl: f64,
    spin: f64,
    circulation: f64,
    patch_spin: f64,
    rotation: f64,
    optical: f64,
    heat: f64,
}

// Use the last crossing, not the first dip in an oscillation. Never infer
// persistence outside the observation interval. Blank also covers no drive.
fn settled(data: &[Motion], read: impl Fn(&Motion) -> f64, fraction: f64) -> Option<f64> {
    let peak = data.iter().map(&read).fold(0., f64::max);
    below(data, read, peak * fraction)
}

fn below(data: &[Motion], read: impl Fn(&Motion) -> f64, limit: f64) -> Option<f64> {
    let start = data
        .iter()
        .rposition(|r| read(r) >= limit)
        .map_or(0, |i| i + 1);
    data.get(start).map(|r| r.t)
}

const MOTION: &str = concat!(
    "case,stop,horizon,work,all_peak,post_peak,peak_at,speed_10,speed_1,speed_0_1,",
    "end_speed,curl_peak,swirl_peak,swirl_10,abs_circulation,patch_swirl,angle_max,",
    "angle_end,optical_1,end_heat,max_energy_error,max_momentum,max_angular,min_j,",
    "curl_1,swirl_1,circulation_1,angle_1,abs_thermal_1,speed_under_1e-5"
);

fn motion(name: &str, mut rows: Rows<'_>, out: &mut dyn Write) -> Result<()> {
    let mut post = Vec::new();
    let (mut all, mut error, mut momentum, mut angular, mut min_j) =
        (0_f64, 0_f64, 0_f64, 0_f64, f64::INFINITY);
    let (mut stop, mut dt, mut work) = (0., 0., 0.);
    let mut i = 0;
    while let Some(row) = rows.take()? {
        let t = row.num("since_last")?;
        let time = row.num("time")?;
        let input = row.num("input")?;
        if i == 0 {
            stop = if t == 0. { 0. } else { -t };
        }
        if i == 1 {
            dt = time;
        }
        if stop < 0.
            || (time - stop - t).abs() > 1e-7
            || (i > 0 && dt <= 0.)
            || (time - i as f64 * dt).abs() > 1e-7
            || input < work
            || (t > 0. && input != work)
        {
            return Err("inconsistent motion timeline or work".into());
        }
        i += 1;
        work = input;
        let v = row.num("rms_speed")?;
        let curl = row.num("rms_curl")?;
        let spin = row.num("rms_swirl")?;
        min_j = min_j.min(row.num("min_j")?);
        if v < 0. || spin < 0. || min_j <= 0. || curl + 1e-12 < 2. * spin {
            return Err("invalid flow observation".into());
        }
        error = error.max(row.num("error")?.abs());
        momentum = momentum.max(row.num("px")?.hypot(row.num("py")?));
        angular = angular.max(row.num("angular")?.abs());
        all = all.max(v);
        if t >= 0. {
            post.push(Motion {
                t,
                v,
                curl,
                spin,
                circulation: row.maximum(["gamma_ll", "gamma_lr", "gamma_ul", "gamma_ur"])?,
                patch_spin: row.maximum(["swirl_ll", "swirl_lr", "swirl_ul", "swirl_ur"])?,
                rotation: row.maximum(["angle_ll", "angle_lr", "angle_ul", "angle_ur"])?,
                optical: row.num("optical")?,
                heat: row.num("thermal")?,
            });
        }
    }
    if post.first().is_none_or(|r| r.t != 0.) {
        return Err("missing final injection".into());
    }
    let end = post.last().unwrap();
    let peak = |f: fn(&Motion) -> f64| post.iter().map(f).fold(0., f64::max);
    let v = peak(|r| r.v);
    let at = post
        .iter()
        .find(|r| r.v == v)
        .map(|r| r.t)
        .filter(|_| v > 0.);
    write!(
        out,
        "{name},{stop},{},{work},{all},{v},{}",
        end.t,
        value(at)
    )?;
    for f in [0.1, 0.01, 0.001] {
        write!(out, ",{}", value(settled(&post, |r| r.v, f)))?;
    }
    writeln!(
        out,
        ",{},{},{},{},{},{},{},{},{},{},{error},{momentum},{angular},{min_j},{},{},{},{},{},{}",
        end.v,
        peak(|r| r.curl),
        peak(|r| r.spin),
        value(settled(&post, |r| r.spin, 0.1)),
        peak(|r| r.circulation),
        peak(|r| r.patch_spin),
        peak(|r| r.rotation),
        end.rotation,
        value(settled(&post, |r| r.optical, 0.01)),
        end.heat,
        value(settled(&post, |r| r.curl, 0.01)),
        value(settled(&post, |r| r.spin, 0.01)),
        value(settled(&post, |r| r.circulation, 0.01)),
        value(settled(&post, |r| r.rotation, 0.01)),
        value(settled(&post, |r| r.heat.abs(), 0.01)),
        value(below(&post, |r| r.v, 1e-5))
    )?;
    Ok(())
}

#[derive(Default, Clone, Copy)]
struct Pulse {
    peak: f64,
    at: f64,
    sum: f64,
    moment: f64,
}

impl Pulse {
    fn read(&mut self, t: f64, r: f64) {
        if r.abs() > self.peak {
            self.peak = r.abs();
            self.at = t;
        }
        self.sum += r * r;
        self.moment += t * r * r;
    }
    fn centroid(self) -> Result<f64> {
        if self.sum <= 0. || !self.moment.is_finite() {
            return Err("missing or unrepresentable pulse".into());
        }
        Ok(self.moment / self.sum)
    }
}

const PROBE: &str = concat!(
    "case,wait,station,none,half,full,delta_peak,t_peak_none,t_peak_full,centroid_none,",
    "centroid_half,centroid_full,delta_centroid,delta_lab_peak,delta_lab_centroid,",
    "max_native_error"
);

fn pulses(name: &str, mut rows: Rows<'_>, out: &mut dyn Write) -> Result<()> {
    let mut previous = None;
    let mut has_native = None;
    while let Some(first) = rows.take()? {
        let wait = first.num("wait")?;
        let dt = first.num("time")?;
        if wait < 0. || previous.is_some_and(|v| wait <= v) || !(0.001..=1.).contains(&dt) {
            return Err("invalid delay or step".into());
        }
        previous = Some(wait);
        let ticks = (32. / dt).round() as usize;
        if (ticks as f64 * dt - 32.).abs() > 1e-8 {
            return Err("unresolved window".into());
        }
        let mut channels = [[Pulse::default(); 4]; 2];
        let mut errors = [0_f64; 2];
        let mut sample = |row: Row<'_, '_>, tick: usize, j: usize| -> Result<()> {
            let time = row.num("time")?;
            if row.get("station")? != ["A", "B"][j]
                || row.num("wait")? != wait
                || (time - dt * tick as f64).abs() > 1e-8
            {
                return Err("inconsistent probe timeline".into());
            }
            let full = row.num("full")?;
            if row.num("none")? != row.num("lab_none")? {
                return Err("inconsistent control".into());
            }
            for (p, k) in channels[j]
                .iter_mut()
                .zip(["none", "half", "full", "lab_full"])
            {
                p.read(time, row.num(k)?);
            }
            let native = !row.get("native")?.is_empty();
            if has_native.replace(native).is_some_and(|v| v != native) {
                return Err("partial native reference".into());
            }
            if native {
                errors[j] = errors[j].max((row.num("native")? - full).abs());
            }
            Ok(())
        };
        sample(first, 1, 0)?;
        for n in 1..2 * ticks {
            sample(
                rows.take()?.ok_or("incomplete probe window")?,
                1 + n / 2,
                n % 2,
            )?;
        }
        for (j, [none, half, full, lab]) in channels.into_iter().enumerate() {
            let t = none.centroid()?;
            let u = full.centroid()?;
            writeln!(
                out,
                "{name},{wait},{},{},{},{},{},{},{},{t},{},{u},{},{},{},{}",
                ["A", "B"][j],
                none.peak,
                half.peak,
                full.peak,
                full.peak - none.peak,
                none.at,
                full.at,
                half.centroid()?,
                u - t,
                lab.peak - none.peak,
                lab.centroid()? - t,
                value(has_native.unwrap().then_some(errors[j]))
            )?;
        }
    }
    Ok(())
}

const LOCAL: &str = concat!(
    "case,control,threshold,rounds,trace,only_A,only_B,both,neither,same_none,same_half,",
    "same_full,changed,first_change,mean_first,max_delta_peak,work,max_energy_error,min_j,",
    "lo_none,hi_none,fit_separate_none,lo_half,hi_half,fit_separate_half,lo_full,hi_full,",
    "fit_separate_full"
);

// For the chosen trace, what *fixed* threshold could reproduce every
// response with a different transport law? A miss requires L >= peak,
// a hit L < peak. Matching every action also matches the next background
// since the probes do no work and only these two bits drive the sources.
#[derive(Clone, Copy)]
struct Interval {
    lower: f64,
    upper: f64,
}

impl Interval {
    const ALL: Self = Self {
        lower: 0.,
        upper: f64::INFINITY,
    };
    fn constrain(&mut self, peak: f64, hit: bool) {
        if hit {
            self.upper = self.upper.min(peak);
        } else {
            self.lower = self.lower.max(peak);
        }
    }
    fn feasible(self) -> bool {
        self.lower < self.upper
    }
    fn intersect(self, rhs: Self) -> Self {
        Self {
            lower: self.lower.max(rhs.lower),
            upper: self.upper.min(rhs.upper),
        }
    }
}

fn local(name: &str, mut rows: Rows<'_>, out: &mut dyn Write) -> Result<()> {
    let laws = ["none", "half", "full"];
    let mut chosen = None;
    let mut threshold = 0.;
    let mut intervals = [[Interval::ALL; 2]; 3];
    let mut traces: [String; 3] = Default::default();
    let mut counts = [0; 4];
    let mut previous = None;
    let mut n = 0;
    let (mut total, mut hits, mut changed, mut first) = (0., 0, 0, None);
    let (mut delta, mut work, mut error, mut min_j) = (0_f64, 0_f64, 0_f64, f64::INFINITY);
    while let Some(row) = rows.take()? {
        n += 1;
        let law = row.get("control")?;
        let idx = laws
            .iter()
            .position(|&k| k == law)
            .ok_or("invalid control")?;
        let input = row.num("input")?;
        if n == 1 {
            threshold = row.num("threshold")?;
        }
        min_j = min_j.min(row.num("min_j")?);
        if row.num("round")? != n as f64
            || row.num("time")? != 36. * n as f64
            || threshold <= 0.
            || row.num("threshold")? != threshold
            || chosen.replace(idx).is_some_and(|v| v != idx)
            || min_j <= 0.
            || input < work
        {
            return Err("inconsistent response trajectory".into());
        }
        let bit = |key| -> Result<usize> {
            match row.get(key)? {
                "0" => Ok(0),
                "1" => Ok(1),
                _ => Err("invalid prior".into()),
            }
        };
        let prior: usize = bit("prior_A")? + 2 * bit("prior_B")?;
        if (prior == 0) != (input == work)
            || previous.is_some_and(|p| prior != p && (input > 0. || prior != 0))
        {
            return Err("nonlocal or missing response".into());
        }
        work = input;
        error = error.max(row.num("error")?.abs());
        let mut outcomes = [0; 3];
        let mut peaks = [[0.; 2]; 3];
        for (m, key) in laws.iter().enumerate() {
            for (j, station) in ["A", "B"].into_iter().enumerate() {
                let level = row.num(&format!("peak_{key}_{station}"))?;
                let k = format!("first_{key}_{station}");
                let seen = !row.get(&k)?.is_empty();
                if level < 0. || seen != (level > threshold) {
                    return Err("invalid detection".into());
                }
                peaks[m][j] = level;
                if seen {
                    let t = row.num(&k)?;
                    if t <= 0. || t > 32. {
                        return Err("invalid arrival".into());
                    }
                    outcomes[m] |= 1 << j;
                    if m == idx {
                        total += t;
                        hits += 1;
                    }
                }
            }
            traces[m].push(['.', 'A', 'B', '*'][outcomes[m]]);
        }
        for (pair, levels) in intervals.iter_mut().zip(peaks) {
            for (j, level) in levels.into_iter().enumerate() {
                pair[j].constrain(level, outcomes[idx] & (1 << j) != 0);
            }
        }
        for (a, b) in peaks[0].into_iter().zip(peaks[2]) {
            delta = delta.max((a - b).abs());
        }
        if outcomes[0] != outcomes[2] {
            changed += 1;
            first.get_or_insert(n);
        }
        counts[outcomes[idx]] += 1;
        previous = Some(outcomes[idx]);
    }
    let idx = chosen.ok_or("no observations")?;
    write!(
        out,
        "{name},{},{threshold},{n},{},{},{},{},{},{},{},{},{changed},{},{},{delta},{work},{error},{min_j}",
        laws[idx],
        traces[idx],
        counts[1],
        counts[2],
        counts[3],
        counts[0],
        traces[0],
        traces[1],
        traces[2],
        first.map(|i| i.to_string()).unwrap_or_default(),
        value((hits > 0).then(|| total / hits as f64))
    )?;
    for [a, b] in intervals {
        let common = a.intersect(b);
        write!(
            out,
            ",{},{},{}",
            common.lower,
            value(common.upper.is_finite().then_some(common.upper)),
            u8::from(a.feasible() && b.feasible())
        )?;
    }
    writeln!(out)?;
    Ok(())
}

const REGIONS: &str = concat!(
    "case,region,start,end,samples,mean_temperature,max_temperature,",
    "net_speed,rms_speed,rms_curl,rms_swirl,mean_rotating_fraction,max_abs_circulation"
);

#[derive(Default, Clone, Copy)]
struct AreaReading {
    t: f64,
    temp: f64,
    hottest: f64,
    speed: f64,
    velocity: [f64; 2],
    curl: f64,
    spin: f64,
    fraction: f64,
    circulation: f64,
}

fn regions(name: &str, mut rows: Rows<'_>, out: &mut dyn Write) -> Result<()> {
    let labels = ["A", "B", "outside"];
    let mut samples: [Vec<AreaReading>; 3] = Default::default();
    let (mut stop, mut dt) = (0., 0.);
    let mut n = 0;
    while let Some(row) = rows.take()? {
        let t = row.num("since_last")?;
        let time = row.num("time")?;
        if n == 0 {
            stop = time - t;
        }
        if n == 3 {
            dt = time;
        }
        let j = n % 3;
        let r = AreaReading {
            t,
            temp: row.num("temperature")?,
            hottest: row.num("max_temperature")?,
            speed: row.num("area_rms_speed")?,
            velocity: [row.num("vx")?, row.num("vy")?],
            curl: row.num("rms_curl")?,
            spin: row.num("rms_swirl")?,
            fraction: row.num("rotating_fraction")?,
            circulation: row.num("gamma")?,
        };
        if row.get("region")? != labels[j]
            || (t - time + stop).abs() > 1e-7
            || (time - (n / 3) as f64 * dt).abs() > 1e-7
            || row.num("area")? <= 0.
            || r.temp <= 0.
            || r.temp > r.hottest + 1e-10
            || r.speed + 1e-12 < r.velocity[0].hypot(r.velocity[1])
            || r.spin < 0.
            || r.curl + 1e-12 < 2. * r.spin
            || !(0.0..=1.).contains(&r.fraction)
        {
            return Err("invalid region or clock".into());
        }
        samples[j].push(r);
        n += 1;
    }
    if n % 3 != 0 || stop < 0. || dt <= 0. || !samples[0].iter().any(|r| r.t == 0.) {
        return Err("missing region or final injection".into());
    }
    for (label, data) in labels.into_iter().zip(samples) {
        let horizon = data.last().unwrap().t;
        // Fixed windows make different pulse counts and grids comparable.
        for (start, end) in [(-stop.min(400.), 0.), (0., 8.), (64., 72.), (712., 720.)] {
            if start >= end || horizon < end {
                continue;
            }
            let selected: Vec<_> = data.iter().filter(|r| r.t >= start && r.t < end).collect();
            let count = selected.len();
            if count == 0 {
                continue;
            }
            let mean = |read: fn(&AreaReading) -> f64| {
                selected.iter().map(|r| read(r)).sum::<f64>() / count as f64
            };
            let peak =
                |read: fn(&AreaReading) -> f64| selected.iter().map(|r| read(r)).fold(0., f64::max);
            writeln!(
                out,
                "{name},{label},{start},{end},{count},{},{},{},{},{},{},{},{}",
                mean(|r| r.temp),
                peak(|r| r.hottest),
                mean(|r| r.velocity[0]).hypot(mean(|r| r.velocity[1])),
                mean(|r| r.speed * r.speed).sqrt(),
                mean(|r| r.curl * r.curl).sqrt(),
                mean(|r| r.spin * r.spin).sqrt(),
                mean(|r| r.fraction),
                peak(|r| r.circulation.abs())
            )?;
        }
    }
    Ok(())
}

const EXCHANGE: &str = concat!(
    "case,wait,norm_none,norm_full,asym_none,asym_full,change_of_asym,odd_change,",
    "centroid_ab_none,centroid_ba_none,centroid_ab_full,centroid_ba_full,lag_none,lag_full"
);

fn exchange(name: &str, mut rows: Rows<'_>, out: &mut dyn Write) -> Result<()> {
    let mut previous = None;
    while let Some(first) = rows.take()? {
        let dt = first.num("time")?;
        let delay = first.num("wait")?;
        if delay < 0. || previous.is_some_and(|v| delay <= v) || !(0.001..=1.).contains(&dt) {
            return Err("invalid exchange delay or step".into());
        }
        previous = Some(delay);
        let ticks = (12. / dt).round() as usize;
        if (ticks as f64 * dt - 12.).abs() > 1e-8 {
            return Err("unresolved exchange window".into());
        }
        let mut pulses = [Pulse::default(); 4];
        let mut differences = [0.; 2];
        let mut odd_change = 0.;
        let mut sample = |r: Row<'_, '_>, tick: usize| -> Result<()> {
            let t = r.num("time")?;
            if r.num("wait")? != delay || (t - tick as f64 * dt).abs() > 1e-8 {
                return Err("unpaired exchange".into());
            }
            let signals = [
                r.num("ab_none")?,
                r.num("ba_none")?,
                r.num("ab_full")?,
                r.num("ba_full")?,
            ];
            for (pulse, rate) in pulses.iter_mut().zip(signals) {
                pulse.read(t, rate);
            }
            let [a, b, c, d] = signals;
            differences[0] += (a - b).powi(2);
            differences[1] += (c - d).powi(2);
            odd_change += ((c - d) - (a - b)).powi(2);
            Ok(())
        };
        sample(first, 1)?;
        for tick in 2..=ticks {
            sample(rows.take()?.ok_or("incomplete exchange")?, tick)?;
        }
        let [a, b, c, d] = pulses;
        let scale0 = (0.5 * (a.sum + b.sum)).sqrt();
        let scale1 = (0.5 * (c.sum + d.sum)).sqrt();
        let x = differences[0].sqrt() / scale0;
        let y = differences[1].sqrt() / scale1;
        let (ta, tb, tc, td) = (a.centroid()?, b.centroid()?, c.centroid()?, d.centroid()?);
        writeln!(
            out,
            "{name},{delay},{},{},{x},{y},{},{},{ta},{tb},{tc},{td},{},{}",
            dt.sqrt() * scale0,
            dt.sqrt() * scale1,
            y - x,
            odd_change.sqrt() / scale1,
            ta - tb,
            tc - td
        )?;
    }
    Ok(())
}

const TRACK: &str = concat!(
    "case,phase,cycle,start,end,since_last_end,steps,mean_dx,mean_dy,rms_radius,",
    "closure,signed_area,mean_gamma,rms_gamma,mean_swirl,angle_start,angle_end,",
    "max_abs_angle,max_speed,max_energy_error,max_momentum,max_angular,min_j"
);

#[derive(Clone, Copy)]
struct Marker {
    time: f64,
    p: [f64; 2],
    gamma: f64,
    swirl: f64,
    angle: f64,
    speed: f64,
    error: f64,
    momentum: f64,
    angular: f64,
    j: f64,
}

// Include the final sample and close the marker's path with a straight
// chord. Report that chord too. A large gap makes area a poor indicator
// of a closed orbit. Translation of the path leaves its signed area intact.
fn orbit(points: &[Marker]) -> (f64, f64) {
    let [x, y] = points[0].p;
    let mut twice = 0.;
    for w in points.windows(2) {
        let [u, v] = w[0].p;
        let [s, t] = w[1].p;
        twice += (u - x) * (t - y) - (v - y) * (s - x);
    }
    let [a, b] = points.last().unwrap().p;
    (0.5 * twice, (a - x).hypot(b - y))
}

fn path_mean(data: &[Marker], f: &dyn Fn(Marker) -> f64) -> f64 {
    let n = data.len() - 1;
    (0.5 * (f(data[0]) + f(data[n])) + data[1..n].iter().copied().map(f).sum::<f64>()) / n as f64
}

const TURNS: &str = concat!(
    "case,cycles,start,end,mean_dx,mean_dy,rms_radius,min_radius,turns,max_step_rad,",
    "mean_signed_area,positive,negative,mean_gamma,rms_gamma,net_angle,max_abs_angle"
);

// Follow a single marker about one fixed mean position throughout the last
// eight driven cycles. Do not close the path when accumulating angles.
// Near-center crossings can make the count sensitive to sampling. Keep
// the closest approach and largest angular step alongside every count.
fn turns(name: &str, driven: &[Marker], steps: usize, out: &mut dyn Write) -> Result<()> {
    let cycles = ((driven.len() - 1) / steps).min(8);
    let n = steps * cycles;
    let data = &driven[driven.len() - n - 1..];
    let (a, b) = (data[0], data[n]);
    let mean = |f: &dyn Fn(Marker) -> f64| path_mean(data, f);
    let x = mean(&|m| m.p[0]);
    let y = mean(&|m| m.p[1]);
    let offset = |m: Marker| [m.p[0] - x, m.p[1] - y];
    let dist = |m: Marker| {
        let [u, v] = offset(m);
        u.hypot(v)
    };
    let closest = data.iter().copied().map(dist).fold(f64::INFINITY, f64::min);
    let radius = mean(&|m| dist(m).powi(2)).sqrt();
    let mut angle = 0.;
    let mut largest = 0_f64;
    let mut resolved = closest > 0.;
    for w in data.windows(2) {
        let [u, v] = offset(w[0]);
        let [p, q] = offset(w[1]);
        let cross = u * q - v * p;
        let dot = u * p + v * q;
        if cross == 0. && dot <= 0. {
            resolved = false;
        }
        let step = cross.atan2(dot);
        angle += step;
        largest = largest.max(step.abs());
    }
    let (mut positive, mut negative, mut sum) = (0, 0, 0.);
    for i in 0..cycles {
        let (s, _) = orbit(&data[i * steps..=(i + 1) * steps]);
        sum += s;
        positive += usize::from(s > 0.);
        negative += usize::from(s < 0.);
    }
    writeln!(
        out,
        "{name},{cycles},{},{},{x},{y},{radius},{closest},{},{},{},{positive},{negative},{},{},{},{}",
        a.time,
        b.time,
        value(resolved.then_some(angle / std::f64::consts::TAU)),
        value(resolved.then_some(largest)),
        sum / cycles as f64,
        mean(&|m| m.gamma),
        mean(&|m| m.gamma.powi(2)).sqrt(),
        b.angle - a.angle,
        data.iter().map(|m| m.angle.abs()).fold(0., f64::max)
    )?;
    Ok(())
}

fn tracks(name: &str, mut rows: Rows<'_>, out: &mut dyn Write, aggregate: bool) -> Result<()> {
    let mut markers = Vec::new();
    let (mut period, mut stop, mut dt, mut work) = (0., 0., 0., 0.);
    while let Some(row) = rows.take()? {
        let i = markers.len();
        let time = row.num("time")?;
        let since = row.num("since_last")?;
        let input = row.num("input")?;
        if i == 0 {
            period = row.num("period")?;
            stop = -since;
        }
        if i == 1 {
            dt = time;
        }
        let m = Marker {
            time,
            p: [row.num("dx")?, row.num("dy")?],
            gamma: row.num("gamma")?,
            swirl: row.num("swirl")?,
            angle: row.num("angle")?,
            speed: row.num("rms_speed")?,
            error: row.num("error")?.abs(),
            momentum: row.num("px")?.hypot(row.num("py")?),
            angular: row.num("angular")?.abs(),
            j: row.num("min_j")?,
        };
        let area = row.num("area")?;
        if row.num("period")? != period
            || period <= 0.
            || (time - i as f64 * dt).abs() > 1e-7
            || (time - stop - since).abs() > 1e-7
            || input < work
            || (since > 0. && input != work)
            || m.j <= 0.
            || area <= 0.
            || m.speed < 0.
            || m.swirl < 0.
            || m.gamma.abs() + 1e-10 < 2. * area * m.swirl
        {
            return Err("invalid contour, work or sample clock".into());
        }
        work = input;
        markers.push(m);
    }
    if dt <= 0. || stop <= 0. || !(4.0..=1_000_000.).contains(&(period / dt).round()) {
        return Err("unresolved tracking period".into());
    }
    let steps = 4 * (period / dt).round() as usize;
    let active = ((stop + period) / (4. * period)).round() as usize;
    let end = markers.len() - 1;
    if active == 0
        || active > end / steps
        || end % steps != 0
        || (steps as f64 * dt - 4. * period).abs() > 1e-7
        || ((active * steps) as f64 * dt - period - stop).abs() > 1e-7
    {
        return Err("incomplete four-shot cycle".into());
    }
    if aggregate {
        return turns(name, &markers[..=active * steps], steps, out);
    }
    // Each block has four emission intervals. At a shared endpoint only
    // transverse velocity can jump, leaving these kinematic observables continuous.
    for i in 0..end / steps {
        let data = &markers[i * steps..=(i + 1) * steps];
        let a = data[0];
        let b = data[steps];
        let mean = |f: &dyn Fn(Marker) -> f64| path_mean(data, f);
        let max = |f: fn(&Marker) -> f64| data.iter().map(f).fold(0., f64::max);
        let (phase, cycle) = if i < active {
            ("drive", i + 1)
        } else {
            ("idle", i + 1 - active)
        };
        let (area, closure) = orbit(data);
        let x = mean(&|m| m.p[0]);
        let y = mean(&|m| m.p[1]);
        let radius = mean(&|m| (m.p[0] - x).powi(2) + (m.p[1] - y).powi(2)).sqrt();
        writeln!(
            out,
            "{name},{phase},{cycle},{},{},{},{steps},{x},{y},{radius},{closure},{area},{},{},{},{},{},{},{},{},{},{},{}",
            a.time,
            b.time,
            b.time - stop,
            mean(&|m| m.gamma),
            mean(&|m| m.gamma.powi(2)).sqrt(),
            mean(&|m| m.swirl),
            a.angle,
            b.angle,
            max(|m| m.angle.abs()),
            max(|m| m.speed),
            max(|m| m.error),
            max(|m| m.momentum),
            max(|m| m.angular),
            data.iter().map(|m| m.j).fold(f64::INFINITY, f64::min)
        )?;
    }
    Ok(())
}

fn main() -> Result<()> {
    let mut args = env::args().skip(1);
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mode = args
        .next()
        .ok_or("flow_summary motion|probe|loop|regions|exchange|track|turns FILE.csv ...")?;
    let mut files: Vec<_> = args.collect();
    if files.is_empty() {
        return Err("expected at least one CSV file".into());
    }
    files.sort();
    let header = match mode.as_str() {
        "motion" => MOTION,
        "probe" => PROBE,
        "loop" => LOCAL,
        "regions" => REGIONS,
        "exchange" => EXCHANGE,
        "track" => TRACK,
        "turns" => TURNS,
        _ => return Err("expected motion, regions, probe, loop, exchange, track or turns".into()),
    };
    writeln!(out, "{header}")?;
    for file in files {
        let name = Path::new(&file)
            .file_stem()
            .and_then(|s| s.to_str())
            .ok_or("missing case name")?;
        if !name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'))
        {
            return Err("expected a simple case name".into());
        }
        let text = fs::read_to_string(&file)?;
        let rows = Rows::new(&text)?;
        match mode.as_str() {
            "motion" => motion(name, rows, &mut out),
            "probe" => pulses(name, rows, &mut out),
            "regions" => regions(name, rows, &mut out),
            "exchange" => exchange(name, rows, &mut out),
            "track" | "turns" => tracks(name, rows, &mut out, mode == "turns"),
            _ => local(name, rows, &mut out),
        }
        .map_err(|e| format!("{file}: {e}"))?;
    }
    Ok(out.flush()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decay_is_timed_from_the_final_crossing() {
        let data: Vec<_> = [1., 0.08, 0.1, 0.09, 0.06]
            .into_iter()
            .enumerate()
            .map(|(i, v)| Motion {
                v,
                t: i as f64,
                ..Default::default()
            })
            .collect();
        assert_eq!(settled(&data, |r| r.v, 0.1), Some(3.));
        assert_eq!(settled(&data, |r| r.v, 0.01), None);
        assert_eq!(settled(&data, |r| r.spin, 0.1), None);
        assert_eq!(below(&data, |r| r.spin, 1e-5), Some(0.));
        assert_eq!(below(&data, |r| r.v, 0.1), Some(3.));
    }

    #[test]
    fn signed_pulse_windows_are_complete_and_paired() {
        let mut text = String::from("wait,time,station,none,half,full,lab_none,lab_full,native\n");
        for i in 1..=32 {
            for label in ["A", "B"] {
                text.push_str(&format!("0,{i},{label},-2,-3,-4,-2,5,-4\n"));
            }
        }
        let summarize = |s: &str| -> Result<String> {
            let mut out = Vec::new();
            pulses("pulse", Rows::new(s)?, &mut out)?;
            Ok(String::from_utf8(out)?)
        };
        let actual = summarize(&text).unwrap();
        assert_eq!(actual.lines().count(), 2);
        assert!(actual.starts_with("pulse,0,A,2,3,4,2,1,1,16.5,16.5,16.5,0,3,0,0\n"));
        for invalid in [
            text.replace(",B,", ",A,"),
            text.replace("-2", "NaN"),
            text.replace("32,B", "33,B"),
            text.replacen(",-4\n", ",\n", 1),
            text.lines().take(64).collect::<Vec<_>>().join("\n"),
        ] {
            assert!(summarize(&invalid).is_err());
        }
    }

    #[test]
    fn detector_cannot_read_a_tie_or_answer_a_different_law() {
        let head = concat!(
            "round,time,control,threshold,prior_A,prior_B,input,error,min_j,",
            "peak_none_A,first_none_A,peak_none_B,first_none_B,",
            "peak_half_A,first_half_A,peak_half_B,first_half_B,",
            "peak_full_A,first_full_A,peak_full_B,first_full_B\n"
        );
        let a = "1,36,full,1,0,1,1,0,1,1,,1,,1,,1,,2,12,1,\n";
        let b = "2,72,full,1,1,0,2,0,1,2,14,2,14,1,,1,,1,,1,\n";
        let read = |text: &str| -> Result<String> {
            let mut out = Vec::new();
            local("run", Rows::new(text)?, &mut out)?;
            Ok(String::from_utf8(out)?)
        };
        let data = format!("{head}{a}{b}");
        assert!(read(&data)
            .unwrap()
            .starts_with("run,full,1,2,A.,1,0,0,1,.*,..,A.,2,1,12,"));
        for invalid in [
            data.replace("2,12", "1,12"),
            data.replace("1,0,2,0", "0,1,2,0"),
            data.replace("2,72", "3,72"),
        ] {
            assert!(read(&invalid).is_err());
        }
    }

    #[test]
    fn a_change_in_peak_order_can_rule_out_any_static_threshold() {
        let mut a = Interval::ALL;
        let mut b = Interval::ALL;
        a.constrain(0.19, false);
        b.constrain(0.18, true);
        assert!(a.feasible() && b.feasible());
        assert!(!a.intersect(b).feasible());
        b.constrain(0.18, false);
        assert!(!b.feasible()); // A strict hit cannot tie a miss.
        let mut other = Interval::ALL;
        other.constrain(0.17888, false);
        other.constrain(0.17874, true);
        assert!(!other.feasible());
    }

    #[test]
    fn two_equal_but_opposite_signals_have_normalized_distance_two() -> Result<()> {
        let mut text = String::from("wait,time,ab_none,ba_none,ab_full,ba_full\n");
        for i in 1..=12 {
            text.push_str(&format!("4,{i},1,1,1,-1\n"));
        }
        let mut out = Vec::new();
        exchange("pair", Rows::new(&text)?, &mut out)?;
        let data = format!("{EXCHANGE}\n{}", std::str::from_utf8(&out)?);
        let mut rows = Rows::new(&data)?;
        let r = rows.take()?.unwrap();
        assert_eq!(r.num("asym_none")?, 0.);
        assert_eq!(r.num("asym_full")?, 2.);
        assert_eq!(r.num("odd_change")?, 2.);
        assert_eq!(r.num("lag_full")?, 0.);
        let bad = text.replace("4,9,", "8,9,");
        assert!(exchange("pair", Rows::new(&bad)?, &mut out).is_err());
        Ok(())
    }

    #[test]
    fn a_small_marker_orbit_is_distinct_from_a_rotating_contour() -> Result<()> {
        let generate = |sign: f64| {
            let mut text = String::from(concat!(
                "time,since_last,period,input,dx,dy,area,gamma,swirl,angle,",
                "rms_speed,px,py,angular,error,min_j\n"
            ));
            // Two blocks. The point traces a translated diamond. The
            // surrounding patch stays parallel to its initial orientation.
            for i in 0..=32 {
                let x = [1, 0, -1, 0][i % 4] + 5;
                let y = sign * [0., 1., 0., -1.][i % 4] + 7.;
                text.push_str(&format!(
                    "{i},{},4,0,{x},{y},16,0,0,0,1,0,0,0,0,1\n",
                    i as i32 - 12
                ));
            }
            text
        };
        for sign in [-1., 1.] {
            let text = generate(sign);
            let mut out = Vec::new();
            tracks("path", Rows::new(&text)?, &mut out, false)?;
            let result = format!("{TRACK}\n{}", std::str::from_utf8(&out)?);
            let mut rows = Rows::new(&result)?;
            for phase in ["drive", "idle"] {
                let r = rows.take()?.unwrap();
                assert_eq!(r.get("phase")?, phase);
                assert_eq!(r.num("cycle")?, 1.);
                assert_eq!(r.num("rms_radius")?, 1.);
                assert_eq!(r.num("signed_area")?, sign * 8.);
                assert_eq!(r.num("closure")?, 0.);
                assert_eq!(r.num("mean_gamma")?, 0.);
                assert_eq!(r.num("max_abs_angle")?, 0.);
            }
            assert!(rows.take()?.is_none());
            let short = text.lines().take(33).collect::<Vec<_>>().join("\n");
            assert!(tracks("short", Rows::new(&short)?, &mut out, false).is_err());

            for factor in [sign, 0.] {
                let path = generate(factor);
                let mut out = Vec::new();
                tracks("turns", Rows::new(&path)?, &mut out, true)?;
                let result = format!("{TURNS}\n{}", std::str::from_utf8(&out)?);
                let mut rows = Rows::new(&result)?;
                let r = rows.take()?.unwrap();
                assert_eq!(r.num("cycles")?, 1.); // exclude idle
                if factor == 0. {
                    assert_eq!(r.get("turns")?, ""); // passes through its center
                } else {
                    assert!((r.num("turns")? - sign * 4.).abs() < 1e-12);
                    assert_eq!(r.num("net_angle")?, 0.);
                }
            }
        }
        Ok(())
    }

    #[test]
    fn region_averages_use_half_open_windows_and_preserve_velocity_sign() -> Result<()> {
        let mut text = String::from(concat!(
            "time,since_last,region,area,temperature,max_temperature,vx,vy,",
            "area_rms_speed,gamma,rms_curl,rms_swirl,rotating_fraction\n"
        ));
        for (time, v) in [(0, -1_i32), (4, 1), (8, 7)] {
            for name in ["A", "B", "outside"] {
                text.push_str(&format!(
                    "{time},{time},{name},1,2,3,{v},0,{},-0.2,1,0.3,0.5\n",
                    v.abs()
                ));
            }
        }
        let mut out = Vec::new();
        regions("test", Rows::new(&text)?, &mut out)?;
        let data = format!("{REGIONS}\n{}", std::str::from_utf8(&out)?);
        let mut rows = Rows::new(&data)?;
        let r = rows.take()?.unwrap();
        assert_eq!(r.num("samples")?, 2.);
        assert_eq!(r.num("net_speed")?, 0.);
        assert_eq!(r.num("rms_speed")?, 1.);
        let bad = text.replace(",B,", ",A,");
        assert!(regions("test", Rows::new(&bad)?, &mut out).is_err());
        Ok(())
    }
}
