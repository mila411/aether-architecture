//! Steady waves in a stratified medium, using the same face traction as
//! [crate::Plane]. Lengths are in reference wavelengths, angles in radians.
//! There are no rays, assigned interface coefficients or special film rules.

use crate::Material;
use std::f64::consts::{FRAC_PI_2, TAU};
use std::ops::{Mul, Sub};

/// Complex displacement amplitude for the time convention exp(−iωt).
#[derive(Debug, Default, Clone, Copy)]
pub struct Phasor {
    pub re: f64,
    pub im: f64,
}

impl Phasor {
    pub fn phase(self) -> f64 {
        self.im.atan2(self.re)
    }

    pub fn amplitude(self) -> f64 {
        self.re.hypot(self.im)
    }

    pub fn rotated(self, radians: f64) -> Self {
        let (im, re) = radians.sin_cos();
        self * Self { re, im }
    }

    /// Complex conjugate. The phase of `a * b.conjugate()` is the relative phase.
    pub fn conjugate(self) -> Self {
        Self {
            re: self.re,
            im: -self.im,
        }
    }

    fn inverse(self) -> Self {
        self.conjugate() * (self.re * self.re + self.im * self.im).recip()
    }
}

impl Sub for Phasor {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self {
        Self {
            re: self.re - rhs.re,
            im: self.im - rhs.im,
        }
    }
}

impl Mul for Phasor {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self {
        Self {
            re: self.re * rhs.re - self.im * rhs.im,
            im: self.re * rhs.im + self.im * rhs.re,
        }
    }
}

impl Mul<f64> for Phasor {
    type Output = Self;

    fn mul(self, scale: f64) -> Self {
        Self {
            re: self.re * scale,
            im: self.im * scale,
        }
    }
}

/// A unit incoming mode from the left, with no illumination from the right.
/// The field is `Re{field[j] exp(i k_parallel y − i 2π t)}` for t in periods.
#[derive(Debug)]
pub struct Scattering {
    /// Total complex displacement at every cell centre.
    pub field: Vec<Phasor>,
    /// Tangential wavenumber in radians per reference wavelength.
    pub k_parallel: f64,
    reflected: Phasor,
    /// Phase advance per cell of the incident wave in the normal direction.
    pub incident_step: f64,
    /// Positive, time-averaged incident mechanical energy flux.
    pub incident_flux: f64,
    /// Reflected outward flux divided by incident flux.
    pub reflectance: f64,
    /// Transmitted outward flux divided by incident flux.
    pub transmittance: f64,
    /// Radians from the negative normal, absent for reflected amplitude ≤ 1e-9.
    pub reflected_angle: Option<f64>,
    /// Radians from the positive normal, absent for non-propagating or unresolved waves.
    pub transmitted_angle: Option<f64>,
    /// Distance for the evanescent amplitude to fall by 1/e, when resolved.
    pub decay_length: Option<f64>,
}

impl Scattering {
    /// Complex reflected/incident displacement ratio, referred to a plane
    /// in the input half-space. Cell 0 is the origin. For a first change
    /// of material at cell j, the interface is at j − 0.5 cells.
    pub fn reflection_at(&self, normal_cells: f64) -> Phasor {
        self.reflected
            .rotated(-2. * self.incident_step * normal_cells)
    }

    /// Evaluate the real displacement at a normal cell, a tangential
    /// coordinate in reference wavelengths, and a time in periods.
    pub fn displacement(&self, cell: usize, tangent: f64, periods: f64) -> Option<f64> {
        let phase = self.k_parallel * tangent - TAU * periods;
        let value = self.field.get(cell)?.rotated(phase).re;
        value.is_finite().then_some(value)
    }
}

// Difference equation in the homogeneous exterior: q + 1/q = 2 − d.
// Positive phase propagates out. The small real root decays outwards.
fn outgoing(d: f64) -> Phasor {
    let a = 1. - d / 2.;
    let b = (d.abs() * (1. - d / 4.)).sqrt();
    if d < 0. {
        Phasor {
            re: (a + b).recip(),
            im: 0.,
        }
    } else {
        Phasor { re: a, im: b }
    }
}

/// Solve one transverse Fourier component of ρ u_tt = div(G grad u).
/// Supply a material per cell along the normal. The first two and last
/// two cells must each match their corresponding uniform half-space.
/// The incident field is 1 at cell 0. Use ≥8 cells per local wavelength.
///
/// `cells_per_wavelength` refers to the reference medium. `incidence`
/// is in radians from the normal and sets the tangential wavenumber.
/// The finite difference in the normal direction has a small phase error.
///
/// ```
/// use aether_optics::{Material, scatter};
/// let glass = Material::new(2.25, 1.)?;
/// let wave = scatter(&[Material::REFERENCE, Material::REFERENCE, glass, glass], 120, 0.)?;
/// assert!((wave.reflectance - 0.04).abs() < 0.0001);
/// assert!((wave.transmittance - 0.96).abs() < 0.0001);
/// # Ok::<(), &'static str>(())
/// ```
pub fn scatter(
    cells: &[Material],
    cells_per_wavelength: usize,
    incidence: f64,
) -> Result<Scattering, &'static str> {
    let n = cells.len();
    if n < 4 || cells[0] != cells[1] || cells[n - 1] != cells[n - 2] {
        return Err("need two uniform probe cells at each end");
    }
    if !incidence.is_finite() || incidence.abs() >= FRAC_PI_2 {
        return Err("incidence must lie strictly between −π/2 and π/2");
    }
    let first = cells[0];
    let last = cells[n - 1];
    let ppw = cells_per_wavelength as f64;
    let k_parallel = TAU * first.index() * incidence.sin();
    let normal_term = |m: Material| {
        let k = TAU * m.index();
        // Resolve the critical case without subtracting nearly equal squares.
        let diff = k - k_parallel.abs();
        if diff.abs() <= 8. * f64::EPSILON * k {
            0.
        } else {
            (diff / ppw) * ((k + k_parallel.abs()) / ppw)
        }
    };
    if ppw == 0. || cells.iter().any(|m| 8. * m.index() > ppw) {
        return Err("need at least eight cells per local wavelength");
    }
    let left = outgoing(normal_term(first));
    let right = outgoing(normal_term(last));
    let incident_flux = std::f64::consts::PI * first.shear_modulus() * left.im * ppw;
    if left.re == 1. || incident_flux <= 0. || !incident_flux.is_finite() {
        return Err("incident normal flux is not resolved");
    }

    // Tridiagonal solve. Divide each force balance by the local modulus.
    // At the outermost faces eliminate ghost values using
    // U[-1] = qL U[0] + conj(qL) − qL and U[n] = qR U[n-1].
    let buffer = || {
        let mut v = Vec::new();
        v.try_reserve_exact(n)
            .map_err(|_| "cannot allocate layer solver")?;
        v.resize(n, Phasor::default());
        Ok::<_, &'static str>(v)
    };
    let mut upper = buffer()?;
    let mut field = buffer()?;
    for (i, &m) in cells.iter().enumerate() {
        let l = if i == 0 {
            1.
        } else {
            m.face(cells[i - 1]) / m.shear_modulus()
        };
        let r = if i + 1 == n {
            1.
        } else {
            m.face(cells[i + 1]) / m.shear_modulus()
        };
        let mut diag = Phasor {
            re: normal_term(m) - l - r,
            im: 0.,
        };
        let rhs = if i == 0 {
            diag.re += left.re;
            diag.im += left.im;
            left - left.conjugate()
        } else {
            diag = diag - upper[i - 1] * l;
            field[i - 1] * -l
        };
        if i + 1 == n {
            diag.re += right.re;
            diag.im += right.im;
        }
        let inv = diag.inverse();
        upper[i] = inv * r;
        field[i] = inv * rhs;
    }
    for i in (0..n - 1).rev() {
        field[i] = field[i] - upper[i] * field[i + 1];
    }
    if field.iter().any(|z| !z.re.is_finite() || !z.im.is_finite()) {
        return Err("ill-conditioned material profile");
    }

    // Directly sample both fluxes. For complex amplitude U the mean
    // normal energy flux is (ω/2) G Im(conj(U[j]) U[j+1]) / Δx.
    let r0 = field[0] - Phasor { re: 1., im: 0. };
    let r1 = field[1] - left;
    let reflected = r0.conjugate() * r1;
    let transmitted = field[n - 2].conjugate() * field[n - 1];
    let reflectance = -reflected.im / left.im;
    let transmittance = (last.shear_modulus() / first.shear_modulus()) * transmitted.im / left.im;
    let reflected_angle =
        (r0.amplitude() > 1e-9).then(|| k_parallel.atan2(-reflected.phase() * ppw));
    let transmitted_angle = (right.im > 0. && transmitted.amplitude() > 0.)
        .then(|| k_parallel.atan2(transmitted.phase() * ppw));
    let decay_length = if right.re < 1. && right.im == 0. && field[n - 1].amplitude() > 0. {
        let decay = (field[n - 2].amplitude() / field[n - 1].amplitude()).ln() * ppw;
        (decay > 0.).then(|| decay.recip())
    } else {
        None
    };
    if !reflectance.is_finite() || !transmittance.is_finite() {
        return Err("unrepresentable flux ratio");
    }
    Ok(Scattering {
        field,
        reflected: r0,
        k_parallel,
        incident_step: left.phase(),
        incident_flux,
        reflectance,
        transmittance,
        reflected_angle,
        transmitted_angle,
        decay_length,
    })
}
