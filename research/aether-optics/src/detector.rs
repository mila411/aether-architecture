use crate::Field;

/// A non-overlapping time average of the squared electric field.
/// For counter-propagating waves this is a local electric response,
/// not the net energy flux. The ideal response is a diagnostic.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Exposure {
    pub mean_square: f64,
    pub reading: f64,
    pub saturated: bool,
}

/// Ideal square-law probe with an optional linear polarizer and a finite
/// readout ceiling. Neither projection nor clipping mutates the medium.
#[derive(Clone, Debug)]
pub struct Detector {
    axis: Option<Field>,
    ceiling: f64,
    window: usize,
    samples: usize,
    mean: f64,
}

impl Detector {
    /// Angle in radians from y towards z. None admits both polarizations.
    pub fn new(window: usize, angle: Option<f64>, ceiling: f64) -> Result<Self, &'static str> {
        if window == 0 || !ceiling.is_finite() || ceiling <= 0.0 {
            return Err("need a nonempty exposure and a finite, positive readout ceiling");
        }
        if angle.is_some_and(|a| !a.is_finite()) {
            return Err("polarizer angle must be finite");
        }
        Ok(Self {
            axis: angle.map(|a| Field {
                y: a.cos(),
                z: a.sin(),
            }),
            ceiling,
            window,
            samples: 0,
            mean: 0.0,
        })
    }

    /// Supply one sample per tick. Only completed exposures yield a reading.
    pub fn observe(&mut self, electric: Field) -> Result<Option<Exposure>, &'static str> {
        let square = match self.axis {
            Some(axis) => (electric.y * axis.y + electric.z * axis.z).powi(2),
            None => electric.norm_squared(),
        };
        if !square.is_finite() {
            return Err("non-finite detector input or squared field overflow");
        }
        self.samples += 1;
        self.mean += (square - self.mean) / self.samples as f64;
        if self.samples < self.window {
            return Ok(None);
        }
        let mean_square = self.mean;
        self.samples = 0;
        self.mean = 0.0;
        Ok(Some(Exposure {
            mean_square,
            reading: mean_square.min(self.ceiling),
            saturated: mean_square >= self.ceiling,
        }))
    }
}
