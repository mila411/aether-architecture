//! Specified inputs. No part of the solver consults a recipe or a
//! reference time to decide when the next meeting will happen.
use crate::{Arc, Field, Result};

/// Equal slopes. The bias changes the widths of the rising portions.
pub fn fork(delta: f64) -> Result<Field> {
    if !(delta.is_finite() && delta.abs() < 3.) {
        return Err("bias outside (-3,3)");
    }
    let a = (3. + delta) / 2.;
    let b = (3. - delta) / 2.;
    Field::new(vec![
        Arc {
            width: a,
            start: -a,
            finish: a,
        },
        Arc {
            width: 1.5,
            start: a,
            finish: -b,
        },
        Arc {
            width: b,
            start: -b,
            finish: b,
        },
        Arc {
            width: 1.5,
            start: b,
            finish: -a,
        },
    ])
}
