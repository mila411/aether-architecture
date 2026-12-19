//! Moving receivers in a live, deterministic SpatialAether.
//! No wall-clock input, recipients, replay or transfer of receiver state.
#[allow(dead_code)]
#[path = "thermal/anneal.rs"]
mod anneal;
#[path = "thermal/birth.rs"]
mod birth;
#[allow(dead_code)]
#[path = "thermal/frames.rs"]
mod frames;
#[allow(dead_code)]
#[path = "thermal/medium.rs"]
mod medium;
#[path = "thermal/mobile.rs"]
mod mobile;
#[allow(dead_code)]
#[path = "thermal/phase.rs"]
mod phase;
#[path = "thermal/placement.rs"]
mod placement;
#[allow(dead_code)]
#[path = "thermal/plastic.rs"]
mod plastic;

use aether_core::{spatial::MobileId, AetherConfig, SpatialAether, Station, Wave};
use chrono::{DateTime, TimeDelta, Utc};
use mobile::Medium;
use plastic::Result;
use serde_json::json;
use std::io::{self, Write};
use uuid::Uuid;

fn space<const N: usize>(medium: &Medium, ttl: u64) -> Result<SpatialAether<N>> {
    let step = TimeDelta::microseconds((1e6 * medium.setup().dt).round() as i64);
    Ok(SpatialAether::simulated(
        medium.sheet()?,
        AetherConfig {
            max_age_ms: ttl,
            ..AetherConfig::default()
        },
        medium::GAIN,
        DateTime::<Utc>::UNIX_EPOCH,
        step,
    )?
    .with_material_attenuation())
}

// Only the synthetic frames in this example have fixed IDs. Preserve
// identical input bytes across paired histories and grid refinements.
fn fixture(wave: Wave, n: u64) -> Result<Wave> {
    let mut raw = serde_json::to_value(wave)?;
    raw["id"] = json!(Uuid::from_u128(u128::from(n)));
    Ok(serde_json::from_value(raw)?)
}
fn request<const N: usize>(s: &SpatialAether<N>, job: usize) -> Result<Wave> {
    fixture(
        Wave::builder(format!("job.{job}"))
            .timestamp(s.now())
            .payload(json!({"n":job}))
            .build(),
        3 * job as u64,
    )
}

// Record a test instrument separately from the body and the station.
// One never-reused band per job. The instrument cannot trigger a reply.
struct Reader {
    sensor: Station,
    id: MobileId,
    decoded: Option<f64>,
    peak: f64,
    usable: f64,
    live: f64,
    total: f64,
    ttl_ms: i64,
    floor: f64,
}
impl Reader {
    fn new<const N: usize>(
        s: &SpatialAether<N>,
        id: MobileId,
        w: &Wave,
        threshold: f64,
        ttl: u64,
    ) -> Result<Self> {
        Ok(Self {
            sensor: s
                .mobile_station(id, w.channel().clone())?
                .with_absorbed_energy_threshold(threshold)?,
            id,
            decoded: None,
            peak: 0.,
            usable: 0.,
            live: 0.,
            total: 0.,
            ttl_ms: i64::try_from(ttl)?,
            floor: AetherConfig::default().min_amplitude,
        })
    }
    fn sample<const N: usize>(
        &mut self,
        s: &SpatialAether<N>,
        wave: &Wave,
        k: usize,
        dt: f64,
    ) -> Result<Option<Wave>> {
        let ch = wave.channel();
        if k > 0 {
            self.total += s
                .mobile_absorbed(self.id, ch, None)
                .ok_or("missing transducer")?;
        }
        let hit = self.sensor.try_recv(s)?;
        let dose = self.sensor.exposure(s, ch, None).unwrap_or_default();
        let level = s.mobile_level(self.id, ch, None).unwrap_or_default();
        if dose > self.total + 1e-12 || (k == 0 && dose != 0.) {
            return Err("unobserved exposure".into());
        }
        self.peak = self.peak.max(level);
        // The body can still touch the rim after its centre has left.
        // A station also needs local material metadata before decoding.
        if level > self.floor
            && s.sheet()
                .at(s.sheet().mobile(self.id).ok_or("missing body")?.position)
                .is_some()
        {
            self.usable = self.usable.max(dose);
            if (s.now() - *wave.timestamp()).num_milliseconds() < self.ttl_ms {
                self.live = self.live.max(dose);
            }
        }
        if let Some(hit) = hit {
            if hit.tick != s.sheet().tick()
                || hit.wave.id() != wave.id()
                || hit.wave.channel() != ch
                || hit.wave.payload() != wave.payload()
                || hit.wave.timestamp() != wave.timestamp()
                || hit.wave.propagation_count() != 1
                || self.decoded.is_some()
            {
                return Err("wrong or repeated request".into());
            }
            self.decoded = Some(k as f64 * dt);
            return Ok(Some(hit.wave));
        }
        Ok(None)
    }
}
fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    if std::env::args().any(|arg| arg == "--help") {
        println!(
            "mobile_link birth {}\nmobile_link layout {}\nCommon medium options {}",
            birth::HELP,
            placement::HELP,
            mobile::OPTIONS
        );
        return Ok(());
    }
    let mut out = io::BufWriter::new(io::stdout().lock());
    match args.next().as_deref() {
        Some("birth") => birth::run(args, &mut out)?,
        Some("layout") => placement::run(args, &mut out)?,
        _ => return Err("expected birth or layout".into()),
    }
    Ok(out.flush()?)
}
