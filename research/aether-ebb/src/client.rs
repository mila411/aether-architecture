//! A conventional outside client. The interface deliberately has
//! no method for an empty read, a date, a history or the end of a file.
use crate::{Result, Stroke};

#[derive(Default)]
pub struct Standby {
    ticks_left: Option<usize>,
    done: bool,
}
impl Standby {
    pub fn new(after: Option<usize>) -> Result<Self> {
        if after == Some(0) {
            return Err("wait for a positive number of ticks or never act");
        }
        Ok(Self {
            ticks_left: after,
            done: false,
        })
    }
    pub fn receive(&mut self, stroke: Stroke) -> &'static str {
        match stroke {
            Stroke::Work if self.done => "duplicate",
            Stroke::Work => {
                self.done = true;
                "original"
            }
            Stroke::Tick => {
                if !self.done {
                    if let Some(n) = &mut self.ticks_left {
                        *n -= 1;
                        if *n == 0 {
                            self.done = true;
                            return "copy";
                        }
                    }
                }
                "wait"
            }
        }
    }
}
