//! In-process, clocked transmission through a deformable aether.
//! A transmitter excites a local field without a subscriber list. A
//! station samples the signal at its own point, including after late join.
//!
//! The ordinary Aether transport is unchanged. This research model uses
//! clear, modulated data in process memory. Use non-sensitive test data.

use crate::{modulation::Modes, AetherConfig, AetherError, Channel, Result, Wave};
pub use aether_optics::{
    Annealing, Balance, BodyState, BondCell, BondExchange, BondFlux, Compaction,
    DeformationElement, Dissipation, ElasticSheet, EmbeddedBody, FlowElement, FlowPatch,
    FluctuationExchange, FrozenOptics, Heat, HeatBath, HeatExchange, LightDrag, LightProbes,
    LocalState, Material, MobileBody, MobileId, MobileState, OpticalFlux, PhaseCell,
    PhaseTransition, ProbeReading, ThermalFeedback, ThermalFluctuations, ThermalNode,
    VelocityGradient, Viscoplasticity, Wind,
};
use chrono::{DateTime, TimeDelta, Utc};
use std::{collections::HashSet, sync::Arc};
use uuid::Uuid;

fn physics(reason: &'static str) -> AetherError {
    AetherError::PhysicsError(reason.into())
}

enum Source<'a> {
    Point([f64; 2]),
    Profile(&'a mut dyn FnMut([f64; 2]) -> f64),
    Velocity(&'a mut dyn FnMut([usize; 2]) -> f64),
    Mobile(MobileId, f64, [f64; 2]),
}

impl Source<'_> {
    fn apply<const N: usize>(self, sheet: &mut ElasticSheet<N>, amplitude: [f64; N]) -> Result<()> {
        match self {
            Self::Mobile(id, scale, tilt) => sheet
                .flash_mobile(id, amplitude.map(|a| a * scale), tilt)
                .map(|_| ())
                .map_err(physics),
            Self::Point(p) => sheet.pluck(p, amplitude).map_err(physics),
            Self::Velocity(weight) => sheet
                .kick_profile(|node| {
                    let scale = weight(node);
                    amplitude.map(|x| x * scale)
                })
                .map_err(physics),
            Self::Profile(weight) => {
                let mut illuminated = false;
                sheet
                    .pluck_profile(|p| {
                        let scale = weight(p);
                        illuminated |= scale != 0.;
                        amplitude.map(|x| x * scale)
                    })
                    .map_err(physics)?;
                if !illuminated {
                    return Err(physics("source profile misses the sheet"));
                }
                Ok(())
            }
        }
    }
}

#[derive(Clone)]
struct Mode {
    channel: Channel,
    key: Option<String>,
    direction: Modes,
}

impl Mode {
    fn same_band(&self, channel: &Channel, key: Option<&str>) -> bool {
        &self.channel == channel && self.key.as_deref() == key
    }
}

/// An address-free emission has no recipient or precomputed arrival time.
/// N bounds the number of linearly independent signal vectors in the sheet.
/// Separate channel/key bands are orthogonal but exert stress on the same
/// material. When capacity is reached, absorption is an explicit operation.
pub struct SpatialAether<const N: usize = 4> {
    sheet: ElasticSheet<N>,
    policy: AetherConfig,
    material_only: bool,
    coupling: f64,
    modes: Vec<Mode>,
    identity: Arc<()>,
    epoch: u64,
    // Old per-mode losses cannot be attributed to a reused direction.
    epoch_start: u64,
    simulation: Option<(DateTime<Utc>, TimeDelta)>,
}

/// An independent observation point, with a per-exposure receive cursor.
pub struct Station {
    medium: Arc<()>,
    epoch: u64,
    pattern: Channel,
    location: Location,
    min_level: f64,
    exposure: Option<ExposureGate>,
    seen: HashSet<(Uuid, u32)>,
}

#[derive(Clone, Copy)]
enum Location {
    Laboratory([f64; 2]),
    Body([usize; 2]),
    Mobile(MobileId),
}

struct ExposureGate {
    minimum: f64,
    absorbed: bool,
    // The first mode index of each band is stable until explicit
    // absorption. No allocation on ordinary instantaneous stations.
    bands: Vec<Exposure>,
}

#[derive(Clone, Copy, Default)]
struct Exposure {
    previous: Option<(u64, f64)>,
    integral: f64,
}

impl Exposure {
    fn sample(&mut self, tick: u64, level: f64, dt: f64, work: Option<f64>) -> Result<()> {
        if !level.is_finite() {
            return Err(physics("non-finite station input"));
        }
        if let Some((last, old)) = self.previous {
            // Never impute an unobserved interval, and never count a
            // repeated poll at the same tick twice.
            if last.checked_add(1) == Some(tick) {
                let next = self.integral + work.unwrap_or(0.5 * dt * (old * old + level * level));
                if !next.is_finite() {
                    return Err(physics("unrepresentable station exposure"));
                }
                self.integral = next;
            }
        }
        self.previous = Some((tick, level));
        Ok(())
    }
}

/// The reconstructed wave and the material state at the time of observation.
#[derive(Debug)]
pub struct SpatialReading {
    pub wave: Wave,
    pub tick: u64,
    pub material: Material,
    /// Effective viscosity and other transport coefficients at the receiver.
    pub dissipation: Dissipation,
    /// Temperature rise averaged over the material element at this point.
    pub element_temperature_rise: f64,
    pub velocity: [f64; 2],
    /// Local temperature relative to the initial thermal equilibrium.
    pub temperature_rise: f64,
    /// Norm of the observed rate divided by the transducer gain, before
    /// the amplitude cap and wall-clock decay. For a mobile station this
    /// follows the aperture. Other fields describe the host at its centre.
    pub level: f64,
}

impl<const N: usize> SpatialAether<N> {
    /// The initial sheet may already have elastic motion. Optical modes
    /// must be empty. Coupling scales a unit source into displacement
    /// (pluck) or transverse velocity (velocity profile).
    pub fn new(sheet: ElasticSheet<N>, policy: AetherConfig, coupling: f64) -> Result<Self> {
        policy.validate()?;
        if !policy.enable_physics || policy.use_nats || policy.persistence_enabled {
            return Err(AetherError::ValidationFailed(
                "spatial propagation needs local physics with broker and journal disabled".into(),
            ));
        }
        if !(coupling.is_finite() && coupling > 0. && coupling.recip().is_finite())
            || sheet.balance().optical != 0.
        {
            return Err(physics(
                "expected positive finite transducer gain and a dark sheet",
            ));
        }
        Ok(Self {
            epoch_start: sheet.tick(),
            sheet,
            policy,
            material_only: false,
            coupling,
            modes: Vec::new(),
            identity: Arc::new(()),
            epoch: 0,
            simulation: None,
        })
    }

    /// Use a deterministic clock for message expiry and amplitude decay.
    /// The supplied instant labels the current state of the sheet. Each
    /// successful advance then adds one positive step. Stamp new waves
    /// with `Wave::builder(channel).timestamp(space.now())` in this mode.
    /// Use [Self::new] for live services, which use the system UTC clock.
    pub fn simulated(
        sheet: ElasticSheet<N>,
        policy: AetherConfig,
        coupling: f64,
        start: DateTime<Utc>,
        step: TimeDelta,
    ) -> Result<Self> {
        if step <= TimeDelta::zero() {
            return Err(physics("expected positive time per simulation tick"));
        }
        let mut space = Self::new(sheet, policy, coupling)?;
        space.simulation = Some((start, step));
        Ok(space)
    }

    /// Branch a simulation at the current tick, including all residual
    /// waves and their modulation basis. Stations are local to each branch.
    /// No fork of a wall-clock transport is provided.
    pub fn fork_simulation(&self) -> Result<Self> {
        if self.simulation.is_none() {
            return Err(physics("a deterministic clock is required to fork"));
        }
        Ok(Self {
            sheet: self.sheet.clone(),
            policy: self.policy.clone(),
            material_only: self.material_only,
            coupling: self.coupling,
            modes: self.modes.clone(),
            identity: Arc::new(()),
            epoch: self.epoch,
            epoch_start: self.epoch_start,
            simulation: self.simulation,
        })
    }

    /// Use the sheet alone for amplitude evolution. This bypasses the
    /// configured hop multiplier and exponential time decay on this segment.
    /// Age, hop, authorization, size and detection limits remain in force.
    /// The default applies both the sheet and the ordinary policy decay.
    /// A subsequent policy segment starts decay at the measurement time.
    /// The timestamp used for hard expiry is preserved.
    pub fn with_material_attenuation(mut self) -> Self {
        self.material_only = true;
        self
    }

    fn visible(&self, wave: &mut Wave, now: DateTime<Utc>) -> bool {
        if self.material_only {
            wave.measured_at(now);
            self.policy.within_limits(wave, now)
        } else {
            self.policy.visible(wave, now)
        }
    }

    /// Current time for message validation and expiry.
    pub fn now(&self) -> DateTime<Utc> {
        self.simulation.map_or_else(Utc::now, |(now, _)| now)
    }

    pub fn sheet(&self) -> &ElasticSheet<N> {
        &self.sheet
    }

    fn level(&self, rates: &[f64; N], channel: &Channel, key: Option<&str>) -> f64 {
        self.modes
            .iter()
            .zip(rates)
            .filter(|(mode, _)| mode.same_band(channel, key))
            .fold(0_f64, |sum, (_, rate)| sum.hypot(*rate))
            / self.coupling
    }

    /// Measure even an undecodable signal. None outside the finite sheet.
    pub fn level_at(&self, point: [f64; 2], channel: &Channel, key: Option<&str>) -> Option<f64> {
        self.sheet
            .at(point)
            .map(|s| self.level(&s.light_rate, channel, key))
    }

    /// Rate of local absorption at one material node, restricted to
    /// the requested band. Projection is exact in the orthonormal basis.
    /// Integrate across a receiver region without affecting propagation.
    pub fn absorption_power(
        &self,
        x: usize,
        y: usize,
        channel: &Channel,
        key: Option<&str>,
    ) -> Option<f64> {
        let powers = self.sheet.absorption_power(x, y)?;
        Some(
            self.modes
                .iter()
                .zip(powers)
                .filter(|(mode, _)| mode.same_band(channel, key))
                .map(|(_, power)| power)
                .sum(),
        )
    }

    /// Work absorbed in a matching band by one physical body during the
    /// last completed tick, even if nobody was polling. Uses the actual
    /// substep losses, independent of the gain of a transducer.
    pub fn body_absorbed(
        &self,
        anchor: [usize; 2],
        channel: &Channel,
        key: Option<&str>,
    ) -> Option<f64> {
        let last = self.sheet.body(anchor)?.last_absorbed;
        Some(self.band_work(&last, channel, key))
    }

    /// Physical heat from one band's contact since the previous tick.
    /// This is shared by all observers and is zero on the birth tick.
    pub fn mobile_absorbed(
        &self,
        id: MobileId,
        channel: &Channel,
        key: Option<&str>,
    ) -> Option<f64> {
        Some(self.band_work(&self.sheet.mobile(id)?.last_absorbed, channel, key))
    }

    /// Signal following the moving aperture. Its support may overlap the
    /// rim even when the centre is outside and a station cannot decode.
    pub fn mobile_level(&self, id: MobileId, channel: &Channel, key: Option<&str>) -> Option<f64> {
        Some(self.level(&self.sheet.mobile_rates(id)?, channel, key))
    }

    fn band_work(&self, work: &[f64; N], channel: &Channel, key: Option<&str>) -> f64 {
        if self.sheet.tick() == self.epoch_start {
            return 0.;
        }
        self.modes
            .iter()
            .zip(work)
            .filter(|(mode, _)| mode.same_band(channel, key))
            .map(|(_, &loss)| loss)
            .sum()
    }

    /// Energy bound on every station's level, including possible conversion
    /// of remaining strain, motion and thermally available work back into
    /// light. Random stresses and moving apertures each disable this
    /// certificate and return infinity.
    pub fn level_bound(&self) -> f64 {
        // A moving signal also samples spatial gradients and slip.
        // A bound on host transverse velocities cannot certify silence.
        if self.sheet.mobile_count() != 0 {
            return f64::INFINITY;
        }
        self.sheet.signal_speed_bound() / self.coupling
    }

    /// Reuse all mode slots only once the energy bound falls below the
    /// medium's floor. A zero crossing at a single probe is insufficient.
    /// Returns the optical residue explicitly removed, separate from heat.
    /// Never called implicitly during propagation. An external excitation
    /// could have interacted with this residue had it been left in place.
    /// With fluctuations or mobile bodies this returns `None`. Use [Self::absorb]
    /// for explicit extraction when a slot must be freed.
    pub fn reclaim_if_quiet(&mut self) -> Result<Option<f64>> {
        if !self.modes.is_empty() && self.level_bound() < self.policy.min_amplitude {
            return self.absorb().map(Some);
        }
        Ok(None)
    }

    /// Number of independent field directions currently in use, at most N.
    pub fn rank(&self) -> usize {
        self.modes.len()
    }

    pub fn advance(&mut self) -> Result<()> {
        self.step(ElasticSheet::advance)
    }

    /// Follow weak optical references on the same clock as live frames.
    /// These probes have no payload and never occupy a message slot.
    /// A failed step advances neither the simulation nor the references.
    pub fn advance_with_probes<const M: usize>(
        &mut self,
        probes: &mut LightProbes<M>,
    ) -> Result<()> {
        self.step(|sheet| probes.advance(sheet))
    }

    fn step(
        &mut self,
        advance: impl FnOnce(&mut ElasticSheet<N>) -> std::result::Result<(), &'static str>,
    ) -> Result<()> {
        let next = match self.simulation {
            None => None,
            Some((now, dt)) => Some((
                now.checked_add_signed(dt)
                    .ok_or_else(|| physics("simulation clock exhausted"))?,
                dt,
            )),
        };
        advance(&mut self.sheet).map_err(physics)?;
        self.simulation = next;
        Ok(())
    }

    /// Supply external heat at material points without emitting a wave,
    /// consuming a mode or advancing the clock. See [ElasticSheet::deposit_heat].
    pub fn deposit_heat(
        &mut self,
        supply: impl FnMut([usize; 2], ThermalNode) -> f64,
    ) -> Result<f64> {
        self.sheet.deposit_heat(supply).map_err(physics)
    }

    /// External work delivered as heat to one attached body.
    pub fn heat_body(&mut self, anchor: [usize; 2], work: f64) -> Result<()> {
        self.sheet.heat_body(anchor, work).map_err(physics)
    }

    /// Physically extract one body. Readers on that body become inert.
    /// No other station or optical mode is reset. Dropping the reader
    /// alone leaves the mass, absorber and thermal contact in place.
    pub fn remove_body(&mut self, anchor: [usize; 2]) -> Result<BodyState<N>> {
        self.sheet.remove_body(anchor).map_err(physics)
    }

    /// Introduce a freely sliding body even if modulated waves already
    /// exist. Neither the basis, the clock nor any observer is reset.
    pub fn spawn_mobile(
        &mut self,
        law: MobileBody,
        position: [f64; 2],
        velocity: [f64; 2],
    ) -> Result<MobileId> {
        self.sheet
            .spawn_mobile(law, position, velocity)
            .map_err(physics)
    }

    /// End just this physical lifetime and take its mechanical and thermal energy.
    pub fn remove_mobile(&mut self, id: MobileId) -> Result<MobileState<N>> {
        self.sheet.remove_mobile(id).map_err(physics)
    }

    /// A mechanical disturbance has no payload.
    pub fn push(&mut self, point: [f64; 2], momentum: [f64; 2]) -> Result<()> {
        self.sheet
            .impulse(point, momentum, [0.; N])
            .map_err(physics)
    }

    pub fn boost(&mut self, delta: Wind) -> Result<()> {
        self.sheet.boost(delta).map_err(physics)
    }

    /// Remove optical energy from the entire sheet and release its mode
    /// budget. Positions, mechanical velocities and the clock are unchanged.
    /// With thermoelastic feedback the removal can change the temperature.
    pub fn absorb(&mut self) -> Result<f64> {
        let epoch = self
            .epoch
            .checked_add(1)
            .ok_or_else(|| physics("exposure counter exhausted"))?;
        let energy = self.sheet.absorb_light().map_err(physics)?;
        self.modes.clear();
        self.epoch = epoch;
        self.epoch_start = self.sheet.tick();
        Ok(energy)
    }

    /// Stations are not registered with the transmitter. A probe outside
    /// the finite sheet receives nothing until material passes its point.
    pub fn station(&self, point: [f64; 2], pattern: impl Into<Channel>) -> Result<Station> {
        let pattern = pattern.into();
        if !pattern.valid(self.policy.max_channel_length, true)
            || !point.iter().all(|v| v.is_finite())
        {
            return Err(AetherError::ValidationFailed("invalid station".into()));
        }
        Ok(Station {
            medium: self.identity.clone(),
            epoch: self.epoch,
            pattern,
            location: Location::Laboratory(point),
            min_level: self.policy.min_amplitude,
            exposure: None,
            seen: HashSet::new(),
        })
    }

    /// A receiver that rides the material anchor of an [EmbeddedBody].
    /// Additional readers do not add mass or dissipate any energy.
    pub fn body_station(&self, anchor: [usize; 2], pattern: impl Into<Channel>) -> Result<Station> {
        let body = self
            .sheet
            .body(anchor)
            .ok_or_else(|| physics("missing station body"))?;
        let mut station = self.station(body.position, pattern)?;
        station.location = Location::Body(anchor);
        Ok(station)
    }

    /// Listen at this body's moving aperture. Metadata still describes
    /// the host at its centre. Reception requires the centre on the sheet.
    /// A departure retires the station, even if another body replaces it.
    pub fn mobile_station(&self, id: MobileId, pattern: impl Into<Channel>) -> Result<Station> {
        let body = self
            .sheet
            .mobile(id)
            .ok_or_else(|| physics("missing mobile station"))?;
        let mut r = self.station(body.position, pattern)?;
        r.location = Location::Mobile(id);
        Ok(r)
    }

    /// Emit at the body's current position. Impulse is the total transverse
    /// momentum for a unit amplitude frame. Tilt sets the time offset per
    /// length across the aperture. The sheet and body exchange the resulting
    /// planar impulse at the instant of emission.
    /// See [ElasticSheet::flash_mobile] and [MobileState::emitted_work].
    pub fn emit_mobile(
        &mut self,
        id: MobileId,
        wave: Wave,
        impulse: f64,
        tilt: [f64; 2],
    ) -> Result<bool> {
        if !(impulse > 0. && impulse.is_finite() && tilt.into_iter().all(f64::is_finite)) {
            return Err(physics("invalid mobile emitter settings"));
        }
        self.emit(Source::Mobile(id, impulse / self.coupling, tilt), wave)
    }

    /// Modulate an ordinary Wave at a laboratory coordinate. False means
    /// the hop, amplitude or age policy suppressed it before excitation.
    pub fn emit_at(&mut self, point: [f64; 2], wave: Wave) -> Result<bool> {
        self.emit(Source::Point(point), wave)
    }

    /// Excite one frame with a finite-width source. The profile gives
    /// the signed displacement multiplier at each node in lab coordinates.
    /// Its support and total energy are chosen by the caller. Only one
    /// hop and one modulation are used for the entire wavefront.
    pub fn emit_profile(
        &mut self,
        wave: Wave,
        mut profile: impl FnMut([f64; 2]) -> f64,
    ) -> Result<bool> {
        self.emit(Source::Profile(&mut profile), wave)
    }

    /// Excite a transverse velocity profile at material nodes. On a
    /// previously empty band, equal profiles inject equal kinetic energy
    /// even when heat changes the local stiffness between transmissions.
    pub fn emit_velocity_profile(
        &mut self,
        wave: Wave,
        mut profile: impl FnMut([usize; 2]) -> f64,
    ) -> Result<bool> {
        self.emit(Source::Velocity(&mut profile), wave)
    }

    fn emit(&mut self, source: Source<'_>, mut wave: Wave) -> Result<bool> {
        let now = self.now();
        self.policy.prepare_emission(&mut wave, now)?;
        if wave.propagation_count() >= self.policy.max_propagation {
            return Ok(false);
        }
        wave.advance_hop();
        if !self.material_only {
            wave.attenuate(self.policy.attenuation_factor);
        }
        if !self.visible(&mut wave, now) {
            return Ok(false);
        }
        let amplitude = wave.amplitude().value() * self.coupling;
        let channel = wave.channel().clone();
        let key = wave.interference_key().map(str::to_owned);
        let code = Modes::encode(wave, self.policy.max_pending_bytes)?;
        self.excite(source, channel, key, code, amplitude)?;
        Ok(true)
    }

    // For a band with orthonormal columns B, write the full field as
    // U(x) = B q(x). ∑|∇U|² = ∑|∇q|², so both the optical force and
    // the mechanical reaction are unchanged. New directions start at
    // zero everywhere. No history of the sent Wave objects is retained.
    fn excite(
        &mut self,
        source: Source<'_>,
        channel: Channel,
        key: Option<String>,
        code: Modes,
        amplitude: f64,
    ) -> Result<()> {
        let same = |m: &Mode| m.same_band(&channel, key.as_deref());
        let width = self
            .modes
            .iter()
            .filter(|m| same(m))
            .map(|m| m.direction.len())
            .fold(code.len(), usize::max);
        let mut residual = Modes::zeros(width)?;
        residual.add(1., &code);
        let mut coefficients = [0.; N];
        // A second pass keeps nearly parallel messages orthogonal.
        for _ in 0..2 {
            for (i, m) in self.modes.iter().enumerate().filter(|(_, m)| same(m)) {
                let weight = residual.dot(&m.direction);
                residual.add(-weight, &m.direction);
                coefficients[i] += weight;
            }
        }
        let new_mode = if let Some(norm) = residual.normalize() {
            let used = self
                .modes
                .iter()
                .map(|m| m.direction.storage())
                .sum::<usize>();
            if self.rank() >= N.min(self.policy.channel_buffer_size)
                || residual.storage() > self.policy.max_pending_bytes.saturating_sub(used)
            {
                return Err(AetherError::CapacityExceeded);
            }
            coefficients[self.rank()] = norm;
            Some(Mode {
                channel,
                key,
                direction: residual,
            })
        } else {
            None
        };
        source.apply(&mut self.sheet, coefficients.map(|x| amplitude * x))?;
        if let Some(mode) = new_mode {
            self.modes.push(mode);
        }
        Ok(())
    }
}

impl Station {
    /// Raise the detection floor of this probe in calibrated field units.
    /// The medium's amplitude policy is always applied as a lower bound.
    pub fn with_threshold(mut self, min_level: f64) -> Result<Self> {
        if !min_level.is_finite() || min_level < 0. {
            return Err(AetherError::ValidationFailed(
                "invalid detection threshold".into(),
            ));
        }
        self.min_level = min_level;
        Ok(self)
    }

    /// Require a local time integral of squared level in each matching
    /// channel/key band, in addition to the instantaneous amplitude floor.
    /// The integral starts at zero on the first poll. Call [Self::try_recv]
    /// on consecutive ticks for trapezoidal integration in sheet time.
    /// Gaps add no exposure. Polls in one tick share a single sample.
    ///
    /// A band can contain more than one message. A previous pulse in the
    /// same band can help open the gate, but only the *current* field can
    /// be decoded. Absorbing the field clears all exposures. Reapplying
    /// this builder resets the integrals and preserves the receive cursor.
    pub fn with_exposure_threshold(mut self, minimum: f64) -> Result<Self> {
        if !(minimum.is_finite() && minimum >= 0.) {
            return Err(AetherError::ValidationFailed(
                "invalid exposure threshold".into(),
            ));
        }
        self.exposure = Some(ExposureGate {
            minimum,
            absorbed: false,
            bands: Vec::new(),
        });
        Ok(self)
    }

    /// Require the heat generated by this band's optical contact to exceed
    /// a threshold. The current signal at the anchor or moving aperture
    /// must also be decodable. Slip heat and heat conducted from the host
    /// do not count. Only intervals between consecutive polls count. The
    /// first sample accumulates zero, even on a hot body.
    pub fn with_absorbed_energy_threshold(mut self, minimum: f64) -> Result<Self> {
        if matches!(self.location, Location::Laboratory(_)) {
            return Err(physics("physical absorption needs a body station"));
        }
        self = self.with_exposure_threshold(minimum)?;
        self.exposure.as_mut().expect("configured gate").absorbed = true;
        Ok(self)
    }

    /// Last measured integral for an observed band, without polling.
    /// Units are absorbed work for [Self::with_absorbed_energy_threshold],
    /// or level squared times sheet time for [Self::with_exposure_threshold].
    /// None for an unobserved band, another medium, an instantaneous
    /// station or a previous exposure epoch.
    pub fn exposure<const N: usize>(
        &self,
        space: &SpatialAether<N>,
        channel: &Channel,
        key: Option<&str>,
    ) -> Option<f64> {
        if !Arc::ptr_eq(&self.medium, &space.identity) || self.epoch != space.epoch {
            return None;
        }
        let gate = self.exposure.as_ref()?;
        let i = space.modes.iter().position(|m| m.same_band(channel, key))?;
        let band = gate.bands.get(i)?;
        band.previous.map(|_| band.integral)
    }

    /// Sample the current tick, once per wave ID and hop in this exposure.
    /// There is no backlog. A later sample can decode an ongoing pulse.
    /// Poll again at the same tick to read additional matching bands.
    pub fn try_recv<const N: usize>(
        &mut self,
        space: &SpatialAether<N>,
    ) -> Result<Option<SpatialReading>> {
        if !Arc::ptr_eq(&self.medium, &space.identity) {
            return Err(AetherError::ValidationFailed(
                "station belongs to another sheet".into(),
            ));
        }
        if self.epoch != space.epoch {
            self.epoch = space.epoch;
            self.seen.clear();
            if let Some(g) = &mut self.exposure {
                g.bands.clear();
            }
        }
        let (point, losses) = match self.location {
            Location::Laboratory(p) => (p, None),
            Location::Mobile(id) => {
                let Some(body) = space.sheet.mobile(id) else {
                    return Ok(None);
                };
                (body.position, Some(body.last_absorbed))
            }
            Location::Body(anchor) => {
                let Some(body) = space.sheet.body(anchor) else {
                    return Ok(None);
                };
                (body.position, Some(body.last_absorbed))
            }
        };
        let Some(mut local) = space.sheet.at(point) else {
            return Ok(None);
        };
        if let Location::Mobile(id) = self.location {
            let Some(rates) = space.sheet.mobile_rates(id) else {
                return Ok(None);
            };
            local.light_rate = rates;
        }
        let now = space.now();
        let bands = || {
            space.modes.iter().enumerate().filter(|(i, band)| {
                band.channel.matches(&self.pattern)
                    && !space.modes[..*i]
                        .iter()
                        .any(|m| m.same_band(&band.channel, band.key.as_deref()))
            })
        };
        // Sample every matching band before the first successful decode
        // can return. A short circuit must not blind another receiver band.
        if let Some(g) = &mut self.exposure {
            if space.rank() > g.bands.len() {
                g.bands
                    .try_reserve_exact(space.rank() - g.bands.len())
                    .map_err(|_| AetherError::CapacityExceeded)?;
                g.bands.resize(space.rank(), Exposure::default());
            }
            for (i, band) in bands() {
                let level = space.level(&local.light_rate, &band.channel, band.key.as_deref());
                let work = if g.absorbed {
                    losses
                        .as_ref()
                        .map(|last| space.band_work(last, &band.channel, band.key.as_deref()))
                } else {
                    None
                };
                g.bands[i].sample(space.sheet.tick(), level, space.sheet.time_step(), work)?;
            }
        }
        for (i, band) in bands() {
            if self
                .exposure
                .as_ref()
                .is_some_and(|g| g.bands[i].integral <= g.minimum)
            {
                continue;
            }
            let group = space
                .modes
                .iter()
                .enumerate()
                .filter(|(_, m)| m.same_band(&band.channel, band.key.as_deref()));
            let level = space.level(&local.light_rate, &band.channel, band.key.as_deref());
            if !level.is_finite() || level <= self.min_level.max(space.policy.min_amplitude) {
                continue;
            }
            let width = group
                .clone()
                .map(|(_, m)| m.direction.len())
                .max()
                .unwrap_or_default();
            let mut sample = Modes::zeros(width)?;
            for (k, m) in group {
                sample.add(local.light_rate[k], &m.direction);
            }
            let Some((mut wave, phase)) = sample.decode() else {
                continue;
            };
            if !band.same_band(wave.channel(), wave.interference_key()) {
                continue;
            }
            wave.set_carrier(level, phase);
            space.policy.validate_wave(&wave, now)?;
            if !space.visible(&mut wave, now) {
                continue;
            }
            let id = (*wave.id(), wave.propagation_count());
            if self.seen.contains(&id) {
                continue;
            }
            if self.seen.len() >= space.policy.replay_capacity {
                return Err(AetherError::CapacityExceeded);
            }
            self.seen.insert(id);
            return Ok(Some(SpatialReading {
                wave,
                tick: space.sheet.tick(),
                material: local.material,
                dissipation: local.dissipation,
                element_temperature_rise: local.element_temperature_rise,
                velocity: local.velocity,
                temperature_rise: local.temperature_rise,
                level,
            }));
        }
        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_basis_fields_match_six_direct_fields_including_mechanical_reaction() {
        let quiet = ThermalFluctuations::default();
        compare_fields(None, ThermalFeedback::default(), HeatBath::default(), quiet);
        for tau in [0., 0.25] {
            let p = Dissipation {
                optical_relaxation_time: tau,
                shear_viscosity: 0.4,
                bulk_viscosity: 0.25,
                optical_viscosity: 0.06,
                absorption_rate: 0.2,
                conductivity: 0.12,
                ..Default::default()
            };
            let law = ThermalFeedback {
                expansion: 0.04,
                modulus_slope: 1.2,
                viscosity_slope: -0.75,
            };
            compare_fields(
                Some(p),
                ThermalFeedback::default(),
                HeatBath::default(),
                quiet,
            );
            compare_fields(Some(p), law, HeatBath::default(), quiet);
            let bath = HeatBath {
                surface: 0.03,
                edge: 0.07,
                radiation: 0.01,
            };
            compare_fields(Some(p), law, bath, quiet);
            compare_fields(
                Some(p),
                law,
                bath,
                ThermalFluctuations {
                    boltzmann: 1e-5,
                    seed: 9,
                },
            );
        }
    }

    fn compare_fields(
        loss: Option<Dissipation>,
        law: ThermalFeedback,
        bath: HeatBath,
        noise: ThermalFluctuations,
    ) {
        compare_with_structure(loss, law, bath, noise, false);
        if noise.boltzmann > 0. {
            compare_with_structure(loss, law, bath, noise, true);
        }
    }

    fn compare_with_structure(
        loss: Option<Dissipation>,
        law: ThermalFeedback,
        bath: HeatBath,
        noise: ThermalFluctuations,
        evolving: bool,
    ) {
        // Two non-orthogonal signals. Compare to a fully expanded solve
        // at every tick before and after adding the second excitation.
        let mut direct = ElasticSheet::<6>::uniform(9, 7, Material::REFERENCE, 0.08).unwrap();
        let mut small = ElasticSheet::<2>::uniform(9, 7, Material::REFERENCE, 0.08).unwrap();
        if let Some(p) = loss {
            direct = direct
                .with_dissipation(p)
                .unwrap()
                .with_thermal_feedback(law)
                .unwrap()
                .with_heat_bath(bath)
                .unwrap()
                .with_thermal_fluctuations(noise)
                .unwrap();
            small = small
                .with_dissipation(p)
                .unwrap()
                .with_thermal_feedback(law)
                .unwrap()
                .with_heat_bath(bath)
                .unwrap()
                .with_thermal_fluctuations(noise)
                .unwrap();
        }
        // In the fluctuating case also exercise the activated structural
        // law. Excitation in a reduced optical basis must do the same
        // work on each junction as the six directly resolved fields.
        if evolving {
            let bonds = BondExchange {
                mechanical: 0.15,
                optical: 0.65,
                cohesion: 0.003,
                rate: 0.07,
                activation: 4.,
            };
            let memory = Annealing {
                shear_memory: 0.05,
                area_memory: 0.,
                activation: 6.,
            };
            let flow = Viscoplasticity::maxwell(0.7);
            direct = direct
                .with_viscoplasticity(flow)
                .unwrap()
                .with_annealing(memory)
                .unwrap()
                .with_bond_exchange(bonds)
                .unwrap();
            small = small
                .with_viscoplasticity(flow)
                .unwrap()
                .with_annealing(memory)
                .unwrap()
                .with_bond_exchange(bonds)
                .unwrap();
        }
        let mut reduced = SpatialAether::new(small, AetherConfig::default(), 1.).unwrap();
        let close = |x: f64, y: f64| assert!((x - y).abs() < 3e-13, "{x} vs {y}");
        for (point, values) in [
            ([3., 3.], [[1., 0.], [0.5, 0.5], [-0.2, 0.1]]),
            ([5.1, 3.2], [[1., 0.], [0., 1.], [0.4, -0.4]]),
        ] {
            let mut code = Modes::from_pairs(&values);
            code.normalize().unwrap();
            let expanded = std::array::from_fn(|i| 0.3 * code.pairs()[i / 2][i % 2]);
            direct.pluck(point, expanded).unwrap();
            reduced
                .excite(Source::Point(point), "test".into(), None, code, 0.3)
                .unwrap();
            for _ in 0..25 {
                direct.advance().unwrap();
                reduced.advance().unwrap();
                let d = direct.balance();
                let r = reduced.sheet.balance();
                close(d.kinetic, r.kinetic);
                close(d.strain, r.strain);
                close(d.optical, r.optical);
                close(d.thermal, r.thermal);
                close(d.fluctuations.to_motion, r.fluctuations.to_motion);
                assert_eq!(d.fluctuations.rejected, r.fluctuations.rejected);
                close(d.thermoelastic, r.thermoelastic);
                close(d.entropy_change(), r.entropy_change());
                close(d.exchange.to_bath, r.exchange.to_bath);
                close(d.exchange.from_bath, r.exchange.from_bath);
                close(d.accounted_energy(), r.accounted_energy());
                close(d.total_entropy_change(), r.total_entropy_change());
                close(d.relaxation, r.relaxation);
                close(d.generated.mechanical(), r.generated.mechanical());
                close(d.generated.optical(), r.generated.optical());
                close(d.generated.rearrangement, r.generated.rearrangement);
                close(d.hardening, r.hardening);
                close(d.bond_storage, r.bond_storage);
                for (a, b) in direct.bond_cells().zip(reduced.sheet.bond_cells()) {
                    close(a.bound[0], b.bound[0]);
                    close(a.bound[1], b.bound[1]);
                }
                for location in [[3.1, 3.1], [4.2, 2.7], [5.2, 2.8]] {
                    let expected = direct.at(location).unwrap();
                    let actual = reduced.sheet.at(location).unwrap();
                    close(expected.area_ratio, actual.area_ratio);
                    close(
                        expected.material.shear_modulus(),
                        actual.material.shear_modulus(),
                    );
                    close(
                        expected.dissipation.optical_viscosity,
                        actual.dissipation.optical_viscosity,
                    );
                    close(expected.temperature_rise, actual.temperature_rise);
                    close(expected.velocity[0], actual.velocity[0]);
                    close(expected.velocity[1], actual.velocity[1]);
                    let mut field = Modes::zeros(3).unwrap();
                    for (m, gain) in reduced.modes.iter().zip(actual.light_rate) {
                        field.add(gain, &m.direction);
                    }
                    for (i, value) in expected.light_rate.into_iter().enumerate() {
                        close(value, field.pairs()[i / 2][i % 2]);
                    }
                }
            }
        }
        assert_eq!(reduced.rank(), 2);
        assert!(direct.balance().kinetic > 1e-6);
        if bath != HeatBath::default() {
            assert!(direct.balance().exchange.to_bath > 0.);
        }
    }

    #[test]
    fn downstream_transport_decays_only_from_the_measurement() {
        let mut air = SpatialAether::simulated(
            ElasticSheet::<1>::uniform(5, 5, Material::REFERENCE, 0.1)
                .unwrap()
                .with_dissipation(Dissipation::viscous(0.12))
                .unwrap(),
            AetherConfig::default(),
            0.15,
            DateTime::<Utc>::UNIX_EPOCH,
            TimeDelta::milliseconds(250),
        )
        .unwrap()
        .with_material_attenuation();
        let sent = air.now();
        let wave = Wave::builder("load").timestamp(sent).build();
        assert!(air.emit_at([2., 2.], wave).unwrap());
        air.advance().unwrap();
        let reading = air
            .station([2., 2.], "load")
            .unwrap()
            .try_recv(&air)
            .unwrap()
            .unwrap();
        let mut forwarded = reading.wave;
        assert_eq!(*forwarded.timestamp(), sent);
        assert_eq!(forwarded.decay_origin(), air.now());
        let measured = forwarded.amplitude().value();
        forwarded.decay_at(air.now() + TimeDelta::milliseconds(100), 1000);
        assert!((forwarded.amplitude().value() - measured * (-0.1_f64).exp()).abs() < 1e-14);
    }

    #[test]
    fn opposite_excitation_cancels_without_spending_another_direction() {
        let mut space = SpatialAether::new(
            ElasticSheet::<1>::uniform(6, 6, Material::REFERENCE, 0.1).unwrap(),
            AetherConfig::default(),
            1.,
        )
        .unwrap();
        for scale in [1., -1.] {
            let v = Modes::from_pairs(&[[scale, 0.]]);
            space
                .excite(Source::Point([3., 2.]), "a".into(), None, v, 0.2)
                .unwrap();
        }
        assert_eq!(space.rank(), 1);
        assert_eq!(space.sheet.balance().energy(), 0.);
        space.advance().unwrap();
        assert_eq!(space.sheet.balance().energy(), 0.);
    }
}
