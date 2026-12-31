#![forbid(unsafe_code)]
//! Follow the first failed prediction in swap.csv. The material and
//! both doses stay fixed. No hidden classifier acts on a contact.
mod common;
use aether_kiln::{
    lab::{directions, pads, Run},
    reader::{CAP, DOSE, HIGH, READER},
    Kiln, Transport, A, B, C,
};
use common::{row, Check, Output, Table};

struct Original {
    before: Kiln,
    intact: Run,
    write: Run,
    first: Run,
}

impl Original {
    fn new(q: usize, c: i8) -> Check<Self> {
        let mut k = Kiln::new(q, [-1, c], READER, Transport::default())?;
        let write = k.wait(64)?;
        k.push(DOSE, 1)?;
        let first = k.wait(64)?;
        let before = k.clone();
        k.push(DOSE, 1)?;
        let intact = k.wait(32)?;
        Ok(Self {
            before,
            intact,
            write,
            first,
        })
    }

    fn compare(&self, q: usize, c: i8, other: &Self, table: &mut Table) -> Check {
        let mut rest = self.before.clone();
        let lost = rest.rest()?.exported;
        let state = rest.snapshot();
        let t = (20. + DOSE - state.heat()) / state.capacity;
        let mut h = pads(rest.chamber());
        for [skin, backing] in &mut h {
            *skin += 8. * t;
            *backing += 64. * t;
        }
        let mut d = directions(&rest);
        for x in d.iter_mut().flatten().flatten() {
            *x += t;
        }
        let added = -rest.prepare_heat(h, d)?.exported;
        let donor = other.before.chamber().heads()[B].skin;
        for (control, share) in [
            ("base", 0.),
            ("swap", 0.),
            ("swap", 0.25),
            ("swap", 0.5),
            ("swap", 0.75),
            ("swap", 1.),
        ] {
            if q == 32 && share != 0. && share != 1. {
                continue;
            }
            let mut after = h;
            if control == "swap" {
                after[B][0] = donor;
            }
            let delta = after[B][0] - h[B][0];
            let local = -delta * share;
            let far = -delta - local;
            after[B][1] += local;
            after[A][1] += far / 2.;
            after[C][1] += far / 2.;

            // Begin at rest in both copies. Match every directional
            // temperature. Only the centre's cold cap differs.
            let mut actual = rest.clone();
            let mut high = Kiln::new(q, [0, 0], HIGH, Transport::default())?;
            let raw = directions(&rest);
            actual.prepare_heat(after, raw.clone())?;
            high.prepare_heat(after, raw)?;
            assert_eq!(actual.chamber().sections(), high.chamber().sections());
            assert_eq!(actual.chamber().heads(), high.chamber().heads());
            assert_eq!(actual.currents(), high.currents());
            let s = actual.snapshot();
            assert!(s.motion == 0. && (s.heat() - 20. - DOSE).abs() < 1e-9);
            let work = actual.push(DOSE, 1)?.impulse;
            high.push(DOSE, 1)?;
            let result = actual.wait(32)?;
            let mut cross = 0;
            let mut at = 0;
            let mut value = 0.;
            let mut temp = 0.;
            let mut force = 0.;
            let mut last = after[B][0] / 8.;
            let free = high.advance(32 * high.rate(), |n, w, r| {
                let p = r.motion.ports.paid[B];
                let cold = p.force.abs() * (HIGH.limit / p.limit);
                if cold > CAP && cross == 0 {
                    cross = n;
                }
                if cold > value {
                    at = n;
                    value = cold;
                    temp = last;
                    force = p.force.abs();
                }
                last = w.chamber().heads()[B].skin / 8.;
            })?;
            assert!(!free.slid());
            assert_eq!(result.first.unwrap_or(0), cross);
            assert_eq!(value, free.peak);
            let err = [
                self.write.error,
                self.first.error,
                self.intact.error,
                result.error,
                free.error,
                (added - lost).abs(),
                (result.end.total() - 20. - 2. * DOSE).abs(),
                (free.end.total() - 20. - 2. * DOSE).abs(),
                (self.intact.end.total() - 20. - 2. * DOSE).abs(),
            ]
            .into_iter()
            .fold(0_f64, f64::max);
            assert!(err < 1e-9);
            let future = result
                .end
                .future
                .max(free.end.future)
                .max(self.intact.end.future);
            row!(table;q,-1,c,control,share,self.write.dry(),self.first.dry(),self.intact.first.unwrap_or(0),self.intact.dry(),
                 lost,added,delta,local,far,s.heat(),after[B][0]/8.,after[B][1]/64.,work,
                 at,temp,force,value,cross,result.first.unwrap_or(0),result.dry(),result.peak,result.end.total(),future,err);
        }
        Ok(())
    }
}

fn main() -> Check {
    let out = Output::new()?;
    let mut t=out.table("balance.csv","q,a,c,control,share,write_dry,primer_dry,intact_step,intact_dry,removed,added,delta,local,far,heat,skin,backing,work,at,temperature,force,free,cross,first,dry,peak,total,future,error")?;
    for q in [2, 4, 8, 16, 32] {
        if out.sample && q > 2 {
            break;
        }
        let x = Original::new(q, -1)?;
        let y = Original::new(q, 1)?;
        x.compare(q, -1, &y, &mut t)?;
        y.compare(q, 1, &x, &mut t)?;
    }
    t.finish()
}
