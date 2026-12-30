//! Reconstruct motion at both ends from archived samples alone.
//! These equations use four absolute momenta. The solver works in
//! reduced relative coordinates and solves a two-constraint dual.
use super::{close, one, table, Row, MARK};

fn field(r: &Row, k: usize, key: &str) -> f64 {
    r.f(&format!("c{k}_{key}"))
}

fn contact(t: &Row, k: usize, a: &Row, b: &Row) {
    let h = 1. / (64. * t.f("q"));
    let z = t.f("z");
    let g = t.f("shear");
    let bond = t.f("bond");
    let eta = t.f("viscosity");
    let cap = 1.5 * MARK * t.f("strength");
    let m = 6. / 256. * t.f("share");
    let masses = [1. / 16., 6. / 256. - m, m, 1. / 128.];
    let before = |key| field(a, k, key);
    let now = |key| field(b, k, key);
    let mid = |key| 0.5 * (before(key) + now(key));
    let dv = |key| now(key) - before(key);
    let w = |key| now(key) - now("vp");
    let mut loss = 0.;
    let mut change = 0.;
    for (i, key) in ["vx", "vd", "vs", "vp"].into_iter().enumerate() {
        loss += 0.5 * masses[i] * dv(key).powi(2);
        change += masses[i] * dv(key) * mid(key);
    }
    for (key, vel) in [("x", "vx"), ("s", "vs"), ("d", "vd")] {
        close(dv(key), h * w(vel), 1e-19)
    }
    for (pos, e, slip, force, c, limit) in [
        ("s", "es", "ps", "fs", 1. / g, cap),
        ("x", "ex", "px", "fx", t.f("compliance"), 1.5 * MARK),
    ] {
        let trial = before(e) + dv(pos);
        let elastic = trial.clamp(-limit * c, limit * c);
        close(now(e), elastic, 1e-19);
        close(now(e), c * now(force), 1e-18);
        close(trial - elastic, now(slip), 1e-19);
        assert!(now(force).abs() <= limit + 1e-18);
        close(now(slip) * now(force), limit * now(slip).abs(), 1e-24);
        loss += limit * now(slip).abs();
        if c > 0. {
            change += dv(e) * mid(e) / c;
            loss += 0.5 * dv(e).powi(2) / c;
        }
    }
    let jaw = |r: f64| 16. * (r - r.clamp(-0.25 * MARK, 0.25 * MARK)).powi(2);
    let delta = jaw(now("x") - now("d")) - jaw(before("x") - before("d"));
    let j = now("jaw");
    close(j * (w("vx") - w("vd")), delta, 1e-23);
    change += delta
        + mid("x") * dv("x") / 8.
        + mid("d") * dv("d") / 2.
        + bond * (mid("d") - mid("s")) * (dv("d") - dv("s"));
    let drag = eta * (now("vd") - now("vs"));
    let bforce = drag + bond * (mid("d") - mid("s"));
    let port = h * z * (now("a") - now("b"));
    let x = -h * (mid("x") / 8. + now("fx")) - j;
    let d = j - h * (mid("d") / 2. + bforce);
    let s = h * (bforce - now("fs")) + port;
    let p = h * 4. * (now("f") - now("g")) - x - d - s;
    for ((v, i), m) in ["vx", "vd", "vs", "vp"]
        .into_iter()
        .zip([x, d, s, p])
        .zip(masses)
    {
        close(m * dv(v), i, 1e-18);
    }
    close(now("g"), now("vp") / 2., 1e-18);
    close(now("b"), w("vs") / 2. - now("a"), 1e-18);
    loss += h * drag * (now("vd") - now("vs")) + h * 4. * (now("f") - now("g")).powi(2);
    let flux = h * 4. * (now("f").powi(2) - now("g").powi(2))
        + 2. * h * z * (now("a").powi(2) - now("b").powi(2));
    close(change + loss, flux, 1e-22)
}

fn load(t: &Row, fixed: bool, a: &Row, b: &Row) {
    let h = 1. / (64. * t.f("q"));
    let z = t.f("z");
    let (u, v) = (b.f("u0"), b.f("u1"));
    let w = b.f("v");
    close(b.f("r0"), v + w / 2., 1e-18);
    close(b.f("r1"), u - w / 2., 1e-18);
    let flux = 2. * h * z * (u * u + v * v - b.f("r0").powi(2) - b.f("r1").powi(2));
    close(b.f("work"), flux, 1e-23);
    if fixed {
        for key in [
            "y",
            "v",
            "e",
            "plastic",
            "work",
            "heat",
            "viscous",
            "numerical",
        ] {
            assert_eq!(b.f(key), 0.)
        }
        return;
    }
    let mu = t.f("mu");
    let cap = t.f("limit") * MARK;
    let pad = t.f("pad");
    let gamma = t.f("drag");
    let trial = a.f("e") + h * w;
    let f = (pad * trial).clamp(-cap, cap);
    close(b.f("e"), f / pad, 1e-19);
    close(b.f("y"), a.f("y") + h * w, 1e-19);
    close(b.f("plastic"), trial - f / pad, 1e-19);
    let impulse = h * z * (2. * (u - v) - w);
    let k = t.f("k");
    let spring = k * (b.f("y") + a.f("y")) / 2.;
    close(
        mu * (w - a.f("v")),
        impulse - h * (spring + gamma * w + f),
        1e-19,
    );
    close(b.f("heat"), cap * b.f("plastic").abs(), 1e-24);
    close(b.f("viscous"), h * gamma * w * w, 1e-24);
    let num = 0.5 * (mu * (w - a.f("v")).powi(2) + pad * (b.f("e") - a.f("e")).powi(2));
    close(b.f("numerical"), num, 1e-24);
    let energy =
        |x: &Row| 0.5 * (mu * x.f("v").powi(2) + pad * x.f("e").powi(2) + k * x.f("y").powi(2));
    close(
        energy(b) - energy(a) + b.f("heat") + b.f("viscous") + num,
        flux,
        1e-23,
    );
}

fn first(rows: &[&Row], at: usize, p: impl Fn(&Row) -> bool) -> usize {
    rows.iter()
        .find(|r| r.u("tick") >= at && p(r))
        .map_or(0, |r| r.u("tick"))
}
pub(super) fn check() {
    let (edges, control, profile) = (table("live"), table("fixed"), table("series"));
    let (trials, events) = (table("trials"), table("events"));
    for (case, q) in [
        ("base", 4),
        ("clear", 4),
        ("edge", 4),
        ("firm", 16),
        ("soft", 16),
    ] {
        let e = one(&events, |e| {
            e.is("case", case)
                && e.is("mode", "normal")
                && e.is("past", "mixed")
                && trials[e.u("id") - 1].u("q") == q
        });
        let t = &trials[e.u("id") - 1];
        let n = 1704 * q + 1;
        let flight = q * t.u("length");
        let at = |r: &&Row| r.is("case", case) && r.u("q") == q;
        let p = edges.iter().filter(at).collect::<Vec<_>>();
        let f = control.iter().filter(at).collect::<Vec<_>>();
        assert_eq!(p.len(), 54 * q + 1);
        assert_eq!(p.len(), f.len());
        for (rows, locked) in [(&p, false), (&f, true)] {
            for (i, r) in rows.iter().enumerate() {
                assert_eq!(r.u("tick"), n - 6 * q + i);
                if i >= flight {
                    let a = rows[i - flight];
                    for k in 0..2 {
                        assert_eq!(field(a, k, "b"), r.f(&format!("u{k}")));
                        assert_eq!(a.f(&format!("r{k}")), field(r, k, "a"));
                    }
                }
                if i > 0 {
                    for k in 0..2 {
                        contact(t, k, rows[i - 1], r)
                    }
                    load(t, locked, rows[i - 1], r);
                }
            }
            for k in 0..2 {
                let name = if locked { "fixed" } else { "live" };
                let hand = first(rows, n, |r| field(r, k, "x").abs() >= MARK);
                assert_eq!(hand, t.u(&format!("{name}{k}_back")));
                let slip = first(rows, n, |r| field(r, k, "ps") != 0.);
                let date = t.u(&format!("{name}{k}_yield"));
                assert_eq!(slip, if date <= n + 48 * q { date } else { 0 });
            }
        }
        let first_diff = |key| first(&p, 0, |r| field(r, 0, key) != field(r, 1, key));
        assert_eq!(first_diff("f"), t.u("wave"));
        assert_eq!(first_diff("es"), t.u("stretch"));
        assert_eq!(first_diff("b"), e.u("out"));
        assert_eq!(first(&p, 0, |r| r.f("u0") != r.f("u1")), t.u("front"));
        assert_eq!(first(&p, 0, |r| r.f("work") > 0.), t.u("paid"));
        assert_eq!(first(&p, 0, |r| r.f("plastic") != 0.), t.u("receipt"));
        let between = |key| {
            p.iter()
                .zip(&f)
                .find(|(a, b)| (0..2).any(|k| field(a, k, key) != field(b, k, key)))
                .map_or(0, |(a, _)| a.u("tick"))
        };
        assert_eq!(between("a"), t.u("reaction"));
        assert_eq!(between("x"), t.u("hand"));
        let mut reserve = f64::INFINITY;
        for r in &p {
            if (n..=t.u("receipt")).contains(&r.u("tick")) {
                for k in 0..2 {
                    reserve = reserve.min(1.5 * t.f("strength") - field(r, k, "fs").abs() / MARK);
                    assert_eq!(field(r, k, "ps"), 0.);
                }
            }
        }
        close(reserve, t.f("reserve"), 1e-11);
        let mut paid = 0.;
        for r in &p {
            paid += r.f("work");
            let i = r.u("tick");
            if i % (2 * q) != 0 {
                continue;
            }
            let y = one(&profile, |z| z.is("case", case) && z.u("tick") == i);
            close(y.f("work"), paid, 1e-23);
            close(y.f("set"), (r.f("y") - r.f("e")) / MARK, 1e-11);
            for k in 0..2 {
                for (key, z) in [
                    ("live", field(r, k, "x")),
                    ("fixed", field(f[i + 6 * q - n], k, "x")),
                    ("e", field(r, k, "es")),
                    ("d", field(r, k, "d")),
                    ("p", field(r, k, "s") - field(r, k, "es")),
                ] {
                    close(y.f(&format!("{key}{k}")), z / MARK, 1e-11);
                }
            }
        }
    }
    println!("Contact impulses, storage, work, arm transit and event dates agree on both traces")
}
