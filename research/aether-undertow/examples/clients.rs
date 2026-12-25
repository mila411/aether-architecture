//! Hand only the powered letters to the Ebb client. On a separate pipe,
//! hand only the instantaneous angular sheet to a new evolution process.
use crate::contact::{cases, show};
use aether_ebb::{Standby, Stroke};
use aether_undertow::{
    Launch::{self, *},
    Mouth, Sheet,
};
use std::{
    io::{BufRead, BufReader, Write},
    process::{Command, Stdio},
};

fn executable(name: &str) -> Command {
    let mut path = std::env::current_exe().unwrap();
    path.pop();
    path.pop();
    path.push(format!("{name}{}", std::env::consts::EXE_SUFFIX));
    Command::new(path)
}

fn native(deadline: &str, wire: &str) -> String {
    let mut client = executable("ebb")
        .args(["standby", deadline])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut pipe = client.stdin.take().unwrap();
    let mut reader = BufReader::new(client.stdout.take().unwrap());
    let mut out = vec![];
    for c in wire.chars() {
        writeln!(pipe, "{c}").unwrap();
        pipe.flush().unwrap();
        let mut line = String::new();
        assert!(reader.read_line(&mut line).unwrap() > 0);
        out.push(line.trim().to_owned());
    }
    drop(pipe);
    assert!(client.wait().unwrap().success());
    assert_eq!(reader.read_line(&mut String::new()).unwrap(), 0);
    out.join(".")
}

fn local(deadline: &str, wire: &str) -> String {
    let mut s = Standby::new(deadline.parse().ok()).unwrap();
    wire.chars()
        .map(|v| {
            s.receive(match v {
                'W' => Stroke::Work,
                'T' => Stroke::Tick,
                _ => unreachable!(),
            })
        })
        .collect::<Vec<_>>()
        .join(".")
}

pub fn wires(child: bool) {
    println!("case,view,rule,wire,replies,copies,originals,duplicates");
    for c in cases() {
        let r = c.contact.run(&c.wave.profile()).unwrap();
        let full = r.wire(c.price).unwrap();
        let mut views = vec![("live", full.as_str())];
        if let Some(i) = full.find('W') {
            if i + 1 < full.len() {
                views.push(("fresh", &full[i + 1..]))
            }
        }
        for (view, wire) in views {
            for rule in ["1", "2", "never"] {
                let a = if child {
                    native(rule, wire)
                } else {
                    local(rule, wire)
                };
                let count = |s: &str| a.split('.').filter(|&e| e == s).count();
                println!(
                    "{},{view},{rule},{},{},{},{},{}",
                    c.name,
                    show(wire),
                    show(&a),
                    count("copy"),
                    count("original"),
                    count("duplicate")
                )
            }
        }
    }
}

fn restart(l: Launch, x: f64, s: f64, uniform: bool) -> [f64; 6] {
    let sheet = executable("undertow")
        .args(["capture", &format!("{l:?}")])
        .output()
        .unwrap();
    assert!(sheet.status.success() && sheet.stderr.is_empty());
    let mut command = executable("undertow");
    command.args(["resume", &x.to_string(), &s.to_string()]);
    if uniform {
        command.arg("0");
    }
    let mut peer = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    peer.stdin.take().unwrap().write_all(&sheet.stdout).unwrap();
    let out = peer.wait_with_output().unwrap();
    assert!(out.status.success());
    let result = String::from_utf8(out.stdout).unwrap();
    let mut lines = result.lines();
    assert_eq!(
        lines.next(),
        Some("light,flux,optical,internal,total,energy_flux")
    );
    let row = lines
        .next()
        .unwrap()
        .split(',')
        .map(|n| n.parse::<f64>().unwrap())
        .collect::<Vec<_>>();
    assert!(lines.next().is_none());
    row.try_into().unwrap()
}

pub fn passages(child: bool) {
    println!("launch,x,flight,sheet,light,flux,optical,internal,total,energy_flux");
    for l in Launch::ALL {
        let p = l.profile();
        let x = match l {
            A | B => 7.,
            P | Q => 2.,
            _ => 0.,
        };
        for s in [
            0.,
            if x == 7. {
                0.5
            } else if x == 2. {
                2.
            } else {
                4.
            },
        ] {
            for uniform in [false, true] {
                let sheet = Sheet::capture(&p);
                let (name, sheet) = if uniform {
                    ("column", sheet.repeat_column(0))
                } else {
                    ("intact", sheet)
                };
                let a = sheet.fly(x, s);
                let data = if child {
                    restart(l, x, s, uniform)
                } else {
                    [
                        a.light,
                        a.flux,
                        a.optical(),
                        a.internal(),
                        a.energy,
                        a.energy_flux,
                    ]
                };
                print!("{l:?},{x},{s},{name}");
                for v in data {
                    print!(",{v:.15}")
                }
                println!();
            }
        }
    }
}

pub fn twins() {
    let m = Mouth {
        x: 0.,
        tick: Some(0.55),
        work: 0.125,
    };
    let [s, d] = [S.profile(), D.profile()];
    println!("age,sites,s_at_port,d_at_port,clear_gap,clock_gap,load_gap,channel_energy_gap,clock_flux_gap,clear_flux_gap");
    for i in 0..=128 {
        let t = i as f64 / 8.;
        let mut max = [0_f64; 6];
        for j in 0..=80 {
            let x = j as f64 / 5.;
            let (a, b) = (m.channels(&s, x, t).unwrap(), m.channels(&d, x, t).unwrap());
            for k in 0..3 {
                max[k] = max[k].max((a[k].light - b[k].light).abs());
                max[3] = max[3].max((a[k].energy - b[k].energy).abs());
            }
            max[4] = max[4].max((a[1].flux - b[1].flux).abs());
            max[5] = max[5].max((a[0].flux - b[0].flux).abs());
        }
        print!("{t},81,{:.12},{:.12}", s.light(0., t), d.light(0., t));
        for a in max {
            print!(",{a:.12e}")
        }
        println!()
    }
}

pub fn routed() {
    println!(
        "case,age,x,clear,clock,load,light,clear_energy,clock_energy,load_energy,total_energy"
    );
    for c in cases()
        .into_iter()
        .filter(|v| matches!(v.name, "clock" | "repeat" | "single_tick" | "double_peak"))
    {
        let p = c.wave.profile();
        for t in [2., 4., 6., 8., 12., 14., 16.] {
            for j in 0..=32 {
                let x = p.length() * j as f64 / 32.;
                let [a, b, d] = c.contact.channels(&p, x, t).unwrap();
                let r = p.read(x, t);
                print!("{},{t},{x}", c.name);
                for v in [
                    a.light, b.light, d.light, r.light, a.energy, b.energy, d.energy, r.energy,
                ] {
                    print!(",{v:.12}")
                }
                println!()
            }
        }
    }
}

pub fn separation() {
    println!(
        "halvings,flight,age,ideal_gap,corner_gap,direct_gap,sign,distinct_age,port_gap,local_gap"
    );
    let [s, d] = [S.profile(), D.profile()];
    for k in 1..=54 {
        let h = 2_f64.powi(-k);
        let t = 8. + h;
        let expect = 8. * h.powi(5) / (15. * t * t);
        let value = d.optical(t) - s.optical(t);
        let sign = if value > 0. {
            "positive"
        } else if value < 0. {
            "negative"
        } else {
            "zero"
        };
        println!(
            "{k},{h:.14e},{t:.17},{expect:.14e},{:.14e},{value:.14e},{sign},{},{:.15e},{:.15e}",
            d.gap_after_dark(&s, h).unwrap(),
            u8::from(t > 8.),
            s.light(0., t) - d.light(0., t),
            s.light(3., t) - d.light(3., t)
        )
    }
}
