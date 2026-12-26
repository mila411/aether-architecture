//! Only local marks cross the process boundary. The launch dates in
//! the laboratory are used to expose those marks and are discarded.
use crate::{Result, Run};

#[derive(Debug, Clone, Copy)]
pub struct Local {
    pub stroke: Option<f64>,
    pub closure: Option<f64>,
    pub travel: Option<f64>,
    pub energy: Option<f64>,
    pub echo: Option<f64>,
    pub witness: Option<f64>,
    pub pitch: usize,
}

pub const ADAPTERS: &[&str] = &["raw", "closure", "proof", "return"];

fn order(marks: &[(Option<f64>, char)]) -> Result<String> {
    let mut v = marks
        .iter()
        .filter_map(|(x, c)| Some(((*x)?, *c)))
        .collect::<Vec<_>>();
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    if v.iter().any(|p| !p.0.is_finite()) || v.windows(2).any(|w| w[1].0 - w[0].0 <= 1e-9) {
        return Err("unresolved local ordering");
    }
    Ok(v.into_iter().map(|p| p.1).collect())
}
impl Local {
    pub fn word(self) -> Result<String> {
        order(&[
            (self.stroke, 'S'),
            (self.closure, 'R'),
            (Some(self.pitch as f64), 'T'),
            (self.witness, 'W'),
        ])
    }
    /// Compare four separate policies with the same drive. The last
    /// two distinguish paid displacement from paid spring work.
    pub fn wire(self, kind: &str) -> Result<String> {
        let tick = (Some(self.pitch as f64), 'T');
        match kind {
            "raw" => order(&[(self.stroke, 'W'), (self.closure, 'W'), tick]),
            "closure" => order(&[(self.closure, 'W'), tick]),
            "proof" => order(&[(self.travel, 'W'), tick]),
            "return" => order(&[(self.witness, 'W'), tick]),
            _ => Err("expected raw, closure, proof or return"),
        }
    }
}

impl Run {
    pub fn local(&self, i: usize, tick: usize) -> Result<Local> {
        self.pitch(i, tick).ok_or("missing local pitch")?;
        let p = self.catches[i];
        let y = |t: Option<f64>| t.and_then(|t| self.at(i, t)).map(|s| s.dials.here);
        let witness = p.witness(*self.log[i].last().ok_or("empty strip")?);
        Ok(Local {
            stroke: y(p.own),
            closure: y(p.closed),
            travel: y(p.remote),
            energy: y(p.energy),
            echo: y(p.echo),
            witness: y(witness),
            pitch: tick,
        })
    }
}
