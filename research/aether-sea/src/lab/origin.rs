//! Laboratory only. Handles, stopping cuts, seeds and graph distances are
//! used here. None is a field of an optical reading.
use crate::Check;
use aether_sea::origin::{Cloud, Contact, Device, Rule};
use aether_sea::Result;

mod causal;
mod cover;
mod growth;
pub(super) mod optical;
mod report;
mod service;
mod sounding;

const N: usize = 24;
const UNITS: u16 = 5;
const RECALL: f64 = 0.45;
const SEED: u64 = 1;
const NATURAL: [Device; 2] = [Device::Natural; 2];

fn num<T: ToString>(value: Option<T>) -> String {
    value.map(|x| x.to_string()).unwrap_or_default()
}

#[derive(Clone)]
struct Trial {
    cloud: Cloud,
    seed: u64,
    recall: f64,
}

impl Trial {
    fn new(n: usize, units: u16, rule: Rule, recall: f64, seed: u64) -> Result<Self> {
        Ok(Self {
            cloud: Cloud::new(n, units, rule)?,
            seed,
            recall,
        })
    }

    fn next(&mut self, devices: impl Fn(usize) -> Device) -> Result<([usize; 2], Option<Contact>)> {
        let pair = self.cloud.offer(&mut self.seed, self.recall)?;
        let contact = self.cloud.meet(pair, pair.map(devices))?;
        Ok((pair, contact))
    }
}

fn run_in(n: usize, units: u16) -> usize {
    n * usize::from(units) * 80
}

// Let the same contacts prepare a dark specimen and an illuminated twin.
// Order the instruments by actual emission, with the proposer first on ties.
fn specimen(seed: u64) -> Result<(Trial, Vec<usize>)> {
    prepare(UNITS, seed)
}

fn prepare(units: u16, seed: u64) -> Result<(Trial, Vec<usize>)> {
    let mut t = Trial::new(N, units, Rule::Bind, RECALL, seed)?;
    let mut twin = t.cloud.clone();
    let mut order = Vec::new();
    let mut seen = [false; N];
    for _ in 0..run_in(N, units) {
        let (pair, hit) = t.next(|_| Device::Dark)?;
        if hit.is_some() {
            let e = twin
                .meet(pair, NATURAL)?
                .ok_or("inconsistent preparations")?;
            for (id, flash) in pair.into_iter().zip(e.flashes) {
                if flash.is_some() && !seen[id] {
                    seen[id] = true;
                    order.push(id);
                }
            }
        }
    }
    Ok((t, order))
}

pub fn run(args: &[String]) -> Check {
    let words = args.iter().map(String::as_str).collect::<Vec<_>>();
    match words.as_slice() {
        [] | ["birth"] => growth::birth()?,
        ["scale"] => growth::scale()?,
        ["leak"] => sounding::leak()?,
        ["bonds"] => growth::bonds()?,
        ["causal"] => causal::compare()?,
        ["release"] => causal::release()?,
        ["cover"] => cover::compare()?,
        ["twins"] => cover::twins()?,
        ["radar"] => sounding::radar()?,
        ["clocks"] => sounding::clocks()?,
        ["voices"] => sounding::voices()?,
        ["sky"] => sounding::sky()?,
        ["service"] => service::run(false)?,
        ["silence"] => service::run(true)?,
        ["report", rest @ ..] if rest.len() <= 1 => {
            report::compile(rest.first().copied().unwrap_or("docs"))?
        }
        ["figure", rest @ ..] if rest.len() <= 1 => {
            report::figure(rest.first().copied().unwrap_or("docs"))?
        }
        ["beacon", case, rest @ ..] if rest.len() <= 1 => {
            service::beacon(case, rest.first().copied())?
        }
        ["watch", rest @ ..] if rest.len() <= 2 => optical::watch(rest)?,
        ["trace", "double"] => cover::trace(false)?,
        ["trace", "muted"] => cover::trace(true)?,
        ["trace", rest @ ..] if rest.len() <= 1 => {
            sounding::trace(rest.first().copied().unwrap_or("dawn"))?
        }
        ["hear", rest @ ..] if rest.len() <= 1 => optical::hear(rest.first().copied())?,
        _ => return Err("unknown origin trial or arguments, see sea help".into()),
    }
    Ok(())
}
