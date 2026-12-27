#![forbid(unsafe_code)]
use aether_chime::{bench::Bench, duet, end::End, series::Window, Result, CATCH, MARGIN};
#[test]
fn only_release_in_complete_darkness_returns() -> Result<()> {
    let mut initial = [None, None];
    for signs in ["++", "+-", "-+", "--"] {
        for connected in [true, false] {
            let mut pulses = duet::pair(signs, 2.125, 1.)?;
            for p in &mut pulses[2..] {
                *p = p.scaled(1.28125);
            }
            let bench = Bench {
                material: End::new(0.0625, 1., 0.75),
                flight: 0.75,
                connected,
            };
            let mut film = Vec::new();
            let trial = bench.control(512, 12., &pulses, Window::Ring(3.125), |_, _, step| {
                film.push(step)
            })?;
            let ring = trial.ring.unwrap();
            let live = trial.cut;
            let a = live.book;
            assert!(ring.start < 3.125 && ring.stop == 3.875);
            assert!(ring.residual().abs() < 1e-12 && live.residual().abs() < 1e-12);
            assert!(ring.light > 0.0009 && ring.light < CATCH / 8.);
            assert!((ring.work - 0.75 * ring.light).abs() < 1e-12);
            assert!(a.shade > 0.);
            let returned = if connected { ring.light } else { 0. };
            assert!((a.returns - a.diverted - returned).abs() < 1e-12);
            let side = usize::from(signs.starts_with('-'));
            assert_eq!(ring.light, *initial[side].get_or_insert(ring.light));
            assert!((ring.light - initial[0].unwrap()).abs() < 1e-14);
            for sample in &film[(512. * ring.start) as usize..(512. * ring.stop) as usize] {
                assert_eq!(sample.arriving, 0.);
                assert_eq!(sample.velocity, sample.answer);
            }
            let same = matches!(signs, "++" | "--");
            assert_eq!(
                live.count(MARGIN),
                Some(if same == connected { 2 } else { 1 })
            );
        }
    }
    Ok(())
}
