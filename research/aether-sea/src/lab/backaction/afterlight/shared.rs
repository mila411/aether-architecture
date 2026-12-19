//! No transfer to another world. The first eye stays in place. Only the
//! second counter is new. It has no access to our passive optical audit.
use super::*;
use aether_sea::continuity::local::afterlight::Witness;

struct Scene {
    body: Witness,
    lit: Medium,
    dark: Medium,
    discarded: f64,
}

impl Scene {
    fn new(law: Law, code: &str) -> Result<Self> {
        let mut lit = written(Prep::new(law), code)?;
        let body = capture_in_place(&mut lit)?;
        let before = lit.budget();
        // After the same capture remove only the unabsorbed light on the
        // second branch. Leave the previous force samples in flight.
        let dark = hosts::settled(&lit)?;
        let mut spring = before.mechanical;
        for _ in 0..law.rate / 2 {
            let x = lit.step(&[])?;
            spring += x.work - x.heat;
            let b = lit.budget();
            if (b.light - before.light).abs() > 1e-9
                || (b.activity - 1.).abs() > 1e-9
                || (spring - b.mechanical).abs() > 1e-9
                || b.stored != 0.
            {
                return Err("the half turn before the eye opened lost energy");
            }
        }
        Ok(Self {
            body,
            lit,
            dark,
            discarded: before.light,
        })
    }

    fn observe(&self, light: &str, name: &str, trace: bool) -> Result<Record> {
        self.with_schedule(light, name, trace, Schedule::Live)
    }

    fn with_schedule(
        &self,
        light: &str,
        name: &str,
        trace: bool,
        schedule: Schedule<'_>,
    ) -> Result<Record> {
        let sea = match light {
            "lit" => &self.lit,
            "dark" => &self.dark,
            _ => return Err("choose lit or dark"),
        };
        let plan = Plan {
            cut: match name {
                "on" => Cut::Free,
                "off" => Cut::Quench,
                "erase" => Cut::Reset,
                _ => return Err("choose on, off or erase"),
            },
            wait: 0.5,
            eye: true,
            trace,
            old_light: light == "lit",
            ..Plan::default()
        };
        let mut x = listen_at(self.body.clone(), sea.clone(), plan, schedule, |_| {})?;
        let removed = if light == "lit" { 0. } else { self.discarded };
        x.error = x.error.max((removed - x.removed).abs());
        x.removed = removed;
        if x.error > 1e-9 {
            return Err("the optical cut changed the original payment");
        }
        Ok(x)
    }
}

pub(super) fn measure(code: &str, light: &str, response: &str) -> Result<Record> {
    Scene::new(Law::default(), code)?.observe(light, response, false)
}

pub(super) fn run() -> Result {
    println!("case,n,rate,code,source,captured,discarded,background,heat,bound,emitted,flying,received,new_flying,new_received,gap,first,new_first,open,reopen,limited,err_budget,err_spring,{HEADER},r1,r2,r3,r4,r5,r6,r7,r8");
    for (n, lag) in hosts::MESHES {
        let law = hosts::mesh(n, lag);
        let rate = law.rate;
        for code in ALL {
            let scene = Scene::new(law, code)?;
            for case in ["lit", "dark"] {
                for source in ["on", "erase", "off"] {
                    let x = scene.observe(case, source, true)?;
                    let a = x.end;
                    println!("{case},{n},{rate},{code},{source},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{},{},{},{},{},{},{:.5e},{:.5e},{},{}",
                        x.captured,x.removed,x.background,a.heat,a.bound,a.emitted,a.flying,a.received,
                        x.new_flying,x.returned.iter().sum::<f64>(),x.gap,step(x.first),step(x.new_first),x.open,x.reopen,
                        x.limited,x.error,x.spring_error,tape_csv(x.tape),tape_csv(x.returned));
                }
            }
        }
    }
    Ok(())
}

/// Cross the radiating port with each of the two live shutter schedules.
/// The same real absorption feeds back into the motion in all four runs.
pub(super) fn gates() -> Result {
    println!("n,rate,code,source,gate,exposure,open,emitted,flying,received,new_flying,new_received,limited,err_budget,err_spring,{HEADER}");
    for (n, lag) in hosts::MESHES {
        let law = hosts::mesh(n, lag);
        let rate = law.rate;
        for code in ALL {
            let scene = Scene::new(law, code)?;
            for (gate, other) in [("on", "off"), ("off", "on")] {
                let mut steps = Vec::new();
                let live = scene.with_schedule("lit", gate, true, Schedule::Save(&mut steps))?;
                let crossed =
                    scene.with_schedule("lit", other, true, Schedule::Prescribe(&steps))?;
                for (source, x) in [(gate, live), (other, crossed)] {
                    let a = x.end;
                    println!("{n},{rate},{code},{source},{gate},{:.16e},{},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{},{:.5e},{:.5e},{}",
                        x.exposure,x.open,a.emitted,a.flying,a.received,x.new_flying,x.returned.iter().sum::<f64>(),
                        x.limited,x.error,x.spring_error,tape_csv(x.tape));
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn self_replay_uses_the_actual_cellwise_openings() -> Result {
        let law = hosts::mesh(120, 1);
        let scene = Scene::new(law, "0+")?;
        let mut steps = Vec::new();
        let live = scene.with_schedule("lit", "on", true, Schedule::Save(&mut steps))?;
        assert_eq!(steps.len(), 4 * law.rate);
        let replay = scene.with_schedule("lit", "on", true, Schedule::Prescribe(&steps))?;
        assert_eq!(live.tape, replay.tape);
        assert_eq!(live.returned, replay.returned);
        assert_eq!(live.exposure, replay.exposure);
        assert!(scene
            .with_schedule("lit", "on", true, Schedule::Prescribe(&steps[1..]))
            .is_err());
        Ok(())
    }

    #[test]
    fn an_independent_audit_never_changes_the_ordinary_record() -> Result {
        let scene = Scene::new(Law::default(), "+-")?;
        for case in ["lit", "dark"] {
            for source in ["on", "off", "erase"] {
                let a = scene.observe(case, source, true)?;
                let b = scene.observe(case, source, false)?;
                assert_eq!(a.tape, b.tape);
                assert_eq!(a.end.flying, b.end.flying);
                assert_eq!(a.spring, b.spring);
                if source == "off" {
                    assert_eq!(a.returned, [0.; BINS]);
                } else {
                    assert!(a.new_first.is_some_and(|k| k >= a.gap));
                }
                if case == "dark" {
                    assert_eq!(a.returned, a.tape);
                }
            }
        }
        Ok(())
    }
}
