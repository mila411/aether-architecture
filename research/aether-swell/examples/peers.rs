//! Process comparisons. Only amplitudes, paired powers or W cross
//! the corresponding interface. The outer driver can omit or repeat
//! deliveries and records those alterations separately.
use aether_ebb::{Standby, Stroke};
use aether_swell::{
    ellipse::{Arm, Orbit},
    enclosure::{prove, Region::*},
    interface::{
        presence, turns,
        Reader::{Contrast, Order},
    },
    loop_line::{
        Loop,
        Shape::{Double, Single},
        CONTRAST,
    },
    shaft::Route::*,
    tap::{
        Tap::{Calibrated, Mixed, Proportional, Quartic},
        Train,
    },
};
use aether_weft::gaps::Onset;
use std::{
    f64::consts::{PI, TAU},
    io::Write,
    process::{Command, Stdio},
};

fn execute(name: &str, args: &[&str], input: &str) -> String {
    let mut file = std::env::current_exe().unwrap();
    file.pop();
    file.pop();
    file.push(format!("{name}{}", std::env::consts::EXE_SUFFIX));
    let mut child = Command::new(file)
        .args(args)
        .env_clear()
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    assert!(input.len() <= 4096);
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success() && output.stderr.is_empty());
    String::from_utf8(output.stdout).unwrap()
}
fn record(x: &str) -> String {
    if x.is_empty() {
        "none".into()
    } else {
        x.lines().collect::<Vec<_>>().join(" ")
    }
}
pub fn rises(native: bool) {
    println!("case,samples,zeros,prelit,rises,delivered,verdict");
    let ring = Loop::new(3).unwrap();
    for (name, shape, prelit, copy) in [
        ("one", Single, false, 1),
        ("two", Double, false, 1),
        ("prelit", Double, true, 1),
        ("shallow", Single, false, 1),
        ("zero", Single, false, 1),
        ("omitted_zero", Single, false, 1),
        ("repeat", Single, false, 2),
        ("drop", Double, false, 0),
    ] {
        let levels = match name {
            "shallow" => "1\n1e-100\n1\n".to_owned(),
            "zero" => "1\n0\n1\n".to_owned(),
            "omitted_zero" => "1\n1\n".to_owned(),
            _ if native => execute(
                "swell",
                &["wave", if shape == Single { "one" } else { "two" }, "0.375"],
                "",
            ),
            _ => (0..=192)
                .map(|j| {
                    let x = ring.at(shape, CONTRAST, TAU * f64::from(j) / 64.).unwrap();
                    format!("{:.12}\n", x.velocity)
                })
                .collect(),
        };
        let projected: String = levels
            .lines()
            .map(|r| format!("{}\n", presence(r.parse().unwrap()).unwrap()))
            .collect();
        if native {
            assert_eq!(projected, execute("swell", &["presence"], &levels))
        }
        let all = if prelit {
            format!("2\n{projected}")
        } else {
            projected.clone()
        };
        let mut reader = Onset::default();
        let edges: String = all
            .lines()
            .filter_map(|s| reader.sample(s.parse().unwrap()).unwrap())
            .map(|v| format!("{v}\n"))
            .collect();
        if native {
            assert_eq!(edges, execute("weft", &["rises"], &all))
        }
        let current = edges
            .lines()
            .skip(usize::from(prelit))
            .map(|v| format!("{v}\n"))
            .collect::<String>();
        let sent = current.repeat(copy);
        use aether_weft::gaps::{Memory, Record};
        let mut m = Memory::default();
        let report: String = sent
            .lines()
            .map(|s| {
                m = m.hear(Record::Rise, s.parse().unwrap()).unwrap();
                format!("{}\n", m.verdict())
            })
            .collect();
        if native {
            assert_eq!(report, execute("weft", &["gaps", "rises"], &sent))
        }
        println!(
            "{name},{},{},{prelit},{},{},{}",
            levels.lines().count(),
            projected.lines().filter(|s| *s == "0").count(),
            record(&current),
            record(&sent),
            record(&report)
        );
    }
}
pub fn meters(native: bool) {
    println!("shape,instrument,parameter,age,left,right,reader,reply");
    for (shape, word) in [(Single, "one"), (Double, "two")] {
        let row = |instrument: &str,
                   p: f64,
                   t: f64,
                   r: [f64; 2],
                   reader: aether_swell::interface::Reader,
                   args: &[&str]| {
            let verdict = reader.read(r).unwrap();
            if native {
                let sent = execute("swell", args, "");
                let expected = format!("{} {}\n", r[0], r[1]);
                assert_eq!(sent, expected);
                let out = execute(
                    "swell",
                    &["read", if reader == Order { "order" } else { "contrast" }],
                    &sent,
                );
                assert_eq!(out, format!("{verdict}\n"));
            }
            println!(
                "{word},{instrument},{p},{t},{:.14},{:.14},{reader:?},{verdict}",
                r[0], r[1]
            );
        };
        for (name, tap, c, tau, t, reader) in [
            ("quartic", Quartic, CONTRAST, 256., 512., Contrast),
            ("proportional", Proportional, CONTRAST, 256., 512., Contrast),
            ("mixed", Mixed, CONTRAST, 256., 512., Contrast),
            ("quartic", Quartic, 0.2, 256., 2000., Contrast),
            ("calibrated", Calibrated, CONTRAST, 1., 0.4, Order),
        ] {
            let r = Train::new(shape, c, tap, 1., tau)
                .unwrap()
                .cold(0.6, t)
                .unwrap()
                .rates;
            row(
                name,
                c,
                t,
                r,
                reader,
                &[
                    "sense",
                    name,
                    word,
                    &c.to_string(),
                    "1",
                    &tau.to_string(),
                    "0.6",
                    &t.to_string(),
                ],
            );
        }
        for (l, t) in [(PI / 3., 0.5), (PI / 3., 4.), (PI / 3., 120.), (PI, 4.)] {
            let r = Orbit::new(shape, 0.75, l, Arm::Empty)
                .unwrap()
                .at(t)
                .unwrap()
                .outputs();
            row(
                "steer",
                l,
                t,
                r,
                Order,
                &[
                    "steer",
                    word,
                    "0.75",
                    &l.to_string(),
                    "empty",
                    &t.to_string(),
                ],
            );
        }
    }
}

pub fn standby(native: bool) {
    println!("region,route,transport,first,second,physical,delivered,reply");
    for region in [Nominal, Box, Weak, Heavy, Long] {
        let c = prove(region, 512).unwrap();
        let label = format!("{region:?}").to_lowercase();
        for route in [Coupled, Locked, Diverted] {
            let path = format!("{route:?}").to_lowercase();
            let [a, b] = turns(c, route).unwrap();
            let marks = "W\n".repeat((a + b) as usize);
            if native {
                assert_eq!(marks, execute("swell", &["work", &path, &label], ""))
            }
            for transport in ["faithful", "repeat", "drop_last"] {
                let sent = match transport {
                    "repeat" => marks.repeat(2),
                    "drop_last" => marks.strip_suffix("W\n").unwrap_or("").to_string(),
                    _ => marks.clone(),
                };
                let mut node = Standby::new(None).unwrap();
                let out: String = sent
                    .lines()
                    .map(|_| format!("{}\n", node.receive(Stroke::Work)))
                    .collect();
                if native {
                    assert_eq!(out, execute("ebb", &["standby", "never"], &sent))
                }
                println!(
                    "{label},{path},{transport},{a},{b},{},{},{}",
                    record(&marks),
                    record(&sent),
                    record(&out)
                )
            }
        }
    }
}
