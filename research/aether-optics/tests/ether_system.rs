//! End-to-end behaviour, including the operating system process boundary.
use aether_optics::ether::{
    recorder::{Recorder, Side, PERIOD, READ, SETTLE, STEP, WRITE},
    relay::{self, Axis},
    ring, Amplifier, Cell, World,
};
use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};

type Check = Result<(), &'static str>;

#[test]
fn crossing_is_dark_but_its_neighbours_can_write_it() -> Check {
    let k = Recorder::material();
    let mut outcomes = Vec::new();
    for sign in [-1., 1.] {
        let mut w = World::new([PERIOD, 1, 1], 1., k, |_| Cell::rotating(1., 0.5).unwrap())?;
        let m = PERIOD / 2;
        w.intervene(|[x, _, _], c| {
            if x == m - 4 {
                c.tip(WRITE)?;
            }
            if x == m + 4 {
                c.tip(sign * WRITE)?;
            }
            Ok(())
        })?;
        let mut peak = 0f64;
        let mut strain = 0f64;
        for _ in 0..48 * 12 {
            w.step(STEP)?;
            let s = w.cells()[m].site;
            peak = peak.max(s.rate.abs()).max(s.q[2].abs());
            strain = strain.max(w.link([m, 0, 0], 0).unwrap().strain.abs());
        }
        outcomes.push((peak, strain, w.cells()[m].disorder));
    }
    let (dark, shear, written) = outcomes[0];
    let (bright, other, unwritten) = outcomes[1];
    assert!(dark < 1e-13 && bright > 1e-3);
    assert!(shear > other && written > 0.95 && unwritten < 0.05);
    Ok(())
}

#[test]
fn no_hidden_word_survives_the_removal_of_the_phase() -> Check {
    let mut r = Recorder::new(3)?;
    let fresh = r.world().freeze();
    assert!(r.expose("01X", WRITE).is_err());
    assert!(r.expose("01", WRITE).is_err());
    assert!(r.read_with_step(Side::Left, READ, 0.).is_err());
    assert_eq!(fresh, r.world().freeze());
    r.expose("1.0", WRITE)?;
    r.advance(SETTLE, STEP)?;
    let before = r.world().freeze();
    assert_eq!(r.read(Side::Left, READ)?.symbols(), "1.0");
    assert_ne!(before, r.world().freeze());
    let mut phase = World::thaw(&before)?;
    let mut minus = phase.clone();
    let base = Cell::rotating(1., 0.5)?;
    phase.intervene(|_, c| {
        *c = Cell {
            disorder: c.disorder,
            ..base
        };
        Ok(())
    })?;
    minus.intervene(|_, c| {
        c.disorder = 0.;
        Ok(())
    })?;
    assert_eq!(
        Recorder::resume(phase)?.read(Side::Right, READ)?.symbols(),
        "1.0"
    );
    assert_eq!(
        Recorder::resume(minus)?.read(Side::Left, READ)?.symbols(),
        "???"
    );
    let mut swapped = World::thaw(&before)?;
    let prev = swapped.clone();
    swapped.intervene(|[x, _, _], c| {
        match x / PERIOD {
            1 => c.disorder = prev.cells()[x + PERIOD].disorder,
            2 => c.disorder = prev.cells()[x - PERIOD].disorder,
            _ => {}
        }
        Ok(())
    })?;
    assert_eq!(
        Recorder::resume(swapped)?.read(Side::Left, READ)?.symbols(),
        "0.1"
    );
    Ok(())
}

#[test]
fn four_identical_relays_only_turn_at_their_own_site() -> Check {
    let mut w = relay::prepare(relay::SIDE, Recorder::material(), Axis::X, relay::WRITER)?;
    // Use the recorded field on an otherwise fresh set of dials.
    w.advance(24 * 12, STEP)?;
    let base = Cell::rotating(1., 0.5)?;
    w.intervene(|_, c| {
        *c = Cell {
            disorder: c.disorder,
            ..base
        };
        Ok(())
    })?;
    let mut other = World::new(w.shape(), 1., w.law(), |[x, y, _]| {
        *w.at([y, x, 0]).unwrap()
    })?;
    let mut passive = w.clone();
    let mut gone = w.clone();
    gone.intervene(|_, c| {
        c.disorder = 0.;
        Ok(())
    })?;
    let a = relay::interrogate(&mut w, relay::PROBE, relay::RETURN, STEP)?;
    let b = relay::interrogate(&mut other, relay::PROBE, relay::RETURN, STEP)?;
    let c = relay::interrogate(&mut passive, relay::PROBE, 0., STEP)?;
    let d = relay::interrogate(&mut gone, relay::PROBE, relay::RETURN, STEP)?;
    assert_eq!(a.fired, [true, true, false, false]);
    assert_eq!(b.fired, [false, false, true, true]);
    assert_eq!(c.fired, [false; 4]);
    assert_eq!(d.fired, [false; 4]);
    assert!(a.peaks[2][2] > a.peaks[2][0] && a.peaks[2][2] > 5. * c.peaks[2][2]);
    assert!((a.peaks[2][2] - b.peaks[2][0]).abs() < 1e-12);
    Ok(())
}

#[test]
fn broken_transfer_commits_nothing() -> Check {
    let mut w = relay::prepare(25, Recorder::material(), Axis::X, relay::WRITER)?;
    w.step(STEP)?;
    let state = w.freeze();
    let mut disconnected = [(io::sink(), io::empty()), (io::sink(), io::empty())];
    assert!(ring::advance(&mut w, &mut disconnected, 10, STEP).is_err());
    assert!(ring::serve(io::empty(), io::sink()).is_err());
    assert_eq!(state, w.freeze());
    assert_eq!(w.time(), STEP);
    Ok(())
}

const EXE: &str = env!("CARGO_BIN_EXE_ether");
struct File(PathBuf);

impl File {
    fn new(id: &str) -> Self {
        let name = format!("ether-{}-{id}", std::process::id());
        let dir = std::env::temp_dir().join(name);
        fs::create_dir(&dir).unwrap();
        Self(dir.join("material"))
    }

    fn call(&self, cmd: &str, args: &[&str], ok: bool) -> String {
        let out = Command::new(EXE)
            .arg(cmd)
            .arg(&self.0)
            .args(args)
            .output()
            .unwrap();
        assert_eq!(
            out.status.success(),
            ok,
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap()
    }
    fn bytes(&self) -> Vec<u8> {
        fs::read(&self.0).unwrap()
    }
}

impl Drop for File {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
        let _ = fs::remove_dir(self.0.parent().unwrap());
    }
}

#[test]
fn uneven_process_cuts_are_invisible_in_one_two_and_three_dimensions() -> Check {
    for (n, dims) in [[23, 1, 1], [7, 9, 1], [5, 4, 5]].into_iter().enumerate() {
        let k = Recorder::material();
        let mut reference = World::new(dims, 0.75, k, |[x, y, z]| {
            let mut c = Cell::rotating(1., 0.5).unwrap();
            let seed = ((x + 2 * y + 5 * z) as f64).cos();
            c.tip(0.31 * seed).unwrap();
            c.site.w = 0.02 * seed;
            c.heat = 0.03 * seed;
            c.disorder = 0.5 + 0.47 * seed;
            c
        })?;
        let f = File::new(&format!("divide{n}"));
        fs::write(&f.0, reference.freeze()).unwrap();
        for parts in ["3", "2"] {
            reference.advance(17, STEP)?;
            f.call("steps", &["17", parts], true);
            assert_eq!(f.bytes(), reference.freeze());
        }
    }
    Ok(())
}

fn decode(bytes: &[u8], ok: bool) -> String {
    let mut command = Command::new(EXE)
        .arg("decode")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    command.stdin.take().unwrap().write_all(bytes).unwrap();
    let out = command.wait_with_output().unwrap();
    assert_eq!(
        out.status.success(),
        ok,
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn a_fresh_process_can_hear_using_only_dial_records() {
    let f = File::new("reading");
    f.call("write", &["101.0"], true);
    let before = f.bytes();
    f.call("write", &["010.1"], false);
    f.call("heat", &["-100"], false);
    f.call("expose", &["000"], false);
    f.call("steps", &["1", "0"], false);
    f.call("echo", &[], false);
    assert_eq!(before, f.bytes());
    f.call("wait", &["240"], true);
    let after = f.bytes();
    let reading = f.call("listen", &[], true);
    assert_ne!(after, f.bytes());
    drop(f);
    assert_eq!(reading.lines().count(), 1 + 8 * 12);
    assert!(decode(reading.as_bytes(), true).starts_with("heard 101.0 "));
    decode(b"station,turn,tilt\n0,0.125,NaN\n", false);
    decode(b"station,turn,tilt\n0,0.250,1\n", false);
    decode(b"station,turn,tilt\n0,0.125,0.001\n", false);
}

#[test]
fn archived_local_traces_reproduce_the_decisions_without_a_world() {
    let data = include_str!("../../../docs/ether/traces.csv");
    let controls = include_str!("../../../docs/ether/controls.csv");
    for (label, expected) in [
        ("full", "original"),
        ("phase_only", "phase_only"),
        ("no_phase", "no_phase"),
        ("no_probe", "no_probe"),
    ] {
        let mut csv = String::from("station,turn,tilt\n");
        for line in data.lines().skip(1) {
            let (case, row) = line.split_once(',').unwrap();
            if case == label {
                csv.push_str(row);
                csv.push('\n');
            }
        }
        let row = controls
            .lines()
            .skip(1)
            .map(|s| s.split(',').collect::<Vec<_>>())
            .find(|v| v[0] == expected)
            .unwrap();
        let answer = decode(csv.as_bytes(), true);
        assert_eq!(answer.split_whitespace().nth(1), Some(row[3]));
        let gap: f64 = answer.split_whitespace().last().unwrap().parse().unwrap();
        assert!((gap - row[4].parse::<f64>().unwrap()).abs() <= 1e-6 * gap);
    }
}

#[test]
fn rejected_probe_rolls_back_even_the_initial_torque() -> Check {
    let mut w = Recorder::new(1)?.into_world();
    w.intervene(|[x, _, _], c| {
        if x == 2 {
            c.velocity[0] = 6.;
        }
        Ok(())
    })?;
    let before = w.freeze();
    let mut recorder = Recorder::resume(w)?;
    assert!(recorder.read(Side::Left, READ).is_err());
    assert_eq!(recorder.world().freeze(), before);
    assert_eq!(recorder.world().time(), 0.);
    assert_eq!(recorder.world().balance().bath, 0.);
    Ok(())
}

#[test]
fn laboratory_export_samples_the_same_sheet_without_a_probe() -> Check {
    let f = File::new("sheet");
    f.call("cross", &["x"], true);
    f.call("wait", &["24"], true);
    let before = f.bytes();
    let w = World::thaw(&before)?;
    let csv = f.call("field", &[], true);
    assert_eq!(before, f.bytes());
    let mut rows = csv.lines();
    let header = rows.next().unwrap().split(',').collect::<Vec<_>>();
    assert_eq!(header.len(), 38);
    let at = |name| header.iter().position(|&s| s == name).unwrap();
    let mut count = 0;
    for row in rows {
        let values = row
            .split(',')
            .map(|s| s.parse::<f64>().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(values.len(), header.len());
        let point = [count % relay::SIDE, count / relay::SIDE, 0];
        assert_eq!(values[..3], point.map(|i| i as f64));
        let c = w.at(point).unwrap();
        assert_eq!(values[at("soft")], c.disorder);
        assert_eq!(values[at("w")], c.site.w);
        assert_eq!(values[at("temperature")], c.temperature(w.law()));
        assert_eq!(values[at("density")], w.density(point).unwrap());
        assert_eq!(values[at("strain_x")], w.link(point, 0).unwrap().strain);
        assert_eq!(values[at("power_y")], w.link(point, 1).unwrap().power);
        count += 1;
    }
    assert_eq!(count, relay::SIDE.pow(2));
    // The intersection has not yet completed its transition at t=24.
    let centre = w.at([12, 12, 0]).unwrap();
    assert!((0.8..0.85).contains(&centre.disorder));
    assert!(centre.site.w.abs() < 1e-12);
    assert!(w.link([12, 12, 0], 0).unwrap().strain.abs() > 1e-4);
    // Send just the header so the decoder must reject the columns,
    // independently of its input length bound.
    decode(csv.lines().next().unwrap().as_bytes(), false);
    Ok(())
}

#[test]
fn distributed_actuators_need_no_memory_of_the_previous_process() -> Check {
    let f = File::new("amplify");
    f.call("cross", &["y"], true);
    f.call("wait", &["10"], true);
    let initial = f.bytes();
    for args in [
        ["1", "-1"],
        ["1", "NaN"],
        ["1", "10000"],
        ["9999999999", "1"],
    ] {
        f.call("amplify", &args, false);
    }
    assert_eq!(initial, f.bytes());
    let mut w = World::thaw(&initial)?;
    let mut passive = w.clone();
    passive.advance(12, STEP)?;
    f.call("amplify", &["1", "0", "2"], true);
    assert_eq!(passive.freeze(), f.bytes());
    fs::write(&f.0, &initial).unwrap();
    w.advance_with(36, STEP, Amplifier::STANDARD)?;
    f.call("amplify", &["2", "1.4", "3"], true);
    f.call("amplify", &["1"], true);
    assert_eq!(w.freeze(), f.bytes());
    // Removing the apparatus resumes precisely the free equation.
    w.advance(9, STEP)?;
    f.call("steps", &["9", "2"], true);
    assert_eq!(w.freeze(), f.bytes());
    Ok(())
}

#[test]
fn a_sheet_can_relight_without_a_probe_but_a_static_pattern_cannot() -> Check {
    let mut w = relay::prepare(relay::SIDE, Recorder::material(), Axis::X, relay::WRITER)?;
    w.advance(180 * 12, STEP)?;
    let mut quiet = w.clone();
    quiet.intervene(|_, c| {
        c.site.w = 0.;
        c.site.rate = 0.;
        c.site.q[2] = 0.;
        c.site.p[2] = 0.;
        Ok(())
    })?;
    let mut passive = w.clone();
    let before = w.balance();
    let drive = Amplifier::STANDARD;
    const STEPS: usize = 84 * 12;
    quiet.advance_with(STEPS, STEP, drive)?;
    passive.advance(STEPS, STEP)?;
    w.advance_with(STEPS, STEP, drive)?;
    let after = w.balance();
    assert_eq!(quiet.balance().light, 0.);
    assert!(quiet.at([12, 12, 0]).unwrap().disorder > 0.99);
    assert!(passive.balance().light < before.light);
    assert!(after.light > 0.5 && after.spin < 0.6 * before.spin);
    assert!(after.heat > 50. && after.entropy > before.entropy);
    assert!((after.energy() / before.energy() - 1.).abs() < 0.0003);
    assert!(w.cells().iter().all(|c| c.disorder == 1.));
    assert!(w.at([12, 12, 0]).unwrap().site.q[2].abs() < 1e-10);
    Ok(())
}
