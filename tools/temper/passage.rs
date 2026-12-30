//! Reconstruct the ports from archived velocities and empty delays.
//! Check balance on the observed trajectory without solving for a velocity.
use super::{close, one, table, Row, KICK};
use std::collections::VecDeque;

type State = [f64; 5]; // position, velocity, elastic component, skin and backing heat
fn values(x: &Row) -> [State; 3] {
    ["a", "b", "c"].map(|site| ["y", "v", "e", "s", "b"].map(|k| x.f(&format!("{site}{k}"))))
}

#[derive(Clone, Copy)]
struct Pair {
    mass: f64,
    k: f64,
    drag: f64,
    rate: f64,
}
fn energy(x: State, m: Pair) -> f64 {
    (m.mass * x[1].powi(2) + m.k * x[0].powi(2) + 4. * x[2].powi(2)) * 0.5
}
fn verify(
    old: State,
    next: State,
    m: Pair,
    h: f64,
    port_force: f64,
    delivered: f64,
) -> (f64, bool) {
    let [y, v, e, s, b] = next;
    let [u, w, a, hot, base] = old;
    let phi = hot / (hot + 8.);
    let cap = 16. / (1. + 3. * phi);
    let rate = m.rate * (1. + 15. * phi);
    // Three independently checkable residuals. The solver uses a piecewise
    // implicit equation. Here the two measured velocities are already known.
    close(y - u, h * v, 4e-15);
    close(
        m.mass * (v - w),
        h * (port_force - m.drag * v - m.k * (u + y) / 2. - 4. * e),
        1e-14,
    );
    close(
        4. * e,
        (4. * (a + y - u) / (1. + h * rate)).clamp(-cap, cap),
        1e-14,
    );
    let flow = h * rate * e;
    let slide = (y - e) - (u - a) - flow;
    if slide.abs() > 2e-14 {
        close(4. * e, cap.copysign(slide), 1e-12);
    }
    let flux = h * (s / 8. - b / 64.);
    close(s - hot + flux, 4. * e * flow + cap * slide.abs(), 1e-13);
    close(b - base - flux, h * m.drag * v * v, 2e-14);
    let loss = (m.mass * (v - w).powi(2) + 4. * (e - a).powi(2)) * 0.5;
    close(delivered, h * port_force * v, 2e-15);
    close(
        delivered,
        energy(next, m) - energy(old, m) + (s - hot) + (b - base) + loss,
        8e-14,
    );
    (loss, slide.abs() > 2e-14)
}

fn audit(name: &str, live: &[&Row], twin: &[&Row], summaries: &[Row]) -> usize {
    let common = Pair {
        mass: 1.,
        k: 1.,
        drag: 0.5,
        rate: 0.5,
    };
    let light = Pair {
        mass: 0.25,
        k: 0.125,
        drag: 0.0625,
        rate: 4.,
    };
    let mut start = [[0.; 5]; 3];
    start[1][1] = KICK;
    let (q, duration, z, lengths, cut, materials) = match name {
        "cross" => {
            start[0][0] = -8.;
            start[0][2] = 2.;
            (4, 6, 2., [3, 3], 0, [common; 3])
        }
        "yield" => {
            start[0][0] = -10.;
            start[0][2] = 2.5;
            (
                4,
                6,
                2.,
                [4, 4],
                0,
                [
                    Pair {
                        rate: 1. / 32.,
                        ..common
                    },
                    common,
                    common,
                ],
            )
        }
        "quiet" => (
            4,
            12,
            2.,
            [4, 4],
            280,
            [light, Pair { k: 0.5, ..common }, light],
        ),
        "unwind" => {
            start[1][1] = 0.;
            start[2][1] = KICK;
            (
                2,
                28,
                4.,
                [4, 12],
                1248,
                [
                    Pair {
                        k: 2.,
                        rate: 2.,
                        ..common
                    },
                    Pair {
                        k: 2.,
                        rate: 1.,
                        ..common
                    },
                    Pair {
                        mass: 4.,
                        k: 0.25,
                        ..common
                    },
                ],
            )
        }
        _ => unreachable!(),
    };
    let h = 1. / (64 * q) as f64;
    let [l, r] = lengths.map(|n| n * 64 * q);
    let fork = cut * q;
    let arrival = fork + l + 1;
    let w = [0.5, -1., -0.5];
    let count = 64 * q * duration;
    assert_eq!(live.len(), count + 1);
    assert_eq!(twin.len(), live.len());
    for (held, records) in [live, twin].into_iter().enumerate() {
        let summary = one(summaries, |x| {
            x.u("q") == q
                && x.u("held") == held
                && if name == "unwind" {
                    x.is("mode", "full") && x.u("time") == duration
                } else {
                    x.is("name", name)
                }
        });
        assert_eq!(summary.u("cut"), fork);
        assert_eq!(summary.u("change"), arrival);
        let mut lines = 0.;
        let mut signed = 0.;
        let mut loss = 0.;
        let initial: f64 = (0..3).map(|i| energy(start[i], materials[i])).sum();
        let mut a = VecDeque::from(vec![[0., 0.]; l]);
        let mut c = VecDeque::from(vec![[0., 0.]; r]);
        let mut old = start;
        let mut first_slide = [None; 3];
        let mut edges = [Vec::new(), Vec::new()];
        let mut work = 0.;
        for (t, row) in records.iter().enumerate() {
            let next = values(row);
            assert_eq!((row.u("step"), row.u("q")), (t, q));
            if t == 0 {
                assert_eq!(next, start);
                continue;
            }
            let [[_, uy, ..], [y, v, e, ..], [_, uz, ..]] = next;
            if held == 1 {
                let other = values(live[t]);
                if t <= fork {
                    assert_eq!(next, other)
                }
                if t < arrival {
                    assert_eq!(next[1], other[1])
                }
                if t == arrival {
                    assert_ne!(next[1], other[1])
                }
                if name == "unwind" {
                    assert_eq!(next[2], other[2])
                }
            }
            let [ab, ba] = a.pop_front().unwrap();
            let [cb, bc] = c.pop_front().unwrap();
            let [p, d, j, k] = [uy / 2. - ba, cb + v / 2., ab - v / 2., uz / 2. - bc];
            a.push_back([p, d]);
            c.push_back([k, j]);
            signed += h * ((p - d - k + j) - (ab - ba - cb + bc));
            let power = [
                ba * ba - p * p,
                ab * ab + cb * cb - d * d - j * j,
                bc * bc - k * k,
            ]
            .map(|x| 2. * h * z * x);
            let force = [2. * ba - uy / 2., 2. * (ab - cb) - v, 2. * bc - uz / 2.].map(|x| z * x);
            let mut energy_sum = 0.;
            for i in 0..3 {
                let mut m = materials[i];
                if i == 0 && held == 1 && t > fork {
                    m.rate = 0.;
                }
                let (drop, dry) = verify(old[i], next[i], m, h, force[i], power[i]);
                if dry {
                    first_slide[i].get_or_insert(t);
                }
                loss += drop;
                lines -= power[i];
                energy_sum += energy(next[i], m) + next[i][3] + next[i][4];
                signed -= w[i] * (next[i][0] - old[i][0]);
            }
            close(signed, 0., 1e-11);
            assert!(lines >= -1e-10);
            close(energy_sum + lines + loss, initial, 1e-10);
            if t >= arrival {
                work += power[1]
            }
            for (i, value) in [y, y - e].into_iter().enumerate() {
                if (value.abs() >= 1.) != (edges[i].len() % 2 == 1) {
                    edges[i].push(t);
                    if edges[i].len() % 2 == 1 {
                        assert_eq!(value.is_sign_negative(), name == "unwind");
                    }
                }
            }
            if t as i64 == summary.i("b_back") {
                close(work, summary.f("b_work"), 1e-11)
            }
            old = next;
        }
        // Check the remaining line contents independently of the incremental account.
        close(
            lines,
            2. * z * h * a.iter().chain(&c).map(|[x, y]| x * x + y * y).sum::<f64>(),
            1e-10,
        );
        for (i, cols) in [
            ["b_first", "b_loss", "b_back"],
            ["b_p_first", "b_p_loss", "b_p_back"],
        ]
        .iter()
        .enumerate()
        {
            for (j, key) in cols.iter().enumerate() {
                let when = summary.i(key);
                if when <= count as i64 {
                    assert_eq!(
                        edges[i].get(j).map_or(-1, |v| *v as i64),
                        when,
                        "{name} {key}"
                    );
                }
            }
        }
        for (j, key) in ["a_slide", "b_slide", "c_slide"].iter().enumerate() {
            if j == 2 && name != "unwind" {
                continue;
            }
            let t = summary.i(key);
            if t <= count as i64 {
                assert_eq!(first_slide[j].map_or(-1, |s| s as i64), t)
            }
        }
    }
    2 * count
}
pub(super) fn check() {
    let live = table("live");
    let twin = table("held");
    let complete = table("complete");
    let focus = table("focus");
    let unwind = table("unwind");
    let mut n = 0;
    for name in ["cross", "quiet", "yield"] {
        n += audit(
            name,
            &live
                .iter()
                .filter(|r| r.is("name", name))
                .collect::<Vec<_>>(),
            &twin
                .iter()
                .filter(|r| r.is("name", name))
                .collect::<Vec<_>>(),
            &focus,
        )
    }
    n += audit(
        "unwind",
        &complete
            .iter()
            .filter(|r| r.is("held", "0"))
            .collect::<Vec<_>>(),
        &complete
            .iter()
            .filter(|r| r.is("held", "1"))
            .collect::<Vec<_>>(),
        &unwind,
    );
    println!(
        "Reconstructed {n} steps across eight runs, {} pair balances",
        3 * n
    );
}
