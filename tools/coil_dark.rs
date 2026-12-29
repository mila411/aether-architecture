//! Replay only the unilluminated ring from the exported binary states.
//! The simulation rotates four full arrays after a kick. Here each
//! characteristic stays in its initial slot. A site addresses two slots
//! by elapsed distance around a circuit. No simulation objects are used.
use super::Row;

#[derive(Default)]
struct Stroke {
    tick: usize,
    sites: usize,
    work: f64,
}

fn equal_bits(a: &[[f64; 4]], b: &[[f64; 4]]) -> bool {
    a.len() == b.len()
        && a.iter()
            .zip(b)
            .all(|(x, y)| x.map(f64::to_bits) == y.map(f64::to_bits))
}

// A plain sum over a few positive numbers can differ from the compensated
// ledger. Scale this check to the actual amount, even below 1e-20.
fn check_sum(value: f64, stored: f64, terms: usize) {
    assert!(value.is_finite() && stored >= 0.);
    assert!((value - stored).abs() <= stored * (terms + 2) as f64 * f64::EPSILON);
}

pub(super) fn replay(sections: &[(usize, Vec<[f64; 4]>)], cycle: &Row, decay: &[&Row]) -> usize {
    let n = cycle.num("n");
    let drag = cycle.num("drag");
    let length = 16 * n;
    let charge = drag as f64 / (n + drag) as f64;
    let first = sections[0].0;
    let last = cycle.num("last");
    let search = sections.last().unwrap().0;
    // These bounds describe the archive. Reject a corrupt run length.
    assert!(first < last && last <= 8192 && (last - first) % 16 == 0);
    assert!(matches!((n, drag), (16 | 32 | 64 | 128, 4) | (64, 96)));
    let mut state = sections[0].1.clone();
    let mut saved = 1;
    let mut marks = Vec::<Stroke>::new();
    let mut was_active = false;
    let mut checked = 0;

    // All cuts lie between marks. Include one extra replay after the first
    // observed recurrence, just as for the reported bill on a repeated orbit.
    for start in (first..=last).step_by(16) {
        let before = state.clone();
        let mut changed = false;
        let mut bill = 0.;
        let mut sites = 0;
        let earlier = marks.len();
        for t in 0..length {
            let mut active = false;
            for i in 7 * n..9 * n {
                let right = (i + length - t) % length;
                let left = (i + t) % length;
                let old = [
                    state[right][0],
                    state[left][1],
                    state[right][2],
                    state[left][3],
                ];
                let v = (old[0] + old[1]) - (old[2] + old[3]);
                if v.abs() <= 0.125 {
                    continue;
                }
                let j = charge * if v > 0. { v - 0.125 } else { v + 0.125 };
                let w = j * (v - j) / n as f64;
                assert!(w > 0.);
                let now = [
                    old[0] - j / 2.,
                    old[1] - j / 2.,
                    old[2] + j / 2.,
                    old[3] + j / 2.,
                ];
                changed |= now.map(f64::to_bits) != old.map(f64::to_bits);
                state[right][0] = now[0];
                state[left][1] = now[1];
                state[right][2] = now[2];
                state[left][3] = now[3];
                if !active && !was_active {
                    marks.push(Stroke {
                        tick: start * n + t,
                        ..Stroke::default()
                    });
                }
                active = true;
                let m = marks.last_mut().unwrap();
                m.sites += 1;
                m.work += w;
                bill += w;
                sites += 1;
            }
            was_active = active;
        }
        assert!(!was_active, "unexpected stroke at cut");
        if saved < sections.len() && sections[saved].0 == start + 16 {
            assert!(
                equal_bits(&state, &sections[saved].1),
                "saved sections disagree"
            );
            saved += 1;
        }
        if start >= search {
            assert_eq!(equal_bits(&before, &state), start + 16 >= last);
        }
        if start == last {
            assert!(!changed, "a repeated circuit made a resolved transfer");
            assert_eq!(marks.len() - earlier, cycle.num("round"));
            assert_eq!(cycle.num("ended") == 1, sites == 0);
            check_sum(bill, cycle.x("nominal_in_cycle"), sites);
            check_sum(bill, cycle.x("unmoved_in_cycle"), sites);
            marks.truncate(earlier);
        }
        checked += 1;
    }
    assert_eq!(saved, sections.len());
    let rows = decay
        .iter()
        .filter(|r| r.num("tick") >= first * n)
        .collect::<Vec<_>>();
    assert_eq!(marks.len(), rows.len());
    for (s, r) in marks.iter().zip(rows) {
        assert_eq!((s.tick, s.sites), (r.num("tick"), r.num("sites")));
        check_sum(s.work, r.x("work"), s.sites);
    }
    checked
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_blank_or_opposite_zero_cannot_hide_a_debit() {
        assert!(!equal_bits(&[[0.; 4]], &[[-0.; 4]]));
        assert!(!equal_bits(&[], &[[0.; 4]]));
        assert!(std::panic::catch_unwind(|| check_sum(0., 1e-20, 4)).is_err());
    }
}
