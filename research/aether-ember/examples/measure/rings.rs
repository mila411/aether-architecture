//! Supplied-wave controls and autonomous illumination. No measurement here
//! changes an ongoing experiment. Each late probe spends a disposable copy.
use aether_ember::{transport::UNIT, trio::Trio};
use aether_undertone::{apparatus::*, Chain};
use std::{
    fs::File,
    io::{BufWriter, Write},
    path::Path,
};

const CONTROL: usize = SPAN + 983_040;
const HORIZON: usize = 2_500_000;
const NIGHT: usize = 32768;
const FLOOR: f64 = 1e-7;
const MARGIN: f64 = 1e-6 * PEAK * PEAK / 4.;

type Out = BufWriter<File>;
struct Tables {
    orbits: Out,
    stays: Out,
    triples: Out,
    tail: Out,
}
impl Tables {
    fn new(root: &Path, prefix: &str) -> Self {
        let table = |name: &str, head: &str| {
            let f = File::create_new(root.join(format!("{prefix}{name}.csv"))).unwrap();
            let mut w = BufWriter::new(f);
            writeln!(w, "{head}").unwrap();
            w
        };
        Self{
            orbits:table("orbits","case,stage,end,p0,p1,p2,leader,visible"),
            stays:table("stays","case,stage,width,windows,visible,clear,changes,long_stays,returns,min_return,max_return,longest"),
            triples:table("triples","case,first,last,spent_a,spent_b,spent_c,end,last_lamp,last_port,below,initial,input,exported,stored,error"),
            tail:table("tail","case,after,source_mobile,ring_mobile,source_heat,ring_heat,incident,emitted,probe_change,cold_difference,error"),
        }
    }
    fn finish(&mut self) {
        for w in [
            &mut self.orbits,
            &mut self.stays,
            &mut self.triples,
            &mut self.tail,
        ] {
            w.flush().unwrap();
        }
    }
}

fn energy(p: [f64; 3]) -> f64 {
    p.into_iter().map(|x| x * x).sum()
}
fn add(sum: &mut [f64; 3], q: [f64; 3]) {
    for (s, x) in sum.iter_mut().zip(q) {
        *s += x * x;
    }
}

pub(super) fn prepare(gap: usize) -> Chain {
    let mut m = Chain::cold(specimen()).unwrap();
    if gap != 0 {
        let mut net = 0.;
        for k in 0..EXPOSURE {
            let x = if k == 0 || k == gap {
                FIELD * std::f64::consts::FRAC_1_SQRT_2
            } else {
                0.
            };
            let out = reflect(&mut m, x).unwrap();
            net += x * x - out.light.left.powi(2) - out.cooled;
        }
        assert!((net - m.stock().total()).abs() < 1e-12);
    }
    m
}

#[derive(Default)]
struct Count {
    width: usize,
    power: [f64; 3],
    n: usize,
    windows: usize,
    visible: usize,
    clear: usize,
    changes: usize,
    previous: Option<usize>,
    duration: usize,
    longest: usize,
    stays: usize,
    // At each sustained stay, count a return if both other outlets
    // have sustained a lead since the previous such stay here.
    seen: [Option<usize>; 3],
    returns: Vec<usize>,
}
impl Count {
    fn new(width: usize) -> Self {
        Self {
            width,
            ..Default::default()
        }
    }
    fn close(&mut self, end: usize) {
        self.longest = self.longest.max(self.duration);
        if self.duration >= 2048 {
            let i = self.previous.unwrap();
            let start = end - self.duration;
            if let Some(old) = self.seen[i] {
                if (0..3).all(|j| j == i || self.seen[j] > Some(old)) {
                    self.returns.push(start - old);
                }
            }
            self.seen[i] = Some(start);
            self.stays += 1;
        }
        self.duration = 0;
    }
    fn step(&mut self, label: &str, stage: &str, k: usize, ports: [f64; 3], out: &mut Out) {
        self.n += 1;
        add(&mut self.power, ports);
        if self.n != self.width {
            return;
        }
        self.windows += 1;
        let p = self.power;
        let lead =
            (0..3).find(|&i| (0..3).all(|j| j == i || p[i] - p[j] > MARGIN * self.width as f64));
        let bright = p.iter().sum::<f64>() > FLOOR * self.width as f64;
        if self.width == 240 {
            let [a, b, c] = p;
            let id = lead.map_or_else(String::new, |i| i.to_string());
            writeln!(
                out,
                "{label},{stage},{k},{a:.14e},{b:.14e},{c:.14e},{id},{bright}"
            )
            .unwrap();
        }
        self.visible += usize::from(bright);
        let selected = lead.filter(|_| bright);
        if self.previous != selected {
            self.close(k - self.width);
            if self.previous.is_some() && selected.is_some() {
                self.changes += 1;
            }
            self.previous = selected;
        }
        if selected.is_some() {
            self.duration += self.width;
            self.clear += 1;
        }
        self.n = 0;
        self.power = [0.; 3];
    }
    fn finish(&mut self, label: &str, stage: &str, end: usize, out: &mut Out) {
        self.close(end - self.n);
        let lo = self.returns.iter().min().copied().unwrap_or(0);
        let hi = self.returns.iter().max().copied().unwrap_or(0);
        writeln!(
            out,
            "{label},{stage},{},{},{},{},{},{},{},{lo},{hi},{}",
            self.width,
            self.windows,
            self.visible,
            self.clear,
            self.changes,
            self.stays,
            self.returns.len(),
            self.longest
        )
        .unwrap();
        *self = Self::new(self.width);
    }
}

fn probe(ring: &Ring) -> [f64; 2] {
    let mut a = ring.clone();
    let mut b = ring.clone();
    let mut cold = Ring::close(vec![prepare(0); 3], 12, 0.25).unwrap();
    let mut effect = 0.;
    let mut difference = 0.;
    for k in 0..512 {
        let probe = if k == 0 { [0.1; 3] } else { [0.; 3] };
        let mut x = [0.; 3];
        let mut y = x;
        let mut z = x;
        a.step(&probe, &mut x).unwrap();
        b.step(&[0.; 3], &mut y).unwrap();
        cold.step(&probe, &mut z).unwrap();
        let delta = std::array::from_fn(|i| x[i] - y[i]);
        effect += energy(delta);
        difference += energy(std::array::from_fn(|i| delta[i] - z[i]));
    }
    [effect, difference]
}

use aether_ember::junction::Pair;
trait Supply {
    fn output(&mut self) -> [f64; 3];
    fn spent(&self) -> [u64; 3];
    fn mobile(&self) -> f64;
    fn heat(&self) -> f64;
    fn stored(&self) -> f64;
    fn exports(&self) -> f64;
    fn count(&self) -> usize;
}
impl Supply for Trio {
    fn output(&mut self) -> [f64; 3] {
        self.receive().unwrap()
    }
    fn spent(&self) -> [u64; 3] {
        self.spent.map(Option::unwrap_or_default)
    }
    fn mobile(&self) -> f64 {
        self.mobile()
    }
    fn heat(&self) -> f64 {
        self.heat()
    }
    fn stored(&self) -> f64 {
        self.stored()
    }
    fn exports(&self) -> f64 {
        self.exported
    }
    fn count(&self) -> usize {
        3
    }
}
struct Split {
    pair: Pair,
    split: f64,
    unused: f64,
}
impl Supply for Split {
    fn output(&mut self) -> [f64; 3] {
        let b = self.pair.receive().unwrap();
        self.unused += b.dark * b.dark + (1. - self.split * self.split) * b.bright * b.bright;
        [b.bright * self.split / 3_f64.sqrt(); 3]
    }
    fn spent(&self) -> [u64; 3] {
        let [a, b] = self.pair.spent.map(Option::unwrap_or_default);
        [a, b, 0]
    }
    fn mobile(&self) -> f64 {
        self.pair.mobile()
    }
    fn heat(&self) -> f64 {
        self.pair.heat()
    }
    fn stored(&self) -> f64 {
        self.pair.stored()
    }
    fn exports(&self) -> f64 {
        self.pair.exported + self.unused
    }
    fn count(&self) -> usize {
        2
    }
}
fn run_case<S: Supply>(out: &mut Tables, name: &str, gaps: [usize; 3], mut sources: Option<S>) {
    let mut lines = gaps.map(prepare);
    let initial = lines.iter().map(|m| m.stock().total()).sum::<f64>()
        + sources.as_ref().map_or(0., Supply::stored);
    let mut spent = [0; 3];
    let control = sources.is_none().then(single_lamp);
    let mut incoming = 0.;
    let mut exported = 0.;
    let receive = |k: usize, sources: &mut Option<S>, incoming: &mut f64| {
        if let Some(s) = sources {
            s.output()
        } else if k <= CONTROL {
            let x = control.as_ref().unwrap()[(k - 1) % PERIOD];
            *incoming += 3. * x * x;
            [x; 3]
        } else {
            [0.; 3]
        }
    };
    for k in 1..=SPAN {
        for (m, x) in lines
            .iter_mut()
            .zip(receive(k, &mut sources, &mut incoming))
        {
            let out = reflect(m, x).unwrap();
            exported += out.cooled + out.light.left.powi(2);
        }
    }
    let mut rig = Ring::close(lines.into(), 12, 0.25).unwrap();
    let mut windows = [240, 479, 721].map(Count::new);
    let mut first = 0;
    let mut last = 0;
    let mut last_lamp = 0;
    let mut last_port = 0;
    let mut below = 0;
    let mut end = SPAN;
    let mut stage = "fed";
    let mut discharged = f64::INFINITY;
    for k in SPAN + 1..=HORIZON {
        let x = receive(k, &mut sources, &mut incoming);
        let mut p = [0.; 3];
        exported += rig.step(&x, &mut p).unwrap() + energy(p);
        if energy(x) > FLOOR {
            last_lamp = k;
        }
        if energy(p) > FLOOR {
            last_port = k;
        }
        for w in &mut windows {
            w.step(name, stage, k, p, &mut out.orbits);
        }
        end = k;
        if last == 0 {
            if let Some(s) = &sources {
                spent = s.spent();
            } else if k == CONTROL {
                spent = [k as u64 * UNIT; 3];
            }
            if first == 0 && spent.iter().any(|&t| t > 0) {
                first = k;
                assert_eq!(
                    k as u64,
                    spent
                        .iter()
                        .filter(|&&t| t > 0)
                        .min()
                        .unwrap()
                        .div_ceil(UNIT)
                );
                for w in &mut windows {
                    w.finish(name, stage, k, &mut out.stays);
                }
                stage = "waning";
            }
            if spent[..sources.as_ref().map_or(3, Supply::count)]
                .iter()
                .all(|&t| t > 0)
            {
                if k != first {
                    for w in &mut windows {
                        w.finish(name, stage, k, &mut out.stays);
                    }
                }
                last = k;
                stage = "spent";
            }
        }
        if last > 0 {
            let a = k - last;
            let src = sources.as_ref().map_or(0., Supply::mobile);
            let mobile = rig.mobile();
            let still = src + mobile;
            assert!(still <= discharged * (1. + 1e-12) + 1e-300);
            discharged = still;
            if still < FLOOR && below == 0 {
                below = k;
            }
            if a == 0 || a.is_power_of_two() || a % 128 == 0 && a < 2048 {
                let heat = sources.as_ref().map_or(0., Supply::heat);
                let warmth = rig.stored() - mobile;
                let [effect, cold] = probe(&rig);
                let error = (initial + incoming
                    - exported
                    - sources.as_ref().map_or(0., Supply::exports)
                    - still
                    - heat
                    - warmth)
                    .abs();
                writeln!(out.tail,"{name},{a},{src:.12e},{mobile:.12e},{heat:.12e},{warmth:.12e},{:.12e},{:.12e},{effect:.12e},{cold:.12e},{error:.5e}",energy(x),energy(p)).unwrap();
            }
            if a == NIGHT {
                break;
            }
        }
    }
    for w in &mut windows {
        w.finish(name, stage, end, &mut out.stays);
    }
    let stored = rig.stored() + sources.as_ref().map_or(0., Supply::stored);
    exported += sources.as_ref().map_or(0., Supply::exports);
    let error = (initial + incoming - exported - stored).abs();
    assert!(error < 1e-8 * (1. + initial + incoming));
    let [i, j, h] = spent;
    writeln!(out.triples,"{name},{first},{last},{i},{j},{h},{end},{last_lamp},{last_port},{below},{initial:.12e},{incoming:.12e},{exported:.12e},{stored:.12e},{error:.5e}").unwrap();
}

pub fn run() {
    let root = std::env::args()
        .nth(2)
        .expect("give an empty results directory");
    let mut out = Tables::new(Path::new(&root), "");
    let mixed = [1, 2, 2];
    let equal = [2; 3];
    run_case(&mut out, "old", mixed, None::<Trio>);
    run_case(&mut out, "old_equal", equal, None::<Trio>);
    for (name, histories, work, same, t) in [
        ("mixed", mixed, 128., false, 0.5),
        ("equal", equal, 128., false, 0.5),
        ("cold", [0; 3], 128., false, 0.5),
        ("apart", mixed, 128., false, 0.),
        ("copies", mixed, 128., true, 0.),
        ("identical", equal, 128., true, 0.),
        ("long", mixed, 900., false, 0.5),
    ] {
        run_case(
            &mut out,
            name,
            histories,
            Some(Trio::new(work, same, t).unwrap()),
        );
    }
    out.finish();
}

pub fn joined() {
    let root = std::env::args()
        .nth(2)
        .expect("give an empty results directory");
    let mut out = Tables::new(Path::new(&root), "joint_");
    let mix = [1, 2, 2];
    let split = 0.8201444611715;
    for (name, histories, scale, t) in [
        ("matched", mix, 1.056, split),
        ("symmetric", [2; 3], 1.056, split),
        ("bare", mix, 1.056, 1.),
        ("original", mix, 1., 1.),
        ("power", mix, 1., 0.8261936127362),
        ("less", mix, 1.056, 0.99 * split),
        ("more", mix, 1.056, 1.01 * split),
    ] {
        let supply = Split {
            pair: Pair::new(super::tune::law(scale, 900.), [UNIT; 2]).unwrap(),
            split: t,
            unused: 0.,
        };
        run_case(&mut out, name, histories, Some(supply));
    }
    out.finish();
}
