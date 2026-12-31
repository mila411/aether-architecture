#![forbid(unsafe_code)]
//! Erase the entire centre, including heat currents for a specified
//! distance down each arm. How early could a strictly local read differ?
mod common;
use aether_kiln::{
    lab::{directions, pads, Run},
    reader::{DOSE, READER},
    Kiln, Transport, B,
};
use common::{row, Check, Output, Table};

struct Trial {
    w: Kiln,
    extracted: f64,
    replacement: f64,
    boundary: [f64; 2],
}
impl Trial {
    fn new(source: &Kiln, count: usize, orientation: i8) -> Check<Self> {
        let mut w = source.clone();
        let extracted = w.rest()?.exported;
        let replacement = -w.level(20., orientation.into())?.exported;
        // Mix the two directions in each erased section without moving
        // heat to another section. Round-trip the two populations once,
        // then assign the scalar field directly to ensure exact equality.
        let mut f = directions(&w);
        for line in &mut f {
            let from = line.len() - count;
            line[from..].fill([20. / 222.; 2]);
        }
        w.prepare_heat(pads(w.chamber()), f)?;
        w.level(20., 1.)?;
        let boundary = w.currents().map(|line| {
            let from = line.len() - count;
            if from == 0 {
                0.
            } else {
                line[from - 1]
            }
        });
        let s = w.snapshot();
        assert_eq!(s.motion, 0.);
        assert_eq!(s.span, 0.);
        assert!((s.heat() - 20.).abs() < 1e-11);
        Ok(Self {
            w,
            extracted,
            replacement,
            boundary,
        })
    }
}

fn read(w: &mut Kiln, duration: usize) -> Check<Run> {
    w.push(DOSE, 1)?;
    Ok(w.wait(duration)?)
}

fn run(table: &mut Table, sources: &[Kiln; 2], count: usize, sign: i8) -> Check {
    let x = Trial::new(&sources[0], count, sign)?;
    let y = Trial::new(&sources[1], count, sign)?;
    let rate = x.w.rate();
    let full = count == x.w.currents()[0].len();
    let horizon = if full { 0 } else { count + 1 };
    let boundary = x.boundary.iter().sum::<f64>() - y.boundary.iter().sum::<f64>();
    let h = x.w.h();
    let rho = 1. / (1. + h);
    let predicted = h * rho / 16. * (0.25 * (1. + rho)).powi(count as i32) * boundary;
    let mut dark = [x.w.clone(), y.w.clone()];
    assert_eq!(dark[0].chamber().heads(), dark[1].chamber().heads());
    assert_eq!(dark[0].chamber().sections(), dark[1].chamber().sections());
    assert_eq!(dark[0].same_state(&dark[1]), full);
    let (mut first, mut sensitive) = (0, 0);
    let (mut edge, mut at_two, mut at_eight) = (0., 0., 0.);
    let mut err = 0_f64;
    for n in 1..=8 * rate {
        for k in &mut dark {
            k.step()?;
        }
        let [a, b] = dark.each_ref().map(|k| k.chamber().heads()[B].skin / 8.);
        let t = a - b;
        if n < horizon || full {
            assert_eq!(t, 0.);
        }
        if n == horizon {
            edge = t;
        }
        if n == 2 * rate {
            at_two = t;
        }
        if n == 8 * rate {
            at_eight = t;
        }
        if first == 0 && t != 0. {
            first = n;
        }
        if sensitive == 0 && t.abs() > 1e-6 {
            sensitive = n;
        }
    }
    for k in &dark {
        let s = k.snapshot();
        assert_eq!(s.motion, 0.);
        err = err.max((s.heat() - 20.).abs());
    }
    let mut primed = [x.w, y.w];
    let mut early = [0.; 2];
    let mut late = [0.; 2];
    let mut dry = [0.; 2];
    let mut tick = [0; 2];
    let mut future = 0_f64;
    for i in 0..2 {
        let waited = read(&mut dark[i], 32)?;
        let first_read = read(&mut primed[i], 8)?;
        let second = read(&mut primed[i], 32)?;
        late[i] = waited.dry();
        early[i] = first_read.dry();
        dry[i] = second.dry();
        tick[i] = second.first.unwrap_or(0);
        future = future.max(waited.end.future).max(second.end.future);
        err = err
            .max(first_read.error)
            .max(second.error)
            .max(waited.error);
    }
    if full {
        assert!(primed[0].same_state(&primed[1]) && dark[0].same_state(&dark[1]));
    }
    row!(table;rate/64,count,2.*h*count as f64,sign,x.extracted,y.extracted,x.replacement,y.replacement,
        x.boundary[0],x.boundary[1],y.boundary[0],y.boundary[1],horizon,predicted,edge,first,sensitive,
        at_two,at_eight,early[0],early[1],late[0],late[1],dry[0],dry[1],tick[0],tick[1],future,err);
    Ok(())
}
fn main() -> Check {
    let out = Output::new()?;
    let mut t=out.table("front.csv","q,cells,width,sign,export_a,export_o,added_a,added_o,aa,ac,oa,oc,cone,predicted,edge,first,sensitive,gap2,gap8,early_a,early_o,late_a,late_o,dry_a,dry_o,tick_a,tick_o,future,error")?;
    for q in [2, 4, 8] {
        if out.sample && q > 2 {
            break;
        }
        let spawn = |c| -> Check<Kiln> {
            let mut k = Kiln::new(q, [-1, c], READER, Transport::default())?;
            k.wait(64)?;
            Ok(k)
        };
        let sources = [spawn(-1)?, spawn(1)?];
        for width in [0, 8, 16, 32, 64, 96, 128, 160, 191, 192] {
            if out.sample && !matches!(width, 0 | 64 | 192) {
                continue;
            }
            let count = width * q / 2;
            run(&mut t, &sources, count, 1)?;
            if matches!(width, 0 | 64 | 128) {
                run(&mut t, &sources, count, -1)?;
            }
        }
    }
    t.finish()
}
