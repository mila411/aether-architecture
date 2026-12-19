//! No worklist. Each worker owns one particle and its outgoing bond.
//! On an incoming encounter it lends its particle to its left neighbour
//! and cannot undertake anything else until that particle is returned.
use super::{Bond, Link, Meeting, Particle, Strand};
use crate::Result;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender, SyncSender};
use std::thread;
use std::time::Duration;

// Wall time is only a deadlock fuse. It never advances a particle.
const FUSE: Duration = Duration::from_secs(5);

struct Port(Sender<Particle>, Receiver<Particle>);
fn wire() -> (Port, Port) {
    let (a, rx) = mpsc::channel();
    let (b, ry) = mpsc::channel();
    (Port(a, ry), Port(b, rx))
}

impl Port {
    fn get(&self) -> Result<Option<Particle>> {
        match self.1.recv_timeout(FUSE) {
            Ok(p) => Ok(Some(p)),
            Err(RecvTimeoutError::Disconnected) => Ok(None),
            Err(RecvTimeoutError::Timeout) => Err("material rendezvous timed out"),
        }
    }
}
struct Relay {
    particle: Particle,
    bond: Bond,
    link: Link,
    prev: usize,
    left: Port,
    right: Port,
}

impl Relay {
    fn work(mut self, window: (f64, f64), tx: SyncSender<Meeting>, limit: usize) -> Result {
        let (point, length) = window;
        for _ in 0..limit {
            if self.particle.first(self.prev, self.link.edge) == self.prev {
                if self.left.0.send(self.particle).is_err() {
                    break;
                }
                let Some(p) = self.left.get()? else {
                    break;
                };
                self.particle = p;
            } else {
                let Some(mut other) = self.right.get()? else {
                    break;
                };
                let e = self
                    .link
                    .advance(&mut self.particle, &mut other, &mut self.bond)?;
                // Report before freeing either participant. Consecutive
                // meetings spanning the aperture cannot pass one another.
                if (point - e.left).rem_euclid(length) < e.length && tx.send(e).is_err() {
                    break;
                }
                if self.right.0.send(other).is_err() {
                    break;
                }
            }
        }
        Ok(())
    }
}

impl Strand {
    /// Give each particle a private worker, on small loops only. The
    /// fixed passive aperture sees the encounters that straddle it.
    /// Returning true ends the visit. Dropping the receiving port then
    /// closes the loop neighbour by neighbour. The encounter ceiling
    /// per worker is a safety bound, never the observation window.
    ///
    /// As with a serial readout the instrument must resolve crossings.
    /// This experiment assumes motion much slower than one segment per
    /// contact. The aperture is not used to compute any interaction.
    pub fn listen(
        self,
        at: f64,
        reverse: bool,
        limit: usize,
        mut read: impl FnMut(Meeting) -> Result<bool>,
    ) -> Result {
        let n = self.bonds.len();
        if n > 16 || !at.is_finite() || !(1..=100_000).contains(&limit) {
            return Err("invalid relay experiment");
        }
        let (right, mut left): (Vec<_>, Vec<_>) = (0..n).map(|_| wire()).unzip();
        left.rotate_right(1);
        let mut workers = right
            .into_iter()
            .zip(left)
            .enumerate()
            .map(|(i, (right, left))| Relay {
                particle: self.particles[i],
                bond: self.bonds[i],
                link: self.link(i),
                prev: (i + n - 1) % n,
                left,
                right,
            })
            .collect::<Vec<_>>();
        if reverse {
            workers.reverse();
        }
        let window = (at, self.length);
        drop(self);
        thread::scope(|scope| {
            let (tx, rx) = mpsc::sync_channel(2);
            let mut owners = Vec::with_capacity(n);
            for worker in workers {
                let out = tx.clone();
                let task = thread::Builder::new()
                    .spawn_scoped(scope, move || worker.work(window, out, limit))
                    .map_err(|_| "cannot start material relay")?;
                owners.push(task);
            }
            drop(tx);
            let measured = loop {
                let Ok(event) = rx.recv_timeout(FUSE) else {
                    break Err("incomplete relay observation");
                };
                match read(event) {
                    Ok(false) => {}
                    Ok(true) => break Ok(()),
                    Err(e) => break Err(e),
                }
            };
            drop(rx);
            for owner in owners {
                owner.join().map_err(|_| "material relay failed")??;
            }
            measured
        })
    }
}
