#![forbid(unsafe_code)]
//! Kiln. Two counter-propagating heat populations share the roads
//! already used by the elastic waves. A skin exchanges heat with all
//! adjoining roads at once. The experimenter lives in the lab module.
pub mod lab;
pub mod reader;
mod thermal;
pub use aether_skein::{
    lab::{fibre, pair},
    press::{Press, Response, RESPONSES},
    probe::{Cost, Keep},
    Chamber, Head, Material, Result, Section, Update, A, B, C,
};
pub use thermal::{Bath, Ledger, Loss, Receipt, Transport};

#[derive(Clone, Debug)]
pub struct Kiln {
    inner: Chamber,
    transport: Transport,
    /// Half the difference of the two directional temperatures.
    /// Positive points from the end to B on either road.
    bias: [Vec<f64>; 2],
    /// Overwritten in full before use, never a source of heat.
    scratch: [Vec<f64>; 2],
}

impl Kiln {
    /// No previous sign, clock, accumulated loss or record of a read
    /// is retained. The roads have unit heat capacity per unit length.
    pub fn new(q: usize, ends: [i8; 2], press: Press, transport: Transport) -> Result<Self> {
        let mut s = pair(ends[0], ends[1], 0, 0., "near")?;
        let m = &mut s.materials[B];
        m.mass = press.mass;
        m.faster = press.faster;
        m.weaker = press.weaker;
        m.limit = press.limit;
        let inner = Chamber::new(s, q, [fibre("lag")?; 2])?;
        transport.validate(&inner)?;
        let bias = inner.sections().map(|line| vec![0.; line.len()]);
        Ok(Self {
            inner,
            transport,
            scratch: bias.clone(),
            bias,
        })
    }
    pub fn chamber(&self) -> &Chamber {
        &self.inner
    }
    pub fn transport(&self) -> Transport {
        self.transport
    }
    pub fn currents(&self) -> [&[f64]; 2] {
        self.bias.each_ref().map(Vec::as_slice)
    }
    pub fn h(&self) -> f64 {
        self.inner.h()
    }
    pub fn rate(&self) -> usize {
        self.h().recip() as usize
    }
    pub fn step(&mut self) -> Result<Receipt> {
        let motion = self.inner.advance()?;
        let heat = self.conduct(motion.ports.paid.map(|p| p.loss))?;
        Ok(Receipt { motion, heat })
    }
}
