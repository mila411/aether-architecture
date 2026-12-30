#![forbid(unsafe_code)]
use aether_lamella::{bench::Book, cases::trial, world::World};
use aether_temper::{
    predecessor::{Law, Pad},
    Launch, Result,
};

#[test]
fn dry_limit_matches_lamella_including_all_later_replies() -> Result<()> {
    let launch = Launch::prepare()?;
    for name in ["firm", "soft"] {
        let t = trial(name, 4)?;
        let mut a = World::new(t.setup, 4, t.past.speeds(launch))?;
        let mut b = a.clone();
        let mut costs = Book::default();
        let start = b.total();
        let law = Law {
            rate: 0.,
            feedback: false,
        };
        let mut pad = Pad::default();
        for i in 1..=8192 {
            let old = a.advance()?;
            let new = law.tick(&mut b, &mut pad, i)?;
            assert_eq!(old.echo.from, new.echo.from);
            assert_eq!(old.echo.to, new.echo.to);
            assert_eq!(a.surfaces(), b.surfaces());
            assert_eq!(a.receiver(), b.receiver());
            costs.add(new);
        }
        costs.finish(start, b.total())?;
        assert!(pad.dry > 0. && pad.flow == 0.)
    }
    Ok(())
}

#[test]
fn a_ledger_can_begin_with_charged_arms_and_a_moving_pad() -> Result<()> {
    let t = trial("soft", 4)?;
    let mut w = World::new(t.setup, 4, t.past.speeds(Launch::prepare()?))?;
    for _ in 0..7000 {
        w.advance()?;
    }
    let start = w.total();
    assert!(start.receiver > 0. && start.arms > 0.);
    let mut book = Book::default();
    for _ in 0..256 {
        book.add(w.advance()?);
    }
    let ledger = book.finish(start, w.total())?;
    assert!(ledger.line_error.abs() < 1e-19 && ledger.load_error.abs() < 1e-19);
    Ok(())
}
