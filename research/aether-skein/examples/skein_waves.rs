#![forbid(unsafe_code)]
//! Complete velocities for an independent replay. Prepare the same
//! mild reader in both histories. Branch only after 64 units.
mod common;
use aether_skein::{
    lab::{fibre, pair, Score},
    optical,
    press::{Response, RESPONSES},
    probe::Keep,
    Chamber, Update, B,
};
use common::{Error, Output};
use std::{
    fs::File,
    io::{BufWriter, Write},
};

const HEADER: &str = "id,n,va,vb,vc,hand,e,skin,body,ab,cb,force,limit,slip";
struct Book {
    write: BufWriter<File>,
    read: BufWriter<File>,
    cloth: BufWriter<File>,
    short: bool,
}
impl Book {
    fn frame(&mut self, id: usize, n: usize, w: &Chamber) -> Result<(), Error> {
        for (i, span) in w.sections().iter().enumerate() {
            for (j, row) in span.chunks_exact(8).enumerate() {
                let heat = row.iter().map(|c| c.heat).sum::<f64>() / 8.;
                let e = row.iter().map(|c| c.signed(w.h())).sum::<f64>() / (16. * w.h());
                let power =
                    row.iter().map(|c| c.mechanical(w.h(), 2.)).sum::<f64>() / (16. * w.h());
                let response = row.iter().map(|c| c.response).sum::<f64>() / 8.;
                writeln!(
                    self.cloth,
                    "{id},{n},{i},{j},{heat:.8},{e:.8},{power:.8},{response:.8}"
                )?;
            }
        }
        Ok(())
    }
    fn record(&mut self, id: usize, n: usize, w: &Chamber, u: Update) -> Result<(), Error> {
        let [a, b, c] = w.heads();
        let f = if id < 2 {
            &mut self.write
        } else {
            &mut self.read
        };
        let p = u.ports.paid[B];
        writeln!(f,"{id},{n},{:.13e},{:.13e},{:.13e},{:.11},{:.11},{:.11},{:.11},{:.11},{:.11},{:.11},{:.11},{:.13e}",
            a.v,b.v,c.v,b.y,b.e,b.skin,b.body,u.ports.incoming[1],u.ports.incoming[2],p.force,p.limit,p.slide)?;
        Ok(())
    }
    fn run(&mut self, id: usize, w: &mut Chamber, steps: usize) -> Result<(), Error> {
        let mut score = Score::new(w);
        self.frame(id, 0, w)?;
        for n in 1..=steps {
            let u = w.advance()?;
            score.observe(n, w, &u);
            if !self.short || n <= 256 || n % 16 == 0 {
                self.record(id, n, w, u)?;
            }
            if (id < 2 && ((n <= 2048 && n % 32 == 0) || n % 256 == 0))
                || (id >= 2 && n <= 512 && n % 8 == 0)
            {
                self.frame(id, n, w)?
            }
        }
        score.checkpoint(steps, w)?;
        Ok(())
    }
}

fn main() -> Result<(), Error> {
    let o = Output::new()?;
    let mut book = Book {
        write: o.file("release.csv", HEADER)?,
        read: o.file("answer.csv", HEADER)?,
        cloth: o.file("carpet.csv", "id,n,road,group,heat,strain,energy,response")?,
        short: o.sample,
    };
    let speed = optical()? / 8.0_f64.sqrt();
    for (i, c) in [-1, 1].into_iter().enumerate() {
        if o.sample && i == 0 {
            continue;
        }
        let mut s = pair(-1, c, 0, 0., "near")?;
        let p = Response::Mild.press();
        let m = &mut s.materials[B];
        m.mass = p.mass;
        m.faster = p.faster;
        m.weaker = p.weaker;
        m.limit = p.limit;
        let mut w = Chamber::new(s, 2, [fibre("lag")?; 2])?;
        book.run(i, &mut w, 8192)?;
        for (k, r) in RESPONSES.into_iter().enumerate() {
            let (mut read, _) = r.on(&w)?.probe(Keep::Whole, speed)?;
            book.run(2 + 2 * i + k, &mut read, 4096)?;
        }
    }
    book.write.flush()?;
    book.read.flush()?;
    book.cloth.flush()?;
    Ok(())
}
