//! Can the medium choose the number and location of its own cores?
//! A second experiment turns the perturbation off while preserving
//! unequal integration schedules. This exposes numerical nucleation.
use aether_sea::{
    prepare,
    tide::{self, Plan},
    Sea,
};
use std::{env, error::Error};

#[derive(Clone, Copy)]
struct Trial {
    name: &'static str,
    n: usize,
    seed: u64,
    epsilon: f64,
    ticks: usize,
    strips: usize,
    variable: bool,
    flight: bool,
}
impl Trial {
    fn measure(self, t: usize, w: &Sea, initial: f64, heat: f64) {
        let n = self.n;
        let patches = w.patches();
        let area = patches.iter().map(|p| p.area).sum::<f64>();
        let mut max = 0f64;
        let mut light = 0.;
        let mut variation = [0.; 2];
        for (i, c) in w.samples().iter().enumerate() {
            let x = i % n;
            let y = i / n;
            max = max.max(c.hollow());
            for (k, (a, b)) in [((x + 1) % n, y), (x, (y + 1) % n)].into_iter().enumerate() {
                let near = w.at(a, b).unwrap();
                variation[k] += (near.hollow() - c.hollow()).powi(2);
                light += 0.5 * w.law().light.powi(2) * (near.n[3] - c.n[3]).powi(2);
            }
        }
        let [x, y] = variation.map(f64::sqrt);
        let budget = w.budget();
        let error = (budget.energy + heat - initial) / initial;
        println!("{},{n},{},{},{},{},{},{t},{},{area:.8e},{max:.8e},{x:.8e},{y:.8e},{:.8e},{:.8e},{light:.8e},{error:.8e}",
        self.name,self.seed,self.epsilon,self.ticks,self.strips,self.variable,patches.len(),budget.spin,budget.wave);
    }

    fn run(self) -> Result<(), Box<dyn Error>> {
        let mut w = prepare::mist(self.n, prepare::luminous(), 0.50, self.epsilon, self.seed)?;
        let initial = w.budget().energy;
        self.measure(0, &w, initial, 0.);
        let step = 1. / self.ticks as f64;
        let mut prev = 0;
        let mut heat = 0.;
        for t in [20, 40, 50, 60, 70, 80] {
            if self.strips == 0 {
                heat += w.advance((t - prev) * self.ticks, step)?;
                self.measure(t, &w, initial, heat);
                prev = t;
            } else {
                // Independent horizons from the identical state. No
                // intermediate stop or global synchronization at t=20 etc.
                let p = Plan {
                    variable: self.variable,
                    flight: self.flight,
                    ..Plan::new(self.strips, t as f64, step)
                };
                let d = tide::distributed(&w, p, &env::current_exe()?)?;
                self.measure(t, &d.sea, initial, d.logs.iter().map(|l| l.heat).sum());
            }
        }
        Ok(())
    }
}

pub fn compare() -> Result<(), Box<dyn Error>> {
    println!("case,n,seed,epsilon,ticks,strips,variable,t,cores,area,max_depletion,grad_x,grad_y,spin,wave,light_gradient,error");
    let base = Trial {
        name: "mist",
        n: 50,
        seed: 101,
        epsilon: 0.003,
        ticks: 10,
        strips: 0,
        variable: false,
        flight: false,
    };
    let quiet = Trial {
        name: "uniform",
        epsilon: 0.,
        ..base
    };
    let strips = Trial {
        name: "uniform_async",
        strips: 3,
        variable: true,
        ..quiet
    };
    for t in [
        Trial {
            n: 25,
            ticks: 5,
            ..base
        },
        base,
        Trial {
            n: 75,
            ticks: 15,
            ..base
        },
        Trial { seed: 305, ..base },
        quiet,
        Trial {
            name: "mist_async",
            strips: 3,
            variable: true,
            ..base
        },
        Trial {
            name: "uniform_equal",
            strips: 3,
            ..quiet
        },
        strips,
        Trial {
            ticks: 20,
            ..strips
        },
        Trial {
            ticks: 40,
            ..strips
        },
        Trial {
            name: "uniform_flight",
            flight: true,
            ..strips
        },
        Trial {
            name: "uniform_flight",
            ticks: 20,
            flight: true,
            ..strips
        },
        Trial {
            name: "mist_flight",
            strips: 3,
            variable: true,
            flight: true,
            ..base
        },
    ] {
        t.run()?;
    }
    Ok(())
}
