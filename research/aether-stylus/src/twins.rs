//! A matched copy can release an unloaded stop without braking D.
use crate::{
    bench::{band, isolated, rate, Fixture, Material, Watch, MARK},
    Instrument, Joint, Payment, State, Tap,
};
use aether_harp::Result;
use aether_trestle::scale::Scales;

pub const NAMES: [&str; 9] = [
    "listen", "near", "far", "edge", "give", "over", "both", "drift", "rise",
];
pub const MODES: [&str; 8] = [
    "normal", "free", "open", "centre", "ruler", "reverse", "still", "zero",
];
pub fn fixture(name: &str, mode: &str) -> Result<Fixture> {
    let light = Material::new(0.125, 0.015625, 0.0390625, 8., 1.3125);
    let mut m = Material::new(1., 16., 0.3125, 512., 1.28125);
    let mut gain = 1.;
    match name {
        "listen" | "rise" => m = light,
        "near" => m.play = 0.25,
        "far" => (),
        "edge" => m.play = 1.3125,
        "give" => {
            gain = 2.;
            m.spring = 8.
        }
        "over" => {
            gain = 2.5;
            m.play = 1.3125
        }
        "both" => {
            gain = 2.5;
            m = Material::new(4., 0.5, 1.25, 8., 1.625)
        }
        "drift" => m = Material::new(1., 0.005, 0.015, 512., 1.3125),
        _ => return Err("unknown preparation"),
    }
    let mut t = if name == "rise" {
        Fixture::rise(m)
    } else {
        Fixture::fall(m)
    };
    t.drive = gain;
    match mode {
        "normal" | "open" => (),
        "free" => t.material = t.material.free(),
        "centre" => t.tap = Tap::Centre,
        "ruler" => t.tap = Tap::Ruler,
        "reverse" => t.reverse = true,
        "still" => t.drive = 0.,
        "zero" => t.bias = 0.,
        _ => return Err("unknown mounting"),
    }
    Ok(t)
}

/// 40 time units is an observation horizon. At an admissible fixed
/// extension all later isolated steps can be filled by translation.
pub const DURATION: usize = 40;
pub fn trial(name: &str, mode: &str, q: usize) -> Result<(Joint, [State; 2], [usize; 2])> {
    let t = fixture(name, mode)?;
    let (j, states) = t.build(q)?;
    let mut cut = [0; 2];
    if mode == "open" {
        for i in 0..2 {
            cut[i] = isolated(j.clone(), states[i], DURATION * rate(q)?, 0, |_, _, _| {})?.open;
        }
    }
    Ok((j, states, cut))
}
#[derive(Clone, Copy, Debug)]
pub struct Comparison {
    pub read: [Watch; 2],
    pub difference: usize,
    pub max_gap: f64,
    pub max_sum: f64,
    pub first_distinct: usize,
    pub old_until: f64,
    pub old_full: f64,
    pub old_signs: usize,
    pub last: usize,
}
pub fn compare(
    name: &str,
    mode: &str,
    q: usize,
    mut see: impl FnMut(usize, [State; 2], [Payment; 2]),
) -> Result<Comparison> {
    let t = fixture(name, mode)?;
    let h = rate(q)?;
    let (j, mut s, cut) = trial(name, mode, q)?;
    let mut base = Scales::new(t.lift, t.stiffness, h)?;
    let mut ports = [j.clone(), j];
    let mut watch = s.map(|u| Watch::start(ports[0].instrument(), u));
    for (k, c) in base.state.iter_mut().enumerate() {
        c.y = [s[k].y[0], s[k].y[1]];
        c.v = [s[k].v[0], s[k].v[1], s[k].v[3]];
        base.paid[k] = base.mount.energy(*c);
    }
    let (mut difference, mut first_distinct, mut old_signs) = (0, 0, 0);
    let (mut max_gap, mut max_sum, mut old_until, mut old_full) = (0_f64, 0_f64, 0_f64, 0_f64);
    let mut last = 0;
    see(0, s, [Payment::default(); 2]);
    for i in 1..=DURATION * h {
        if !base.held() {
            base.advance()?
        }
        let mut bill = [Payment::default(); 2];
        for r in 0..2 {
            if watch[r].held == 0 {
                bill[r] = ports[r].advance(&mut s[r], [0.; 2])?;
                watch[r].add(i, ports[r].instrument(), s[r], bill[r]);
                if i == cut[r] {
                    ports[r].open(&s[r])?
                }
                if ports[r].instrument().holds(&s[r]) {
                    watch[r].held = i
                }
            }
            let z = base.state[r];
            let delta = (z.y[0] - s[r].y[0]).abs().max((z.y[1] - s[r].y[1]).abs());
            if watch[r].first == 0 {
                old_until = old_until.max(delta)
            }
            old_full = old_full.max(delta);
            if band(z.gap()) != band(s[r].gap()) {
                old_signs += 1
            }
        }
        see(i, s, bill);
        let gap = (s[0].gap() - s[1].gap()).abs();
        max_gap = max_gap.max(gap);
        max_sum = max_sum.max((s[0].y[2] + s[1].y[2]).abs());
        let signs = usize::from(band(s[0].gap()) != band(s[1].gap()));
        difference += signs;
        if first_distinct == 0 && band(s[0].y[2]) != band(s[1].y[2]) {
            first_distinct = i
        }
        last = i;
        if watch.iter().all(|w| w.held > 0) && base.held() {
            let remaining = DURATION * h - i;
            difference += remaining * signs;
            for (r, now) in s.iter().enumerate() {
                if band(base.state[r].gap()) != band(now.gap()) {
                    old_signs += remaining
                }
            }
            break;
        }
    }
    for (w, k) in watch.iter_mut().zip(ports) {
        w.finish(k.instrument())?
    }
    Ok(Comparison {
        read: watch,
        difference,
        max_gap,
        max_sum,
        first_distinct,
        old_until,
        old_full,
        old_signs,
        last,
    })
}

/// Minimum required net work into the old three masses from a blank
/// to a positive hand mark. Minimise over all final ruler positions
/// and include both dry costs. Applies to the isolated fall materials.
pub fn deficit(m: Instrument, s: &State) -> Result<f64> {
    let b = m.mount.pair;
    let [x, y, _] = s.y;
    if !(x.abs() < MARK && b.spring == [1., 1.] && b.link == 0.125 && b.drag == [2. * MARK; 2]) {
        return Err("outside the loaded calibration");
    }
    // min_y U(1,y) + drag_R |y-y_now|, a soft threshold around
    // the unconstrained ruler minimum. x=1 is optimal if the
    // derivative of U with respect to x plus its dry cost is positive.
    let centre = b.link * MARK / (b.spring[1] + b.link);
    let radius = b.drag[1] / (b.spring[1] + b.link);
    let r = y.clamp(centre - radius, centre + radius);
    let [f, g] = b.strain([MARK, r]);
    if f + b.drag[0] < 0. {
        return Err("inactive hand constraint");
    }
    Ok(0.5 * (MARK * f + r * g) + b.drag[1] * (r - y).abs() + b.drag[0] * (MARK - x) - m.core(s))
}
