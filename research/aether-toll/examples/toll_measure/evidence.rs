use super::{number, save, Path, Result, GRIDS};
use aether_toll::{
    contact::{Material, Motion},
    lab::Account,
    observer::*,
};
use std::fmt::Write;

fn transcript(tape: &[Light], scale: f64) -> Result<String> {
    let mut eye = Eye::default();
    let mut s = String::new();
    for item in tape {
        if let Some(w) = eye.read(item.quantize(scale))? {
            s.push_str(w);
        }
    }
    if s.is_empty() {
        s.push('-');
    }
    Ok(s)
}

fn gather_arms(dir: &Path) -> Result<()> {
    let mut arms=String::from("n,history,source,hit,seat,peak,die,heat,side_out,back,spread,before,queues,blows,useful,first_difference,after_difference,word,residual\n");
    let mut precision = String::from("n,history,scale,word,first,last\n");
    for n in GRIDS {
        let (_, reference) = Scene::new(n, Preparation::Together).expose()?;
        for history in Preparation::ALL {
            let scene = Scene::new(n, history);
            let (v, light) = scene.expose()?;
            let b = &v.log.book;
            let mut changes = light
                .iter()
                .zip(&reference)
                .enumerate()
                .filter(|(_, (x, y))| !x.same(**y))
                .map(|(i, _)| i);
            let first = changes.next();
            let after = changes.next_back().or(first).map(|j| j + 1);
            let idx = |x: Option<usize>| x.map_or("-".into(), |x| x.to_string());
            writeln!(arms,"{n},{},{:.12},{},{},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{},{},{},{},{},{:.5e}",
            history.name(),v.source,number(v.log.strikes.first().map(|e|e.time)),number(v.log.seats.first().map(|e|e.time)),b.peak,b.die,b.seat+b.drag,b.side_out,
            v.returned,b.spread,Material::default().energy(v.rest),v.in_flight,v.log.strikes.len(),scene.useful(&v),idx(first),idx(after),transcript(&light,0.)?,v.residual())?;
            for scale in [0., 4., 8., 16., 32., 64., 128., 256., 1024.] {
                let word = transcript(&light, scale)?;
                let mut diff = light
                    .iter()
                    .zip(&reference)
                    .enumerate()
                    .filter(|(_, (x, y))| x.quantize(scale) != y.quantize(scale))
                    .map(|(i, _)| i);
                let first = diff.next();
                let last = diff.next_back().or(first);
                writeln!(
                    precision,
                    "{n},{},{scale},{word},{},{}",
                    history.name(),
                    idx(first),
                    idx(last)
                )?;
            }
        }
    }
    save(dir, "observer", arms)?;
    save(dir, "precision", precision)
}

fn windows(dir: &Path) -> Result<()> {
    let n = 2048;
    let mut table =
        String::from("flight,start,rows,unequal,difference,together,opposed,seat,first,after\n");
    let mut trace = String::from("t,sent,together,opposed,low,high,change\n");
    for length in [0.25, 0.5, 0.75, 1., 1.25, 1.5] {
        let record = |p| {
            Scene {
                length,
                ..Scene::new(n, p)
            }
            .expose()
        };
        let (hit, a) = record(Preparation::Together)?;
        let (_, b) = record(Preparation::Opposed)?;
        assert!(a.iter().zip(&b).all(|(u, v)| u.sent == v.sent));
        let first = a.iter().zip(&b).position(|(x, y)| !x.same(*y)).unwrap();
        let after = 1 + a.iter().zip(&b).rposition(|(x, y)| !x.same(*y)).unwrap();
        let mut starts = (0..=72).map(|i| i * n / 16).collect::<Vec<_>>();
        starts.extend([first, after - 1, after, after + 1]);
        starts.sort_unstable();
        starts.dedup();
        for j in starts {
            let pairs = a[j..].iter().zip(&b[j..]);
            let unequal = pairs.clone().filter(|(x, y)| !x.same(**y)).count();
            let diff = pairs.map(|(u, v)| (u.back - v.back).powi(2)).sum::<f64>() / n as f64;
            writeln!(
                table,
                "{length},{:.12},{},{unequal},{diff:.12},{},{},{:.12},{:.12},{:.12}",
                j as f64 / n as f64,
                a.len() - j,
                transcript(&a[j..], 0.)?,
                transcript(&b[j..], 0.)?,
                hit.log.seats[0].time,
                first as f64 / n as f64,
                after as f64 / n as f64
            )?;
        }
        if length == 1.25 {
            for i in (0..7 * n).step_by(16) {
                let low = a[i..i + 16]
                    .iter()
                    .map(|s| s.back)
                    .fold(f64::INFINITY, f64::min);
                let high = a[i..i + 16]
                    .iter()
                    .map(|s| s.back)
                    .fold(f64::NEG_INFINITY, f64::max);
                let change = a[i..i + 16]
                    .iter()
                    .zip(&b[i..i + 16])
                    .filter(|(x, y)| !x.same(**y))
                    .count();
                writeln!(
                    trace,
                    "{:.8},{},{:.9},{:.9},{low:.9},{high:.9},{change}",
                    i as f64 / n as f64,
                    a[i].sent,
                    a[i].back,
                    b[i].back
                )?;
            }
        }
    }
    save(dir, "windows", table)?;
    save(dir, "light", trace)
}

fn inquire(dir: &Path) -> Result<()> {
    let mut table = String::from("n,probe,cost,extra,hit,peak,unequal,energy,rest\n");
    for n in [256, 2048] {
        for i in -32..=64 {
            let probe = i as f64 / 64.;
            let mut tape = vec![];
            let mut past = vec![];
            for prep in [
                Preparation::Together,
                Preparation::Opposed,
                Preparation::Fresh,
            ] {
                let (v, light) = Scene {
                    probe,
                    ..Scene::new(n, prep)
                }
                .expose()?;
                assert!(v.rest == Motion::default() && v.in_flight == 0.);
                tape.push(light);
                past.push(v);
            }
            let new = &past[2];
            let unequal = (4 * n..tape[0].len())
                .filter(|&j| !tape[0][j].same(tape[1][j]) || !tape[0][j].same(tape[2][j]))
                .count();
            let extra = new.log.strikes.len();
            assert_eq!(past[0].log.strikes.len(), extra + 1);
            assert_eq!(past[1].log.strikes.len(), extra);
            writeln!(
                table,
                "{n},{probe},{:.12},{extra},{},{:.12},{unequal},{:.12},{:.12}",
                new.source,
                number(new.log.strikes.first().map(|x| x.time)),
                new.log.book.peak,
                new.log.book.die,
                new.log.live()
            )?;
        }
    }
    save(dir, "inquiry", table)
}

fn alias(dir: &Path) -> Result<()> {
    let law = Material {
        mass: 1. / 64.,
        throw: 1. / 128.,
        side: 0.,
        ..Material::default()
    };
    let c = law.contact()?;
    let mut table=String::from("n,initial_speed,initial_energy,hit,rest,die,seat,spread,returned,first,unequal,distance,residual\n");
    for n in [64, 128, 256, 512, 1024, 2048, 4096] {
        let h = 1. / n as f64;
        let mut baseline = Vec::new();
        for v in [4., -4.] {
            let mut state = Motion { x: 1. / 256., v };
            let initial = law.energy(state);
            let mut book = Account::default();
            let mut field = vec![];
            let mut hit = None;
            let mut seat = None;
            for i in 0..n / 64 {
                let s = c.advance(state, [-8., 0.], h)?;
                book.see(h, [-8., 0.], s);
                if let Some(e) = s.die {
                    hit = Some(i as f64 * h + e.offset);
                }
                if let Some(e) = s.seat {
                    seat = Some(i as f64 * h + e.offset);
                }
                state = s.after;
                field.push(s.out[0]);
            }
            assert_eq!(state, Motion::default());
            if baseline.is_empty() {
                baseline = field.clone();
            }
            let pairs = field.iter().zip(&baseline);
            let unequal = pairs.clone().filter(|(a, b)| a != b).count();
            let diff = pairs.map(|(a, b)| (a - b).powi(2)).sum::<f64>() * h;
            writeln!(table,"{n},{v},{initial:.12},{},{},{:.12},{:.12},{:.12},{:.12},{:.12},{unequal},{diff:.12},{:.6e}",
                number(hit),number(seat),book.die,book.seat,book.spread,book.out,field[0],book.residual(0.)+initial)?;
        }
    }
    save(dir, "alias", table)
}

pub fn gather(dir: &Path) -> Result<()> {
    gather_arms(dir)?;
    windows(dir)?;
    inquire(dir)?;
    alias(dir)
}
