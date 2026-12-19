//! A second exchange. Each decision controls another local turn, 2.5
//! revolutions from the first. No messages are passed between stations.
use super::judge::{Judge, VARIATIONS};
use super::medium::{Mesh, FAR};
use super::table::samples;
use super::trace::{Trace, LEN};
use super::trials::{reference, sample, OLD, PROBES};
use super::world::{seeds, Lamp, Past, Verdict, LAMPS};
use super::Result;

fn heading() {
    let h = ["a", "b", "u", "v"]
        .into_iter()
        .flat_map(|arm| (1..=LEN).map(move |i| format!("{arm}{i}")))
        .collect::<Vec<_>>()
        .join(",");
    println!("{h},kind,index,old,n,ticks,a_sent,b_sent,a_score,b_score,a_error,b_error,a_open,b_open,a_done,b_done,a_reply,b_reply,dark,min_spin,work,energy_error,spin_error");
}

struct Talk<'a> {
    p: &'a Past,
    models: &'a [Judge; 2],
    old: f64,
}

impl Talk<'_> {
    fn run(&self, kind: &str, index: usize, lamps: [Lamp; 2], preset: Option<[bool; 2]>) -> Result {
        let local = |k: usize, t: &Trace| -> Result<bool> {
            if let Some(bits) = preset {
                return Ok(bits[k]);
            }
            self.models[k]
                .read(t)
                .map(|r| r.score > 0.5)
                .ok_or("no decision")
        };
        let a = |t: &Trace| local(0, t);
        let b = |t: &Trace| local(1, t);
        let callbacks: [Verdict; 2] = [&a, &b];
        // Normal reports use the same actuators as the first exchange.
        // In the last control each independently changes again on the
        // second exposure, including the delay relative to its own clock.
        let repeat = if let Some(group) = kind.strip_prefix("new_") {
            Some(sample(group, index + 73))
        } else if matches!(kind, "change_a" | "change_b") {
            // Independent validation after choosing the estimator. Exactly
            // one of the two gains changes by 2% of its nominal setting.
            let k = usize::from(kind == "change_b");
            let mut new = lamps;
            let delta = if (index / 2).is_multiple_of(2) {
                0.02
            } else {
                -0.02
            };
            new[k].angle += delta * LAMPS[k].angle;
            Some(new)
        } else {
            None
        };
        let replies = std::array::from_fn(|i| {
            let mut pulse = repeat.unwrap_or(lamps)[i];
            pulse.alarm = 2.5 + repeat.map_or(0., |l| l[i].alarm - LAMPS[i].alarm);
            (callbacks[i], pulse)
        });
        let run = self.p.travel(lamps, Some(replies))?;
        let [x, y] = run.first;
        let [u, v] = run.report.ok_or("no reports")?;
        let [sa, sb] = run.bits.map(u8::from);
        let audit = run.audit;
        if audit.dark != 0. || audit.pre_tilt != 0. {
            return Err("early light leakage");
        }
        if run.completed.iter().max() >= run.reply_steps.iter().min() {
            return Err("a reply overlapped the original readings");
        }
        let ra = self.models[0].read(&x).ok_or("no A record")?;
        let rb = self.models[1].read(&y).ok_or("no B record")?;
        println!(
            concat!(
                "{},{},{},{},{},{},{},{},{},{},{},",
                "{:.12e},{:.12e},{:.12e},{:.12e},{},{},{},{},{},{},",
                "{:.12e},{:.12e},{:.12e},{:.12e},{:.12e}"
            ),
            samples(x),
            samples(y),
            samples(u),
            samples(v),
            kind,
            index,
            self.old,
            self.p.mesh.n,
            self.p.mesh.ticks,
            sa,
            sb,
            ra.score,
            rb.score,
            ra.mismatch,
            rb.mismatch,
            audit.opened[0],
            audit.opened[1],
            run.completed[0],
            run.completed[1],
            run.reply_steps[0],
            run.reply_steps[1],
            audit.dark,
            audit.min_spin,
            audit.release_work,
            audit.energy_drift,
            audit.spin_drift
        );
        Ok(())
    }
}

pub fn run(trial: &str) -> Result {
    let (m, count) = match trial {
        "talk-check" => (Mesh::sheet(81, 8), 1),
        "talk-again-small" | "talk-again-faded" | "talk-verify" | "talk-verify-faded" => {
            (Mesh::sheet(121, 8), 8)
        }
        "talk" | "talk-again" => (Mesh::sheet(193, 12), 16),
        "talk-fine" | "talk-again-fine" => (Mesh::sheet(241, 16), 8),
        "talk-wide" => {
            let mut m = Mesh::sheet(257, 12);
            m.width = Mesh::sheet(193, 12).h() * 257.;
            (m, 4)
        }
        _ => return Err("unknown message trial"),
    };
    let dark = m.grow(&seeds(FAR))?;
    let empty = super::experiment::prepare(m, &dark, FAR, 0., 0.)?;
    let history = if trial.ends_with("-faded") {
        let [_, _, _, outside] = super::experiment::separate(m, &dark, &empty, FAR, true)?;
        outside
    } else {
        super::experiment::prepare(m, &dark, FAR, OLD, 0.)?
    };
    let worlds = [empty, history];
    let mut local = [Vec::new(), Vec::new()];
    for p in &worlds {
        for i in 0..=2 * PROBES {
            let (films, _) = p.go(reference(i))?;
            for k in 0..2 {
                local[k].push(films[k]);
            }
        }
    }
    let models = [
        Judge::new(&local[0], VARIATIONS, LEN)?,
        Judge::new(&local[1], VARIATIONS, LEN)?,
    ];
    heading();
    let bits = |i: usize| [i & 2 != 0, i & 1 != 0];
    let talks = [0, 1].map(|k| Talk {
        p: &worlds[k],
        models: &models,
        old: [0., OLD][k],
    });
    if trial.starts_with("talk-verify") {
        // Append these held-out cases to the corresponding small book.
        // Reuse the earlier reply calibration, with no further fitting.
        for t in &talks {
            for i in 64..64 + count {
                for kind in ["change_a", "change_b"] {
                    t.run(kind, i, sample("gain", i), None)?;
                }
            }
        }
        return Ok(());
    }
    if trial.starts_with("talk-again") {
        // Balance the four response patterns within each known
        // history. The local reader must infer, never look up, the
        // sign sent by its peer on a new exposure.
        for t in &talks {
            for pattern in 0..4 {
                for i in 0..=2 * PROBES {
                    t.run("repeat_cal", i, reference(i), Some(bits(pattern)))?;
                }
            }
        }
        for t in &talks {
            for group in ["gain", "loose"] {
                for i in 48..48 + count {
                    let lamps = sample(group, i);
                    t.run(group, i, lamps, None)?;
                    t.run(
                        if group == "gain" {
                            "new_gain"
                        } else {
                            "new_loose"
                        },
                        i,
                        lamps,
                        None,
                    )?;
                }
            }
        }
        return Ok(());
    }
    for i in 0..4 {
        talks[0].run("code", i, LAMPS, Some(bits(i)))?;
    }
    for t in &talks {
        for g in ["gain", "loose"] {
            // Cross the same perturbed launch with *all four* opinions.
            // A reader guessing that the peer agrees will fail half.
            for i in 32..32 + count.div_ceil(4) {
                for j in 0..4 {
                    t.run(
                        if g == "gain" {
                            "code_gain"
                        } else {
                            "code_loose"
                        },
                        i,
                        sample(g, i),
                        Some(bits(j)),
                    )?;
                }
            }
        }
    }
    for t in &talks {
        for g in ["gain", "loose"] {
            // Fresh settings. The first series uses indices 0..16.
            for i in 16..16 + count {
                t.run(g, i, sample(g, i), None)?;
            }
        }
    }
    if trial == "talk" {
        // Same four independent letters, now turn off the optical
        // coupling. The scores under the original calibration are
        // deliberately out of domain. Only the forced messages matter.
        let mut free = m;
        free.law.coupling = 0.;
        let mut p = Past::start(free, &dark.copy_with(free, |_, s| s)?, FAR, 0., 0.)?;
        p.wait(12 * free.ticks)?;
        let control = Talk {
            p: &p,
            models: &models,
            old: 0.,
        };
        for i in 0..4 {
            control.run("detached", i, LAMPS, Some(bits(i)))?;
        }
    }
    Ok(())
}
