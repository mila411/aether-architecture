//! A continuous-rate control for Weft. Keep its four signed velocities,
//! triple reaction and equal access to both neighbours. Remove the
//! integer remainder, global departure and universal collision step.
//! This diffusion experiment has no finite optical speed.
use crate::Result;
type Site = [f64; 4];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Transport {
    Linear,
    Pairs,
}

#[derive(Clone, Debug)]
pub struct Fluid {
    sites: Vec<Site>,
    transport: Transport,
    reaction: f64,
}

#[derive(Debug, Clone, Copy)]
pub struct Snapshot {
    pub count: f64,
    pub energy2: f64,
    pub momentum: f64,
    pub height: f64,
    pub entropy_cost: f64,
}

fn light([x, y, z, w]: Site) -> f64 {
    x - y + 2. * (z - w)
}

impl Fluid {
    pub fn prepare(word: &str, transport: Transport, reaction: f64) -> Result<Self> {
        if !(3..=16).contains(&word.len()) || !(0.0..=1.).contains(&reaction) {
            return Err("invalid preparation");
        }
        let sites = word
            .bytes()
            .map(|x| match x {
                b'a' => Ok([2., 0., 0., 1.]),
                b'b' => Ok([0., 2., 1., 0.]),
                _ => Err("use opposite triples a and b"),
            })
            .collect::<Result<_>>()?;
        Ok(Self {
            sites,
            transport,
            reaction,
        })
    }
    pub fn light(&self) -> Vec<f64> {
        self.sites.iter().map(|&s| light(s)).collect()
    }
    pub fn sites(&self) -> &[Site] {
        &self.sites
    }

    fn rate(&self, sites: &[Site], out: &mut [Site]) {
        let n = sites.len();
        let flux = |x: f64| match self.transport {
            Transport::Linear => x,
            Transport::Pairs => x * x,
        };
        for (i, v) in out.iter_mut().enumerate() {
            let [x, y, z, w] = sites[i];
            let r = self.reaction * (x * x * w - y * y * z);
            let local = [-2. * r, 2. * r, r, -r];
            let l = sites[(i + n - 1) % n];
            let h = sites[(i + 1) % n];
            for j in 0..4 {
                v[j] = local[j] + 0.5 * (flux(l[j]) + flux(h[j]) - 2. * flux(sites[i][j]));
            }
        }
    }

    pub fn snapshot(&self) -> Snapshot {
        let mut s = Snapshot {
            count: 0.,
            energy2: 0.,
            momentum: 0.,
            height: 0.,
            entropy_cost: 0.,
        };
        for &cell in &self.sites {
            let [x, y, z, w] = cell;
            s.count += x + y + z + w;
            s.energy2 += x + y + 4. * (z + w);
            s.momentum += light(cell);
            s.height = s.height.max(light(cell).abs());
            for v in cell {
                if v > 0. {
                    s.entropy_cost += v * (v.ln() - 1.)
                }
            }
        }
        s
    }

    /// Fixed integration steps only affect accuracy. A sampled state is
    /// never a trigger. Reject negative densities rather than clip them.
    pub fn evolve(
        &mut self,
        step: f64,
        steps: usize,
        mut record: impl FnMut(usize, &Self),
    ) -> Result<()> {
        if !(0.0..=0.025).contains(&step) || step == 0. || steps > 65536 {
            return Err("invalid integration range");
        }
        let temp = vec![[0.; 4]; self.sites.len()];
        let [mut a, mut b, mut c, mut d, mut trial] = std::array::from_fn(|_| temp.clone());
        let shift = |out: &mut [Site], base: &[Site], k: &[Site], s: f64| {
            for (i, cell) in out.iter_mut().enumerate() {
                *cell = std::array::from_fn(|j| base[i][j] + s * k[i][j]);
            }
        };
        record(0, self);
        for i in 1..=steps {
            let y = &self.sites;
            self.rate(y, &mut a);
            shift(&mut trial, y, &a, step / 2.);
            self.rate(&trial, &mut b);
            shift(&mut trial, y, &b, step / 2.);
            self.rate(&trial, &mut c);
            shift(&mut trial, y, &c, step);
            self.rate(&trial, &mut d);
            for (p, out) in trial.iter_mut().enumerate() {
                for (j, v) in out.iter_mut().enumerate() {
                    *v = y[p][j] + step * (a[p][j] + 2. * b[p][j] + 2. * c[p][j] + d[p][j]) / 6.;
                    if !v.is_finite() || *v < 0. {
                        return Err("unresolved density");
                    }
                }
            }
            std::mem::swap(&mut self.sites, &mut trial);
            record(i, self);
        }
        Ok(())
    }
}
