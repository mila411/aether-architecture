//! The observer has no access to the field, its velocity or laboratory units.
pub(super) const HEADER: &str = "run,launch_turn,x_plus,x_minus,y_plus,y_minus";
pub(super) const COLUMNS: &str = "mean_contrast,rms_contrast,fore_aft,equal_sixteenths,flashes";

#[derive(Default)]
pub(super) struct Summary {
    count: usize,
    axial: f64,
    axial_squared: f64,
    fore_aft: f64,
    equal_bins: usize,
}

impl Summary {
    pub fn csv(&self) -> String {
        let n = self.count as f64;
        format!(
            "{:.7},{:.7},{:.7},{},{}",
            self.axial / n,
            (self.axial_squared / n).sqrt(),
            self.fore_aft / n,
            self.equal_bins,
            self.count
        )
    }

    // Only the four local elapsed turns enter these statistics.
    pub fn add(&mut self, times: [f64; 4]) {
        let [a, b, c, d] = times;
        let x = (a + b) * 0.5;
        let y = (c + d) * 0.5;
        let contrast = 2. * (x - y) / (x + y);
        self.count += 1;
        self.axial += contrast;
        self.axial_squared += contrast * contrast;
        self.fore_aft += (a - b) / x;
        let [xp, xm, yp, ym] = times.map(|t| (16. * t).floor() as u64);
        self.equal_bins += usize::from(xp + xm == yp + ym);
    }
}
