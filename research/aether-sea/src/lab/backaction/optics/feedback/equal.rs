//! Calibrate a control on a disposable copy. The resulting schedule is
//! fixed before propagation. Neither a detector nor its response law has
//! to know the charge on the other side during the measured experiment.
use super::*;

const TARGET: f64 = 2. / 3.;

#[derive(Clone, Copy)]
struct Schedule {
    count: [usize; 2],
    matched: bool,
}

impl Schedule {
    fn last(self) -> usize {
        self.count[0].max(self.count[1]) - 1
    }
    fn open(self, round: usize) -> [bool; 2] {
        self.count.map(|k| round < k)
    }
}

struct Calibration {
    prior: f64,
    offer: f64,
    setting: f64,
}

fn calibrate(start: &Run, clock: &Clock, plan: Schedule) -> Result<Calibration> {
    let mut copy = start.clone();
    for round in 0..plan.last() {
        copy.to(READ + clock.stride * round)?;
        clock.sample(&mut copy, plan.open(round))?;
    }
    copy.to(READ + clock.stride * plan.last())?;
    let prior = copy.sea.budget().stored;
    clock.expose(&mut copy, plan.open(plan.last()), 1.)?;
    let offer = copy.sea.budget().stored - prior;
    let setting = if plan.matched {
        (TARGET - prior) / offer
    } else {
        0.5
    };
    Ok(Calibration {
        prior,
        offer,
        setting,
    })
}

#[derive(Default)]
struct Residence {
    total: usize,
    current: usize,
    longest: usize,
}

impl Residence {
    fn observe(&mut self, pair: bool) {
        if pair {
            self.total += 1;
            self.current += 1;
            self.longest = self.longest.max(self.current);
        } else {
            self.current = 0;
        }
    }
}

fn trial(start: &Run, clock: &Clock, plan: Schedule) -> Result {
    let Calibration {
        prior,
        offer,
        setting,
    } = calibrate(start, clock, plan)?;
    let mut r = start.clone();
    let Law {
        cells, rate, lag, ..
    } = r.sea.law();
    let [na, nb] = plan.count;
    let mode = if plan.matched { "matched" } else { "fixed" };
    print!("{cells},{rate},{lag},+-,{mode},{na},{nb},{prior:.16},{offer:.16},");
    if !(0. < setting && setting <= 1.) {
        print!("unavailable");
        println!("{}", ",".repeat(23));
        return Ok(());
    }
    let mut a = Events::new(r.forms().0);
    let mut e = Events::new(r.forms().1);
    let mut residence = Residence::default();
    let mut taps = 0;
    let mut structural = 0;
    let mut visible = 0;
    let begin = READ * rate / 20;
    let stride = clock.stride * rate / 20;
    for tick in begin..=64 * rate {
        if tick != begin {
            r.tick(&[])?;
        }
        let age = tick - begin;
        let round = age / stride;
        if age.is_multiple_of(stride) && round <= plan.last() {
            let pair = [
                active_pair(&r, Cell::density),
                active_pair(&r, Cell::intensity),
            ];
            let dose = if round == plan.last() { setting } else { 0.5 };
            let paid = clock.expose(&mut r, plan.open(round), dose)?;
            let count = paid
                .iter()
                .filter(|bands| bands.iter().sum::<f64>() > 0.)
                .count();
            taps += count;
            structural += count * usize::from(pair[0]);
            visible += count * usize::from(pair[1]);
        }
        let (density, light) = r.forms();
        a.add(tick, density);
        e.add(tick, light);
        residence.observe(a.fused.is_some() && density.two());
    }
    let b = r.sea.budget();
    if plan.matched && (b.stored - TARGET).abs() > 1e-12 {
        return Err("failed to replay calibrated charge");
    }
    let at = |when: Option<usize>| {
        when.map(|k| format!("{:.10}", k as f64 / rate as f64))
            .unwrap_or_default()
    };
    let audit = r.audit;
    let span = residence.longest.saturating_sub(1) as f64 / rate as f64;
    println!("ok,{setting:.16},{taps},{structural},{visible},{:.16},{:.16},{},{},{},{},{},{},{},{span:.10},{},{},{},{},{},{:.5e},{:.5e},{:.5e},64",
        b.stored,b.light,at(a.fused),at(a.divided),at(a.solo),at(a.multi),a.dim,
        residence.total,residence.longest,at(e.fused),at(e.divided),e.dim,64*rate+1-begin,audit.limited,
        audit.activity_error,audit.light_error,audit.strain_error);
    Ok(())
}

pub(in crate::lab::backaction) fn equal() -> Result {
    println!("n,rate,lag,code,mode,taps_a,taps_b,prior,offer,status,last_fraction,paid_taps,at_structural_pair,at_visible_pair,cost,light,a_one,a_two,a_solo,a_multi,a_dim,returned_ticks,longest_ticks,longest_span,e_one,e_two,e_dim,steps,limited,err_activity,err_light,err_spring,end");
    for (cells, lag) in [(160, 1), (240, 1), (240, 2), (480, 1)] {
        let l = Law {
            cells,
            radius: cells / 2,
            lag,
            rate: cells * 8 * lag,
            ..law("fast")?
        };
        let clock = Clock::new(l, Protocol::Train)?;
        let start = Prep::new(l).start("+-")?;
        for count in [[8, 0], [8, 1], [8, 2], [5, 5], [6, 6]] {
            trial(
                &start,
                &clock,
                Schedule {
                    count,
                    matched: false,
                },
            )?;
            if count[0] + count[1] == 10 {
                trial(
                    &start,
                    &clock,
                    Schedule {
                        count,
                        matched: true,
                    },
                )?;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scale_the_last_exposure_without_changing_the_start() -> Result {
        let law = Law {
            cells: 120,
            rate: 120,
            radius: 60,
            ..Law::default()
        };
        let sea = Medium::new(law, |x| {
            // A single 30-site lobe of density four has mean one.
            let d = if (16..46).contains(&((x / law.dx()).round() as usize)) {
                2.
            } else {
                0.
            };
            Cell {
                activity: [d; 2],
                light: [d; 2],
                ..Cell::default()
            }
        })?;
        let start = Run::bare(sea, READ);
        let clock = Clock::new(law, Protocol::Train)?;
        let plan = Schedule {
            count: [1, 1],
            matched: true,
        };
        let preset = calibrate(&start, &clock, plan)?;
        assert_eq!(start.sea.budget().stored, 0.);
        let mut copy = start.clone();
        clock.expose(&mut copy, plan.open(0), preset.setting)?;
        assert!((copy.sea.budget().stored - TARGET).abs() < 1e-14);
        assert_eq!(start.sea.budget().stored, 0.);
        Ok(())
    }
}
