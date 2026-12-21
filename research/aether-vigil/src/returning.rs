//! The wiring bench. Only this side can see paths, the peer process,
//! contact counts or which sources are connected. Both bodies receive
//! exactly one signed field per encounter, in particular during silence.
use crate::{
    circulation::{steps, Meter, ROUTE},
    lab::{packet, Log},
    optics::*,
    *,
};

pub const CROSS: usize = 3;
pub const LENGTH: usize = 192;
pub const DELAY: usize = ROUTE - CROSS;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Peer {
    Dead,
    Paused,
    Idle,
    Twin,
    Other,
    Relic,
    Held,
    Resume,
    Mirror,
}
#[derive(Clone, Copy, Debug)]
pub struct Trial {
    pub peer: Peer,
    pub pace: &'static str,
    pub gap: usize,
    pub lag: usize,
    pub flight: usize,
    pub loss: f64,
    pub phase: f64,
    pub flip: bool,
    pub level: f64,
    pub duration: usize,
}
impl Default for Trial {
    fn default() -> Self {
        Self {
            peer: Peer::Twin,
            pace: "even",
            gap: 4,
            lag: DELAY,
            flight: ROUTE,
            loss: 0.,
            phase: 0.,
            flip: false,
            level: 1.,
            duration: LENGTH,
        }
    }
}
impl Trial {
    pub fn cases() -> [(&'static str, Self); 16] {
        let t = Self::default();
        let dead = Self {
            peer: Peer::Dead,
            ..t
        };
        let mirror = Self {
            peer: Peer::Mirror,
            ..t
        };
        [
            ("dead", dead),
            (
                "paused",
                Self {
                    peer: Peer::Paused,
                    ..t
                },
            ),
            (
                "idle",
                Self {
                    peer: Peer::Idle,
                    ..t
                },
            ),
            ("replacement", Self { loss: 1., ..t }),
            ("absent", Self { loss: 1., ..dead }),
            ("overlap", t),
            ("eclipse", Self { flip: true, ..t }),
            (
                "other",
                Self {
                    peer: Peer::Other,
                    ..t
                },
            ),
            (
                "relic",
                Self {
                    peer: Peer::Relic,
                    ..t
                },
            ),
            (
                "held",
                Self {
                    peer: Peer::Held,
                    ..t
                },
            ),
            (
                "resume",
                Self {
                    peer: Peer::Resume,
                    ..t
                },
            ),
            (
                "short",
                Self {
                    flight: ROUTE - 1,
                    ..dead
                },
            ),
            (
                "long",
                Self {
                    flight: ROUTE + 1,
                    ..dead
                },
            ),
            ("turned", Self { phase: 1., ..dead }),
            ("mirror", mirror),
            (
                "strong_mirror",
                Self {
                    level: 3.,
                    ..mirror
                },
            ),
        ]
    }
}

/// The same optical kernel runs inside the child or directly in the lab.
/// This wire format includes every signed state for the external audit.
pub fn listen(a: &mut Vigil, light: Ray) -> Vec<Ray> {
    let o = a.contact(light);
    let mut r = vec![
        o.sent,
        o.routed,
        o.load,
        o.reference,
        o.sum,
        o.received,
        o.body.reflection,
        o.body.tap,
        o.body.report,
        o.body.dump,
        o.unused[0],
        o.unused[1],
        a.body.motion.near,
        a.body.motion.far,
    ];
    r.extend_from_slice(a.guide.fields());
    r
}
pub fn shine(b: &mut Witness, light: Ray) -> Vec<Ray> {
    let o = b.contact(light);
    vec![
        o.report,
        o.reflection,
        o.tap,
        o.dump,
        b.motion.near,
        b.motion.far,
    ]
}
pub const A_WIDTH: usize = 14 + ROUTE;
pub const B_WIDTH: usize = 6;
pub fn bytes(r: &[Ray]) -> Vec<u8> {
    r.iter()
        .flat_map(|z| z.components().into_iter().flat_map(f64::to_le_bytes))
        .collect()
}
pub fn decode(frame: &[u8]) -> Vec<Ray> {
    assert_eq!(frame.len() % 32, 0);
    frame
        .chunks_exact(32)
        .map(|w| {
            Ray::from_components(std::array::from_fn(|j| {
                let x = f64::from_le_bytes(w[8 * j..8 * j + 8].try_into().unwrap());
                assert!(x.is_finite());
                x
            }))
        })
        .collect()
}
/// The bench verifies every byte against a fresh inline execution.
/// Only the returned fields, never the verification, drive the paths.
pub trait Link {
    fn a(&mut self, mouth: Ray, model: Vec<Ray>) -> Vec<Ray>;
    fn b(&mut self, mouth: Ray, model: Vec<Ray>) -> Vec<Ray>;
    fn stop_b(&mut self);
}
pub struct Local;
impl Link for Local {
    fn a(&mut self, _: Ray, y: Vec<Ray>) -> Vec<Ray> {
        y
    }
    fn b(&mut self, _: Ray, y: Vec<Ray>) -> Vec<Ray> {
        y
    }
    fn stop_b(&mut self) {}
}

#[derive(Clone, Copy, Debug)]
pub struct Event {
    pub j: usize,
    pub b: usize,
    pub alive: bool,
    pub prompt: Ray,
    pub sent: Ray,
    pub foreign: Ray,
    pub returning: Ray,
    pub mouth: Ray,
    pub spare: Ray,
    pub reference: Ray,
    pub load: Ray,
    pub reported: Ray,
    pub actual: Ray,
    pub energy: f64,
    pub error: f64,
}
impl Event {
    pub fn act(self) -> bool {
        self.load.energy() >= TOLL
    }
}
#[derive(Default)]
pub struct TrialLog {
    pub meter: Meter,
    pub local: Vec<u8>,
    pub events: Vec<Event>,
    pub log: Log,
    pub b_first: usize,
    pub b_last: usize,
    pub b_source: f64,
    pub to_b: f64,
    pub from_b: f64,
    pub initially_paid: f64,
    pub removed: f64,
    pub returned: f64,
    pub absorbed: f64,
    pub overlaps: usize,
    pub blackouts: usize,
    pub triggers: usize,
    pub prompts: usize,
    pub after_death: usize,
    pub unsupported: usize,
    pub missed: usize,
    pub null_error: f64,
    pub rest: f64,
    pub service_energy: f64,
    pub body_paid: f64,
    pub exits: usize,
    pub peer_acts: usize,
}
impl TrialLog {
    fn note(&mut self, e: Event) {
        self.returned += e.returning.energy();
        self.from_b += e.foreign.energy();
        self.absorbed += e.load.energy();
        let joined = e.returning.energy() > 0. && e.foreign.energy() > 0.;
        self.overlaps += usize::from(joined);
        self.blackouts += usize::from(joined && e.mouth.energy() == 0.);
        self.triggers += usize::from(e.act());
        self.prompts += usize::from(e.act() && e.prompt != DARK);
        self.peer_acts += usize::from(e.act() && e.foreign != DARK);
        self.after_death += usize::from(e.act() && !e.alive && e.prompt == DARK);
        self.unsupported += usize::from(e.act() && e.foreign == DARK && e.prompt == DARK);
        self.missed += usize::from(!e.act() && e.foreign.energy() / 16. >= TOLL);
        self.null_error = self.null_error.max(e.error);
        self.body_paid += e.reported.energy();
        self.service_energy += if e.act() { e.load.energy() } else { 0. };
        self.events.push(e);
    }
}
/// Optical paths hold all energy between encounters. No timer advances
/// while a source is suspended. The receiver's local path can still move.
struct Paths {
    home: Guide,
    across: Guide,
    ab: Cavity,
    ba: Cavity,
}
impl Paths {
    fn left(&self) -> f64 {
        self.home.energy() + self.across.energy() + self.ab.0.energy() + self.ba.0.energy()
    }
}
fn power(r: &[Ray]) -> f64 {
    r.iter().map(|z| z.energy()).sum()
}
pub fn trial(t: Trial, link: &mut impl Link) -> TrialLog {
    let mut a = Vigil::new(ROUTE);
    let mut b = Witness::default();
    let mut r = TrialLog::default();
    let mut p = Paths {
        home: Guide::new(t.flight),
        across: Guide::new(CROSS),
        ab: Cavity::default(),
        ba: Cavity::default(),
    };
    let (mut a_energy, mut b_energy) = (0., 0.);
    let mut alive = true;
    let mut k = 0;
    let mut wake_at = 0;
    for j in 1..=t.duration {
        for _ in 0..steps(t.pace, j) {
            if !alive || j < wake_at || (t.peer == Peer::Paused && k >= 2) {
                break;
            }
            k += 1;
            let driven = matches!(
                t.peer,
                Peer::Twin | Peer::Other | Peer::Relic | Peer::Held | Peer::Resume
            );
            let (x, y) = if t.peer == Peer::Other {
                (V, H)
            } else {
                (H, V)
            };
            // The twin has its own two incoming fronts. Three vacuum splits
            // and one junction give it the same direct attenuation as A.
            let mut beam = if driven {
                packet(k, t.lag + 1, t.gap, x, y) * (4. * t.level)
            } else {
                DARK
            };
            r.meter.input += beam.energy();
            r.b_source += beam.energy();
            for _ in 0..3 {
                let spare;
                (beam, spare) = DARK.mix(beam, 0.5);
                r.meter.spent += spare.energy();
            }
            let incident = p.ab.drain();
            r.to_b += incident.energy();
            let (inlet, spare) = incident.mix(beam, 0.5);
            r.meter.spent += spare.energy();
            let q = link.b(inlet, shine(&mut b, inlet));
            assert_eq!(q.len(), B_WIDTH);
            let (light, dump) = if t.peer == Peer::Mirror {
                (q[1], q[0])
            } else {
                (q[0], q[1])
            };
            r.meter.spent += q[3].energy() + dump.energy();
            b_energy = power(&q[4..]);
            if light != DARK {
                if r.b_first == 0 {
                    r.b_first = k;
                }
                r.b_last = k;
            }
            r.initially_paid += light.energy();
            let spill = p.ba.enter(if t.flip { -light } else { light });
            r.meter.spent += spill.energy();
            if k == t.lag + 8 {
                // The host withholds deliveries after precisely the same prefix
                // as in the killed-source trial. No wake event crosses the pipe.
                match t.peer {
                    Peer::Held => wake_at = usize::MAX,
                    Peer::Resume => wake_at = j + 38,
                    _ => {}
                }
            }
            if (t.peer == Peer::Dead && k == 2) || (t.peer == Peer::Relic && k == t.lag + 8) {
                link.stop_b();
                alive = false;
                r.exits += 1;
                // Discard the dead body's residual motion locally. Its free light
                // is already outside the body and remains in flight.
                r.meter.spent += b_energy;
                b_energy = 0.;
            }
            r.meter.check(a_energy + b_energy + p.left());
        }
        let prompt = packet(j, 1, t.gap, H, V) * (4. * t.level);
        r.meter.input += prompt.energy();
        let foreign = p.across.advance(p.ba.drain());
        let (fresh, unused) = prompt.mix(foreign, 0.5);
        let (echo, removed) = p.home.exit().mix(DARK, t.loss);
        let returning = echo.turn(t.phase);
        r.removed += removed.energy();
        let (mouth, dump) = returning.mix(fresh, 0.5);
        r.meter.spent += unused.energy() + removed.energy() + dump.energy();
        // One and only one signed field crosses A's instrument boundary.
        let q = link.a(mouth, listen(&mut a, mouth));
        assert_eq!(q.len(), A_WIDTH);
        r.local.extend(bytes(&[mouth]));
        r.local.extend(bytes(&q));
        let (sent, routed, load, reference) = (q[0], q[1], q[2], q[3]);
        let body = Output {
            reflection: q[6],
            tap: q[7],
            report: q[8],
            dump: q[9],
        };
        r.log.see(j, body);
        p.home.advance(sent);
        if t.peer == Peer::Mirror {
            r.meter.spent += p.ab.enter(routed).energy();
        } else {
            r.meter.spent += routed.energy();
        }
        r.meter.spent += load.energy()
            + q[4].energy()
            + body.reflection.energy()
            + body.dump.energy()
            + q[10].energy()
            + q[11].energy();
        a_energy = power(&q[12..]);
        r.rest = a_energy + b_energy + p.left();
        r.meter.check(r.rest);
        let error = (load + -(prompt + foreign) * 0.25).energy().sqrt();
        r.note(Event {
            j,
            b: k,
            alive,
            prompt,
            sent,
            foreign,
            returning,
            mouth,
            spare: dump,
            reference,
            load,
            reported: body.report,
            actual: q[5],
            energy: r.rest,
            error,
        });
    }
    r
}
/// CSV is built wholly outside the optical boundary.
pub const HEADER:&str="case,pace,gap,level,lag,flight,loss,phase,contacts,other_contacts,alive,exits,bytes,same_as_dead,first_a,first_b,last_b,paid_by_b,into_b,from_b,self_return,removed,overlap,blackout,actions,prompts,with_peer,unbacked,after_exit,missed,load,actuated,report,field_error,input,spent,left,error";
pub fn print_row(name: &str, t: Trial, r: &TrialLog, dead: &[u8]) {
    let e = r.events.last().unwrap();
    let b = r.meter;
    println!("{name},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{:.12e},{:.12e},{:.12e},{:.12e},{:.12e},{},{},{},{},{},{},{},{},{:.12e},{:.12e},{:.12e},{:.6e},{:.12e},{:.12e},{:.12e},{:.6e}",t.pace,t.gap,t.level,t.lag,t.flight,t.loss,t.phase,e.j,e.b,e.alive,r.exits,r.local.len(),r.local==dead,r.log.first,r.b_first,r.b_last,r.initially_paid,r.to_b,r.from_b,r.returned,r.removed,r.overlaps,r.blackouts,r.triggers,r.prompts,r.peer_acts,r.unsupported,r.after_death,r.missed,r.absorbed,r.service_energy,r.body_paid,r.null_error,b.input,b.spent,r.rest,b.error);
}
