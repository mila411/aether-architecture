use super::*;
use aether_accord::eye::{compare, Visit};
use aether_vigil::optics::Spring;

const DELAY: usize = 13;
const FRESH: usize = 145;
const CHANGE: usize = 192;
const END: usize = 384;

#[derive(Default)]
struct Source {
    spring: Spring,
    outside: Section,
    inside: Section,
}
impl Source {
    fn energy(&self) -> f64 {
        self.spring.energy() + self.outside.energy() + self.inside.energy()
    }
    fn launch(&mut self, front: Ray, old: Ray) -> (Light, f64) {
        let (light, reflection) = self.spring.contact(front, 1. / 64.);
        let (a, b) = DARK.mix(light, 0.5);
        let (o, spill) = a.mix(DARK, 0.5);
        let (i, rest) = b.mix(old, 0.5);
        let x = self.outside.pass(o, DARK);
        let y = self.inside.pass(i, DARK);
        (
            [x.through, y.through],
            reflection.energy() + spill.energy() + rest.energy() + x.loss() + y.loss(),
        )
    }
}

struct World {
    local: Source,
    distant: Source,
    lines: [Guide; 2],
    eye: Witness,
    book: Audit,
}

impl Default for World {
    fn default() -> Self {
        Self {
            local: Source::default(),
            distant: Source::default(),
            lines: std::array::from_fn(|_| Guide::new(DELAY)),
            eye: Witness::default(),
            book: Audit::default(),
        }
    }
}

struct Sample {
    reference: Ray,
    mouth: Ray,
    other: Ray,
    loss: f64,
    visit: Visit,
    q: f64,
}

#[derive(Clone, Copy)]
enum Layout {
    Replace,
    Keep,
    Invert,
    Paired,
}
impl Layout {
    fn name(self) -> &'static str {
        match self {
            Self::Replace => "replace",
            Self::Keep => "keep",
            Self::Invert => "invert",
            Self::Paired => "paired",
        }
    }
    // m, r, peer's term at launch (a diagnostic, not another output), waste
    fn combine(self, [x, r]: Light, [u, v]: Light, substituted: bool) -> (Ray, Ray, Ray, f64) {
        let mut waste = 0.75 * r.energy();
        if matches!(self, Self::Replace) {
            let (beam, peer, dump) = if substituted {
                (v, -v * 0.5, x)
            } else {
                (x, DARK, v)
            };
            waste += 0.75 * beam.energy() + dump.energy() + u.energy();
            (-beam * 0.5, r * 0.5, peer, waste)
        } else if matches!(self, Self::Paired) {
            // Same real mouth as Invert. Reorder the passive optics so
            // that the intact echo meets the clean peer arm first.
            let (o, d1) = (-x).mix(u, 0.5);
            let (p, d2) = (-v).mix(DARK, 0.5);
            let (m, d3) = o.mix(p, 0.5);
            let (a, d4) = r.mix(DARK, 0.5);
            let (reference, d5) = a.mix(DARK, 0.5);
            let dump = d1.energy() + d2.energy() + d3.energy() + d4.energy() + d5.energy();
            (m, reference, (u + -v) * 0.5, dump)
        } else {
            let (p, d1) = u.mix(-v, 0.5);
            let oriented = if matches!(self, Self::Invert) { -x } else { x };
            let (o, d2) = oriented.mix(DARK, 0.5);
            let (m, d3) = o.mix(p, 0.5);
            waste += d1.energy() + d2.energy() + d3.energy();
            (m, r * 0.5, DARK.mix(p, 0.5).0, waste)
        }
    }
}

impl World {
    fn energy(&self) -> f64 {
        self.local.energy()
            + self.distant.energy()
            + self.eye.motion.energy()
            + self.lines.iter().map(Guide::energy).sum::<f64>()
    }
    fn step(&mut self, layout: Layout, local: Light, distant: Light, other: bool) -> Sample {
        let before = self.energy();
        let (own, d1) = self.local.launch(local[0], local[1]);
        let (peer, d2) = self.distant.launch(distant[0], distant[1]);
        let (m, r, term, d3) = layout.combine(own, peer, other);
        let mouth = self.lines[0].advance(m);
        let reference = self.lines[1].advance(r);
        let visit = compare(&mut self.eye, reference, mouth);
        let exit = d1 + d2 + d3 + visit.loss() + visit.body.report.energy();
        self.book
            .book(before, power(local) + power(distant), self.energy(), exit);
        Sample {
            reference,
            mouth,
            other: term,
            loss: d1 + d2 + d3 + visit.loss(),
            visit,
            q: self.local.inside.q,
        }
    }
}

#[derive(Default)]
struct Comparison {
    unequal: usize,
    bit_changes: usize,
    body_changes: usize,
    action_changes: usize,
    sum_changes: usize,
    strain_changes: usize,
    early: Option<usize>,
    q_first: Option<usize>,
    d_actions: usize,
    n_actions: usize,
    n_reports: usize,
    equal_power: usize,
    delta: f64,
    scale: f64,
    intensity: f64,
    peer: f64,
    peer_late: f64,
    joint: f64,
    largest: f64,
}

fn distance(a: Ray, b: Ray) -> f64 {
    (a + -b).energy()
}

#[derive(Clone, Copy)]
struct Trial {
    layout: Layout,
    dose: f64,
    peer_scale: f64,
    probe: f64,
    control: &'static str,
}
fn run(t: Trial, trace: bool) -> (Comparison, World, World) {
    let (mut d, mut n) = (World::default(), World::default());
    let mut r = Comparison::default();
    for j in 1..=END {
        let front = match j {
            FRESH..=152 => H * 6.,
            155..=164 => V.turn(1.) * 6.,
            172..=179 => -H * 6.,
            _ => DARK,
        };
        let old = if j == 1 { H * t.dose } else { DARK };
        let query = if j == CHANGE {
            H.turn(1.) * t.probe
        } else {
            DARK
        };
        let local = front + query;
        let a = d.step(
            t.layout,
            [local, if t.control == "smooth" { DARK } else { old }],
            [DARK; 2],
            false,
        );
        let other = match t.control {
            "absent" => [DARK; 2],
            "old_only" => [DARK, old],
            _ => [front * t.peer_scale, old],
        };
        let b = n.step(t.layout, [local, DARK], other, true);
        let (va, vb) = (a.visit, b.visit);
        let (x, y) = (va.difference, vb.difference);
        let u = distance(x, y);
        let v = distance(va.sum, vb.sum);
        if x != y {
            r.unequal += 1;
            r.early.get_or_insert(j);
        }
        if x.components().map(f64::to_bits) != y.components().map(f64::to_bits) {
            r.bit_changes += 1;
        }
        if d.eye.motion != n.eye.motion || va.body != vb.body {
            r.body_changes += 1;
        }
        if va.effect() != vb.effect() {
            r.action_changes += 1;
        }
        if va.sum != vb.sum {
            r.sum_changes += 1;
        }
        if va.sum.energy() == vb.sum.energy() {
            r.equal_power += 1;
        }
        if a.q != b.q {
            r.strain_changes += 1;
            r.q_first.get_or_insert(j);
        }
        r.d_actions += va.effect() as usize;
        r.n_actions += vb.effect() as usize;
        r.n_reports += (vb.body.report.energy() > 0.) as usize;
        r.delta += u;
        r.scale += x.energy() + y.energy();
        r.largest = r.largest.max(u.sqrt());
        r.joint += v;
        r.intensity += (va.sum.energy() - vb.sum.energy()).abs();
        r.peer += b.other.energy();
        if j >= FRESH && j + DELAY <= END {
            r.peer_late += b.other.energy();
        }
        if trace {
            print!(
                "{},{},{j},{},{},{},{},{},{},{}",
                t.layout.name(),
                t.probe,
                a.q,
                b.q,
                a.mouth.energy(),
                b.mouth.energy(),
                a.reference.energy(),
                b.reference.energy(),
                b.other.energy()
            );
            for ray in [x, y, va.sum, vb.sum] {
                for f in ray.components() {
                    print!(",{f}");
                }
            }
            println!(
                ",{},{},{},{},{},{},{},{},{}",
                va.load.energy(),
                vb.load.energy(),
                va.effect() as u8,
                vb.effect() as u8,
                va.body.arm(),
                vb.body.arm(),
                (d.eye.motion == n.eye.motion) as u8,
                u,
                v
            );
        }
    }
    (r, d, n)
}

const NOMINAL: Trial = Trial {
    layout: Layout::Replace,
    dose: 12.,
    peer_scale: 1.,
    probe: 0.,
    control: "both",
};

pub fn twins() {
    println!("layout,probe,contact,q_d,q_n,mouth_d,mouth_n,ref_d,ref_n,peer_sent,dx,dy,dz,dw,nx,ny,nz,nw,sx,sy,sz,sw,tx,ty,tz,tw,load_d,load_n,action_d,action_n,arm_d,arm_n,motion_equal,diff_gap,sum_gap");
    for layout in [Layout::Replace, Layout::Keep, Layout::Paired] {
        for probe in [0., 4.] {
            run(
                Trial {
                    layout,
                    probe,
                    ..NOMINAL
                },
                true,
            );
        }
    }
}

pub fn aperture() {
    println!("layout,control,dose,peer_scale,probe,count,first_difference,first_strain,unequal,bit_changes,body_changes,action_changes,sum_changes,equal_power,strain_changes,d_actions,n_actions,n_reports,difference_energy,total_energy,largest,sum_gap,power_gap,other,other_late,input_d,input_n,error");
    for layout in [
        Layout::Replace,
        Layout::Keep,
        Layout::Invert,
        Layout::Paired,
    ] {
        for control in ["both", "smooth", "absent", "old_only"] {
            for dose in [0., 4., 8., 12., 16.] {
                for peer_scale in [1., 1. + 1. / 65536., 0.875] {
                    for probe in [0., 4., -4.] {
                        let (r, d, n) = run(
                            Trial {
                                layout,
                                control,
                                dose,
                                peer_scale,
                                probe,
                            },
                            false,
                        );
                        let first = |v: Option<usize>| v.map(|i| i.to_string()).unwrap_or_default();
                        println!("{},{control},{dose},{peer_scale},{probe},{END},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
                            layout.name(),first(r.early),first(r.q_first),r.unequal,r.bit_changes,r.body_changes,
                            r.action_changes,r.sum_changes,r.equal_power,r.strain_changes,r.d_actions,r.n_actions,r.n_reports,
                            r.delta,r.scale,r.largest,r.joint,r.intensity,r.peer,r.peer_late,d.book.input,n.book.input,d.book.peak.max(n.book.peak));
                    }
                }
            }
        }
    }
}

struct Loop {
    world: World,
    link: Guide,
    book: Audit,
}
impl Loop {
    fn new(length: usize) -> Self {
        Self {
            world: World::default(),
            link: Guide::new(length),
            book: Audit::default(),
        }
    }
    fn energy(&self) -> f64 {
        self.world.energy() + self.link.energy()
    }
    fn step(&mut self, x: Ray, extra: Ray, test: &Listening, other: bool) -> Visit {
        let before = self.energy();
        let (drive, discard) = x.mix(self.link.exit(), test.share);
        let present = if other { x } else { DARK };
        let (independent, unused) = present.mix(DARK, test.share);
        let outside = if other {
            [independent, extra]
        } else {
            [DARK; 2]
        };
        let own = [drive, if other { DARK } else { extra }];
        let sample = self.world.step(Layout::Paired, own, outside, other);
        let visit = sample.visit;
        let mut waste = sample.loss + discard.energy() + unused.energy();
        let launch = if test.connected {
            visit.body.report
        } else {
            waste += visit.body.report.energy();
            DARK
        };
        self.link.advance(launch);
        self.book.book(
            before,
            x.energy() + extra.energy() + present.energy(),
            self.energy(),
            waste,
        );
        visit
    }
}

struct Listening {
    share: f64,
    connected: bool,
}

pub fn asking() {
    println!("shape,drive,link,share,connected,first_report,first_difference,first_action_difference,unequal,actions,arm_changes,energy_d,energy_n,gap,peak,error");
    for shape in ["turn", "line"] {
        for drive in [1., 2., 4., 6., 8., 12., 16.] {
            for length in [1, 3, 13, 34] {
                for share in [0.125, 0.5, 0.875] {
                    for connected in [false, true] {
                        let test = Listening { share, connected };
                        let (mut d, mut n) = (Loop::new(length), Loop::new(length));
                        let (mut start, mut fork, mut act) = (None, None, None);
                        let (mut diff, mut actions, mut arms) = (0, 0, 0);
                        let (mut ed, mut en, mut gap, mut peak) = (0., 0., 0., 0f64);
                        for j in 1..=END {
                            let x = match j {
                                FRESH..=152 => H,
                                155..=164 => {
                                    if shape == "turn" {
                                        V.turn(1.)
                                    } else {
                                        H
                                    }
                                }
                                172..=179 => -H,
                                _ => DARK,
                            } * drive;
                            let old = if j == 1 { H * 12. } else { DARK };
                            let a = d.step(x, old, &test, false);
                            let b = n.step(x, old, &test, true);
                            if a.body.report != DARK || b.body.report != DARK {
                                start.get_or_insert(j);
                            }
                            if a.difference != b.difference {
                                diff += 1;
                                fork.get_or_insert(j);
                            }
                            if a.effect() != b.effect() {
                                actions += 1;
                                act.get_or_insert(j);
                            }
                            arms += (a.body.arm() != b.body.arm()) as usize;
                            ed += a.body.report.energy();
                            en += b.body.report.energy();
                            let delta = distance(a.difference, b.difference);
                            gap += delta;
                            peak = peak.max(delta.sqrt());
                        }
                        let field = |v: Option<usize>| v.map(|i| i.to_string()).unwrap_or_default();
                        println!("{shape},{drive},{length},{share},{},{},{},{},{diff},{actions},{arms},{ed},{en},{gap},{peak},{}",connected as u8,field(start),field(fork),field(act),n.book.peak.max(d.book.peak));
                    }
                }
            }
        }
    }
}
