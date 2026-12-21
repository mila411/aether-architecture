//! A replayable Unix process trial. The parent owns undirected flights.
//! The only inputs to each process are its local incident quadratures.
use super::worker::{record, Worker};
use aether_vane::{service::*, *};
use std::io;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Fault {
    None,
    Exit,
    Sealed,
}
impl Fault {
    fn name(self) -> &'static str {
        match self {
            Self::None => "open",
            Self::Exit => "exit",
            Self::Sealed => "sealed",
        }
    }
}

#[derive(Default)]
struct ResultRow {
    histories: Vec<Vec<u8>>,
    charges: [[usize; 2]; 5],
    cut_worker: usize,
    cut: usize,
    dose: f64,
    waste: f64,
    stored: f64,
    sealed: f64,
    error: f64,
    frames: usize,
    client: usize,
}
impl ResultRow {
    fn emit(&self, case: Scenario, fault: Fault, differences: usize) {
        let Scenario { swap, retry, fresh } = case;
        let [[p, q], [a, b], [r, s], [u, v], [j, k]] = self.charges;
        println!("{},{retry},{fresh},{},{},{},{p},{q},{a},{b},{r},{s},{u},{v},{j},{k},{},{},{},{differences},{},{},{},{},{}",
          u8::from(swap),fault.name(),self.cut_worker,self.cut,self.client,self.frames,self.histories.len(),self.dose,self.waste,self.stored,self.sealed,self.error);
    }
}
#[derive(Clone, Copy)]
struct Scenario {
    swap: bool,
    retry: f64,
    fresh: f64,
}

fn energy_left(w: &[Worker; 3], links: &Links) -> f64 {
    links.energy()
        + w.iter()
            .filter(|c| c.active)
            .map(|c| c.body.energy())
            .sum::<f64>()
}

fn trial(
    native: bool,
    case: Scenario,
    fault: Fault,
    target: usize,
    cut: usize,
) -> io::Result<ResultRow> {
    let mut w = [
        Worker::new(native)?,
        Worker::new(native)?,
        Worker::new(native)?,
    ];
    let mut links = Links::new([2; 3]);
    let mut row = ResultRow::default();
    let supply = Supply {
        amplitude: 1.,
        lag: 2,
        offer: 3.575,
    };
    let begin = supply.start();
    for n in 0..begin + 5 * WINDOW {
        let mut x = supply.preparation(n);
        if n == begin {
            x = supply.request();
        }
        if n == begin + WINDOW {
            x[0] = H * case.retry;
        }
        if n == begin + 2 * WINDOW {
            x[0] = H * case.fresh;
        }
        if case.swap {
            x.swap(1, 2);
        }
        let old = energy_left(&w, &links);
        row.dose += energy(x);
        let input = links.arrivals(x);
        let mut out = [QUIET; 3];
        let mut waste = 0.;
        let mut stopped = 0.;
        let epoch = if n < begin {
            0
        } else {
            1 + ((n - begin) / WINDOW).min(3)
        };
        let mut history = Vec::new();
        for i in 0..3 {
            let separated = i == target && n >= cut && fault != Fault::None;
            if separated && fault == Fault::Exit && n == cut {
                stopped += w[i].body.energy();
                w[i].finish()?;
            }
            // At the cut the wave is already at the port. A live worker
            // consumes that final delivery. A stopped one never receives it.
            // Both terminations absorb all subsequent arrivals.
            let offered = local(input[i], i);
            let now = if separated && (n > cut || !w[i].active) {
                stopped += energy(offered);
                QUIET
            } else {
                offered
            };
            if !w[i].active {
                continue;
            }
            let (y, action) = w[i].contact(now)?;
            row.frames += 1;
            if i != target {
                history.extend(record(&w[i].body, now, y));
            }
            if i == 0 && action {
                row.client += 1;
            }
            if i != 0 && action {
                row.charges[epoch][i - 1] += 1;
                if epoch == 1 && row.cut_worker == 0 {
                    row.cut_worker = i;
                    row.cut = n;
                }
            }
            if separated {
                stopped += y.exported();
            } else {
                waste += y.heat;
                out[i] = local(y.light, i);
            }
        }
        if target != 0 {
            row.histories.push(history);
        }
        waste += energy(links.advance(out)) + stopped;
        row.waste += waste;
        row.sealed += stopped;
        row.stored = energy_left(&w, &links);
        row.error = row.error.max((old + energy(x) - waste - row.stored).abs());
    }
    for c in &mut w {
        c.finish()?;
    }
    if target != 0 {
        row.cut_worker = target;
        row.cut = cut;
    }
    Ok(row)
}

pub fn processes(native: bool) -> io::Result<()> {
    println!("swap,retry,fresh,termination,worker,cut,prep_b,prep_c,initial_b,initial_c,retry_b,retry_c,fresh_b,fresh_c,late_b,late_c,client,frames,comparisons,unequal,dose,spent,stored,termination_loss,error");
    for swap in [false, true] {
        for (retry, fresh) in [
            (0., 0.),
            (0., 3.575),
            (0., 4.),
            (0., 6.),
            (4., 6.),
            (3.575, 4.),
            (4., 3.575),
            (3.575, 3.575),
            (3.5, 4.),
            (3.6, 4.),
            (4., 4.),
            (6., 6.),
        ] {
            let case = Scenario { swap, retry, fresh };
            let normal = trial(native, case, Fault::None, 0, usize::MAX)?;
            assert_eq!(normal.charges[0], [0, 0]);
            assert_eq!(normal.charges[1].iter().sum::<usize>(), 1);
            let t = normal.cut_worker;
            let n = normal.cut;
            let a = trial(native, case, Fault::Exit, t, n)?;
            let b = trial(native, case, Fault::Sealed, t, n)?;
            assert_eq!(a.histories.len(), b.histories.len());
            let unequal = a
                .histories
                .iter()
                .zip(&b.histories)
                .filter(|(x, y)| x != y)
                .count();
            assert_eq!(unequal, 0);
            assert_eq!(a.charges[1], [0, 0]);
            assert_eq!(b.charges[1], normal.charges[1]);
            normal.emit(case, Fault::None, 0);
            a.emit(case, Fault::Exit, unequal);
            b.emit(case, Fault::Sealed, unequal);
        }
    }
    Ok(())
}
