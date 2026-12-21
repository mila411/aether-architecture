use aether_wake::{
    history::{bench::*, *},
    *,
};

#[test]
fn all_parity_resolved_input_correlations_can_match() {
    let row = histories()[0];
    let [x, y] = [0b000011010110, 0b001001011100].map(|mask| broadcast(&mut old(row), mask, FRAME));
    assert_eq!(x.map(|v| v[0]), y.map(|v| v[0]));
    // For these separable fronts every temporal product factors through
    // the same spatial array and the signs at the first pixel.
    for t in 0..LENGTH {
        for (u, v) in [(x[t], x[LENGTH - 1]), (y[t], y[LENGTH - 1])] {
            assert_eq!(u.map(|z| z * v[0]), v.map(|z| z * u[0]));
        }
        for p in 0..2 {
            let moment = |a: Front, k: Option<usize>| {
                (p..N)
                    .step_by(2)
                    .map(|j| a[j] * k.map_or(1, |d| a[(j + d) % N]))
                    .sum::<i8>()
            };
            for lag in std::iter::once(None).chain((0..N).map(Some)) {
                assert_eq!(moment(x[t], lag), moment(y[t], lag));
            }
        }
    }
    for (law, expected) in [(Law::default(), [51, 24]), (Law::linear(), [92, 92])] {
        let grants = [x, y].map(|ch| {
            let w = read(
                &ch,
                Eye {
                    law,
                    ..Eye::default()
                },
                |_, _, _| {},
            );
            assert_eq!(w.book, old(row).book);
            future(w, law, false, JOB_PRICE, |_, _, _, _| {}).fresh
        });
        assert_eq!(grants, expected);
    }
}
