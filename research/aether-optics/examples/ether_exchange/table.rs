//! The public sheets only contain local samples. Keys, sampling rates,
//! interventions and other simulation facts are on a separate lab sheet.
use super::medium::FAR;
use super::trace::{self, Trace};
use super::world::Pair;
use super::world::{Audit, Lamp, Past};
use super::Result;

pub struct Table {
    mode: String,
    pub distance: f64,
    pub old: f64,
    pub imbalance: f64,
}
const LAB: &str = concat!(
    "case,index,dim,n,width,ticks,b,g,distance,old,imbalance,",
    "a_turn,a_width,a_alarm,a_skew,b_turn,b_width,b_alarm,b_skew,",
    "dark,pre_tip,old_light_t1,old_light_open,open_a,open_b,spin_min,max_move,",
    "work,spin_cost,energy_error,spin_error,edit_energy"
);

pub fn samples(trace: Trace) -> String {
    trace
        .iter()
        .map(|v| format!("{v:.14e}"))
        .collect::<Vec<_>>()
        .join(",")
}

impl Table {
    pub fn new(mode: &str) -> Result<Self> {
        let table = Self {
            mode: mode.into(),
            distance: FAR,
            old: 0.,
            imbalance: 0.,
        };
        let h = ["a", "b"]
            .into_iter()
            .flat_map(|arm| (1..=trace::LEN).map(move |i| format!("{arm}{i}")))
            .collect::<Vec<_>>()
            .join(",");
        match mode {
            "a" | "b" => println!("{}", trace::single_header()),
            "both" => println!("{h},{LAB}"),
            "lab" => println!("{LAB}"),
            _ => return Err("expected a, b, lab or both"),
        }
        Ok(table)
    }
    pub fn run(&self, p: &Past, name: &str, i: usize, lamps: [Lamp; 2]) -> Result {
        let (pair, audit) = p.go(lamps)?;
        if self.imbalance == 0. && (audit.dark != 0. || audit.pre_tilt != 0.) {
            return Err("the old light reached a reading point");
        }
        self.write(p, name, i, lamps, pair, audit);
        Ok(())
    }
    fn write(&self, p: &Past, name: &str, i: usize, lamps: [Lamp; 2], pair: Pair, a: Audit) {
        let m = p.mesh;
        let [l, r] = lamps;
        let lab = format!(
            concat!(
                "{},{},{},{},{},{},{},{},{},{},{},",
                "{},{},{},{},{},{},{},{},",
                "{:.12e},{:.12e},{:.12e},{:.12e},{},{},{:.12e},{:.12e},",
                "{:.12e},{:.12e},{:.12e},{:.12e},{:.12e}"
            ),
            name,
            i,
            if m.cube { 3 } else { 2 },
            m.n,
            m.width,
            m.ticks,
            m.law.bond_speed,
            m.law.coupling,
            self.distance,
            self.old,
            self.imbalance,
            l.angle,
            l.width,
            l.alarm,
            l.skew,
            r.angle,
            r.width,
            r.alarm,
            r.skew,
            a.dark,
            a.pre_tilt,
            a.old_peak,
            a.old_light,
            a.opened[0],
            a.opened[1],
            a.min_spin,
            a.max_move,
            a.release_work,
            a.spin_cost,
            a.energy_drift,
            a.spin_drift,
            a.edit_energy
        );
        match self.mode.as_str() {
            "a" => println!("{}", samples(pair[0])),
            "b" => println!("{}", samples(pair[1])),
            "lab" => println!("{lab}"),
            _ => println!("{},{},{lab}", samples(pair[0]), samples(pair[1])),
        }
    }
}
