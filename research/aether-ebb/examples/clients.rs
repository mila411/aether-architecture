//! The laboratory exchanges exactly one line in each direction before
//! advancing. The child is never asked to act at EOF.
use aether_ebb::{preparation::fork, Field, Join, Meter, Standby, Stroke};
use std::{
    io::{BufRead, BufReader, Write},
    process::{Command, Stdio},
};

fn service(deadline: &str, input: &str) -> String {
    let mut exe = std::env::current_exe().unwrap();
    exe.pop();
    exe.pop();
    exe.push(format!("ebb{}", std::env::consts::EXE_SUFFIX));
    let mut child = Command::new(exe)
        .args(["standby", deadline])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut reader = BufReader::new(child.stdout.take().unwrap());
    let mut result = vec![];
    for pulse in input.chars() {
        let pipe = child.stdin.as_mut().unwrap();
        writeln!(pipe, "{pulse}").unwrap();
        pipe.flush().unwrap();
        let mut line = String::new();
        assert!(reader.read_line(&mut line).unwrap() > 0);
        result.push(line.trim().to_owned());
    }
    assert!(child.wait().unwrap().success());
    assert_eq!(reader.read_line(&mut String::new()).unwrap(), 0);
    result.join(".")
}
fn local(deadline: &str, input: &str) -> String {
    let mut peer = Standby::new(deadline.parse().ok()).unwrap();
    input
        .chars()
        .map(|c| {
            peer.receive(match c {
                'T' => Stroke::Tick,
                'W' => Stroke::Work,
                _ => unreachable!(),
            })
        })
        .collect::<Vec<_>>()
        .join(".")
}
pub fn compare(external: bool) {
    println!("preparation,rule,input,actions,copies,originals,duplicates");
    let m = Meter::default();
    let normal = fork(0.25).unwrap();
    for (case, field, meter, censor) in [
        ("still", Field::through(6., &[0.]).unwrap(), m, false),
        ("tie", fork(0.).unwrap(), m, false),
        ("cut", normal.clone(), m, true),
        ("near", normal.clone(), m, false),
        ("late", fork(2f64.powi(-51)).unwrap(), m, false),
        (
            "spill",
            normal.clone(),
            Meter {
                join: Join::Spill,
                ..m
            },
            false,
        ),
        (
            "watch",
            normal,
            Meter {
                clock_share: 0.75,
                ..m
            },
            false,
        ),
        ("early", fork(1.).unwrap(), m, false),
    ] {
        let mut input = String::new();
        meter
            .run(field, |p| {
                if !censor || p.at <= 3. {
                    input.push(match p.stroke {
                        Stroke::Tick => 'T',
                        Stroke::Work => 'W',
                    });
                }
                Ok(())
            })
            .unwrap();
        for rule in ["1", "3", "4", "5", "never"] {
            let actions = if external {
                service(rule, &input)
            } else {
                local(rule, &input)
            };
            let count = |s: &str| actions.split('.').filter(|&x| x == s).count();
            let show = |s: &str| {
                if s.is_empty() {
                    String::from("-")
                } else {
                    s.to_owned()
                }
            };
            println!(
                "{case},{rule},{},{},{},{},{}",
                show(&input),
                show(&actions),
                count("copy"),
                count("original"),
                count("duplicate")
            );
        }
    }
}

pub fn receipts(external: bool) {
    println!("launch,price,live,late,again,from_start,from_cut");
    let show = |s: String| if s.is_empty() { "-".to_string() } else { s };
    for price in [0.01, 1. / 16., 35. / 512., 0.125] {
        for (label, flip) in [("a", false), ("b", true)] {
            let u = aether_ebb::preparation::reordered(flip).unwrap();
            let (after, _) = super::action::follow(u.clone(), 4.).unwrap();
            let project = |field| {
                let mut w = String::new();
                aether_ebb::press(field, 5.75, price, |_| {
                    w.push('W');
                    Ok(())
                })
                .unwrap();
                w
            };
            let reply = if external { service } else { local };
            let live = project(u);
            let late = project(after);
            // The replay is an outside intervention. Both recipients
            // hear it over a pipe already open for their earlier inputs.
            let replay = project(aether_ebb::preparation::reordered(flip).unwrap());
            let all = reply("never", &format!("{live}{replay}"));
            let cut = reply("never", &format!("{late}{replay}"));
            println!(
                "{label},{price},{},{},{},{},{}",
                show(live),
                show(late),
                show(replay),
                show(all),
                show(cut)
            );
        }
    }
}
