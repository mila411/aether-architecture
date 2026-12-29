use super::{close, single, table, Row, MARK, Q};

/// Independent material table. Spring constants, two dry limits and masses.
pub(super) fn params(device: &str, site: &str) -> [f64; 7] {
    match (device, site) {
        ("echo" | "hold", "A") => [16., 8., 16., 4e-5, 8e-5, 1., 0.25],
        ("echo" | "hold", "B") => [4., 2., 16., 6e-4, 1.5e-4, 1., 0.25],
        ("echo" | "hold", "C") => [2., 1., 4., 4e-5, 4e-5, 0.25, 0.125],
        ("pair" | "shed", "A") => [0.4, 8., 0.4, 1e-3, 5e-4, 1., 0.25],
        ("pair" | "shed", "B") => [
            8.,
            1.,
            8.,
            1e-5,
            if device == "pair" { 9e-5 } else { 1e-5 },
            0.5,
            0.5,
        ],
        ("pair" | "shed", "C") => [0.0625, 0.25, 0.125, 3e-5, 1e-5, 0.03125, 0.125],
        _ => unreachable!(),
    }
}
fn balance(b: &Row, marks: &[Row]) {
    let (d, c, q) = (&b["device"], &b["case"], b.u("q"));
    let rate = (64 * q) as f64;
    let mass = 8. * b.f("width") / rate;
    close(
        b.f("initial"),
        0.5 * b.f("speed").powi(2) + mass * b.f("packet").powi(2),
        2e-22,
    );
    close(b.f("p0"), b.f("speed") + mass * b.f("packet"), 1e-18);
    let loss = ["dry", "slip", "numerical", "removed"]
        .iter()
        .map(|k| {
            assert!(b.f(k) >= 0.);
            b.f(k)
        })
        .sum::<f64>();
    close(b.f("initial"), b.f("mechanical") + loss, 3e-20);
    close(b.f("p0"), b.f("p1") + b.f("support"), 6e-17);
    for k in ["step_error", "line_error", "total_error"] {
        close(b.f(k), 0., 3e-20)
    }
    close(b.f("impulse_error"), 0., 3e-19);
    if b.u("send") != 0 {
        assert_eq!(b.u("arrival"), b.u("send") + 512 * q)
    }
    let mut stored = b.f("field");
    for site in ["A", "B", "C"] {
        let r = single(marks, d, c, q, site);
        let [k, l, h, f, g, m, n] = params(d, site);
        let [x, y, v, u] = ["x", "y", "v", "u"].map(|k| r.f(k));
        let stick = v == 0.
            && u == 0.
            && (k * x + h * (x - y)).abs() <= f
            && (l * y - h * (x - y)).abs() <= g;
        assert_eq!(stick, r.u("holds") == 1);
        stored += 0.5 * (k * x * x + l * y * y + h * (x - y).powi(2) + m * v * v + n * u * u);
        close(
            r.f("limit"),
            ((l + h) * f + h * g) / (k * l + h * (k + l)),
            1e-17,
        );
        if b.u("fixed") > 0 {
            assert!(stick && b.f("field") == 0. && x.abs() <= r.f("limit") + 1e-17);
            assert_eq!(x.abs() >= MARK, r.u("last") == b.u("fixed"));
        }
        assert_eq!(r.u("start") == 0, r.f("high") < MARK && r.f("low") > -MARK);
        assert_eq!(r.u("start") == 0, r.u("entries") == 0);
        if r.u("start") > 0 {
            assert!(r.f("first").abs() >= MARK && r.u("last") >= r.u("start"))
        }
        if c == "tail" || c == "empty" {
            assert_eq!(r.u("last_motion"), 0);
            assert_eq!([x, y, v, u], [0.; 4])
        }
    }
    close(stored, b.f("mechanical"), 1e-21);
    if c == "tail" {
        close(b.f("slip"), b.f("initial"), 1e-23)
    }
}

fn weak(marks: &[Row]) {
    for r in table("contrast") {
        let (d, c, q) = (&r["device"], &r["case"], r.u("q"));
        let a = single(marks, d, "main", q, "B");
        let b = single(marks, d, c, q, "B");
        let [k, l, h, _, g, _, _] = params(d, "B");
        let width = if d == "hold" { 16. } else { 24. };
        let e = width / 64. * (0.75 * g).powi(2) / 8.;
        close(e, r.f("initial"), 1e-23);
        close(
            e,
            r.f("end") + r.f("slip") + r.f("dry") + r.f("numerical"),
            1e-21,
        );
        let lim = (2. * e / (k + h * l / (h + l))).sqrt();
        close(lim, r.f("limit"), 1e-18);
        assert!(r.f("max_delta_x") <= lim && r.f("max_error") < 1e-21 && r.f("max_gain") < 1e-21);
        assert_eq!(r.u("first"), q * if c == "later" { 288 } else { 192 } + 1);
        close(r.f("x_change"), b.f("x") - a.f("x"), 1e-22);
        close(r.f("pad_change"), b.f("y") - a.f("y"), 1e-22);
        if d == "hold" && c == "later" {
            assert!(r.f("max_delta_x") == 0. && r.f("pad_change") > 0.)
        }
    }
    for r in table("replay") {
        let q = r.u("q");
        assert_eq!(r.u("first"), r.u("send") + 8 * q);
        assert_eq!(r.u("arrival"), r.u("send") + 512 * q);
        assert!(r.u("first_change") == r.u("first") && r.u("last") < r.u("arrival"));
        assert!(r.f("peak_force_ratio") < 0.44 && r.f("energy") > 0.);
        assert_eq!(r.u("moved_C") + r.u("alone_moved"), 0);
        assert_eq!(r.u("alone_fixed") + r.u("copy_fixed"), 2);
        assert_eq!(r.f("matched_error").abs() + r.f("copy_error").abs(), 0.);
        close(r.f("energy"), r.f("alone_heat"), 1e-22);
        assert_eq!(
            r.f("replayed_B"),
            single(marks, "echo", "main", q, "B").f("x")
        );
    }
    // The dense part of the recorded trace includes every nonzero
    // returning sample in the self-reflection experiment.
    let mut launch = vec![0.; 941];
    let mut energy = 0.;
    for row in table("traces") {
        if &row["device"] != "echo" {
            continue;
        }
        let k = row.u("tick");
        if !(668..=940).contains(&k) {
            continue;
        }
        launch[k] = row.f("sent");
        let a = row.f("into_pad");
        close(a, launch[k - 32] * 31. / 33., 1e-19);
        energy += 8. * a * a / 256.;
        assert_eq!(row.f("C"), 0.);
    }
    close(
        energy,
        table("replay")
            .iter()
            .find(|r| r.u("q") == 4)
            .unwrap()
            .f("energy"),
        1e-22,
    );
}

pub fn check() {
    let marks = table("marks");
    let budgets = table("budgets");
    for b in &budgets {
        balance(b, &marks)
    }
    weak(&marks);
    for q in Q {
        let m = |d, c, site| single(&marks, d, c, q, site);
        let no = m("hold", "main", "B");
        let yes = m("hold", "both", "B");
        let echo = m("echo", "main", "B");
        assert!(no.f("x") < MARK && no.u("leave") > 0 && no.u("holds") == 1);
        for y in [yes, echo] {
            assert!(y.f("x") >= MARK && y.u("leave") == 0 && y.u("start") == no.u("start"));
        }
        for c in ["main", "tail", "opposite", "later"] {
            assert_eq!(m("pair", c, "C").u("start"), 0)
        }
        for d in ["hold", "pair"] {
            let site = if d == "hold" { "B" } else { "C" };
            let x = m(d, "both", site).f("x");
            assert!(x >= MARK);
            assert_eq!(x, -m(d, "mirror", site).f("x"))
        }
        assert!(m("pair", "both", "B").u("leave") < m("pair", "both", "C").u("start"));
        for d in ["hold", "pair", "echo", "shed"] {
            assert!(single(&budgets, d, "main", q, "").u("fixed") > 0);
        }
        for c in ["main", "keep", "strict"] {
            let row = m("shed", c, "C");
            assert!(row.u("holds") == 1 && row.f("x") >= MARK)
        }
        for c in ["before", "omit", "after", "mute"] {
            assert_eq!(m("shed", c, "C").u("start"), 0)
        }
        assert!(m("shed", "flip", "C").f("x") <= -MARK);
        assert_eq!(
            m("shed", "reverse", "C").f("x"),
            -m("shed", "main", "C").f("x")
        );
    }
    println!(
        "Six moving masses · energy, support impulse, static limits and weak returns verified"
    );
}
