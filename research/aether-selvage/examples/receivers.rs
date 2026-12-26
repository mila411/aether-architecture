use super::*;
use aether_ebb::{Standby, Stroke as Message};
use aether_selvage::{experiment::wire, load::Load};
use std::{
    env,
    io::Write,
    process::{Command, Stdio},
};

pub fn meters() {
    println!("rig,past,stroke,price,cost,fast,slow,sent_f,sent_s,heat_f,heat_s,first_f,first_s,arrival_f,arrival_s,outcome,reserve");
    for (id, past) in [
        ("free", Past::Positive),
        ("free", Past::Negative),
        ("damped", Past::Positive),
        ("whorl", Past::Positive),
        ("aligned", Past::Positive),
    ] {
        for stroke in [
            Stroke::Level,
            Stroke::Reversed,
            Stroke::Closed,
            Stroke::Clipped,
        ] {
            let l = Source {
                past,
                stroke,
                ..Source::LEVEL
            }
            .prepare(N)
            .unwrap();
            for (price, report) in [
                (0.75, 0.),
                (0.75, 1. / 32.),
                (0.75, 1. / 16.),
                (0.75, 0.125),
                (1., 0.),
            ] {
                if !(id == "free" && past == Past::Positive) && (price == 1. || report > 1. / 32.) {
                    continue;
                }
                let meter = Installation {
                    price,
                    report,
                    ..Installation::JOINED
                };
                let (r, e) =
                    listen(&l, rig(id).unwrap(), meter, horizon(stroke), N, |_| {}).unwrap();
                let p = r.end.payment;
                assert!((p.sent - p.heat - p.delivered).norm2() < 1e-22);
                assert!((p.sent.sum() + p.work.sum() - r.end.ledger.loads.sum()).abs() < 1e-11);
                println!("{id},{},{},{price},{report},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{},{},{},{},{},{:.8e}",
                    name(past),stroke.name(),p.work.0,p.work.1,p.sent.0,p.sent.1,p.heat.0,p.heat.1,
                    num(r.marks.0[0]),num(r.marks.0[1]),num(e.arrivals[0]),num(e.arrivals[1]),r.outcome(MARGIN).unwrap(),r.remaining);
            }
        }
    }
}
pub fn witness() {
    println!("stroke,amplitude,radius,cut,decay,supply,witness,fast,slow,first_fast,first_slow,outcome,reserve,peak_error");
    for stroke in QUESTIONS {
        for amplitude in [0.125, 0.0625, 0.03125] {
            for witness in [0., 0.0025, 0.005, 0.01, 0.02] {
                let l = Source {
                    stroke,
                    amplitude,
                    witness,
                    ..Source::LEVEL
                }
                .prepare(N)
                .unwrap();
                let cut = if amplitude == 0.125 { 1536. } else { 4096. };
                let r = run(&l, Material::FREE, PAID, cut, 128, |_| {}).unwrap();
                let p = r.end.payment.work;
                let fee = l.end().ledger().witness + l.end().tail().unwrap().witness;
                println!("{},{amplitude},{witness},{cut},{:.10},{:.10},{fee:.10},{:.10},{:.10},{},{},{},{:.8e},{:.8e}",
                    stroke.name(),l.decay(),l.supply().sum(),p.0,p.1,num(r.marks.0[0]),num(r.marks.0[1]),
                    r.outcome(MARGIN).unwrap(),r.remaining,r.peak_error);
            }
        }
    }
}
pub fn transfer() {
    println!("stroke,speed,fast,slow,outcome,work_at_six,arc_at_one,reserve");
    for stroke in [
        Stroke::Level,
        Stroke::Reversed,
        Stroke::Clipped,
        Stroke::Closed,
    ] {
        let l = Source {
            stroke,
            ..Source::LEVEL
        }
        .prepare(N)
        .unwrap();
        for j in 0..=16 {
            let k = 0.085 + j as f64 * 0.005;
            let mut w = None;
            let mut a = None;
            let mut prev = Pair::ZERO;
            let r = run(
                &l,
                Material::FREE,
                Installation {
                    load: Load::Drag(k),
                    ..PAID
                },
                horizon(stroke),
                128,
                |f| {
                    let q = f.ledger;
                    let v = Pair(q.travel, q.loads.sum());
                    if v.0 >= 6. && w.is_none() {
                        w = Some(prev.1 + (6. - prev.0) * (v.1 - prev.1) / (v.0 - prev.0))
                    }
                    if v.1 >= 1. && a.is_none() {
                        a = Some(prev.0 + (1. - prev.1) * (v.0 - prev.0) / (v.1 - prev.1))
                    }
                    prev = v;
                },
            )
            .unwrap();
            let p = r.end.payment.work;
            println!(
                "{},{k:.4},{:.9},{:.9},{},{},{},{:.7e}",
                stroke.name(),
                p.0,
                p.1,
                r.outcome(MARGIN).unwrap(),
                num(w),
                num(a),
                r.remaining
            );
        }
    }
}

fn process(bin: &str, args: &[&str], input: &str) -> String {
    let path = env::current_exe().unwrap();
    let exe = path
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join(format!("{bin}{}", env::consts::EXE_SUFFIX));
    let mut child = Command::new(exe)
        .env_clear()
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    let result = child.wait_with_output().unwrap();
    assert!(result.status.success() && result.stderr.is_empty());
    String::from_utf8(result.stdout).unwrap()
}

pub fn delivery(native: bool) {
    println!("stroke,cost,local,wire,decision");
    for stroke in [
        Stroke::Level,
        Stroke::Reversed,
        Stroke::Closed,
        Stroke::Clipped,
    ] {
        let l = Source {
            stroke,
            ..Source::LEVEL
        }
        .prepare(N)
        .unwrap();
        for report in [0., 1. / 32., 1. / 16.] {
            let (r, e) = listen(
                &l,
                Material::FREE,
                Installation { report, ..PAID },
                horizon(stroke),
                N,
                |_| {},
            )
            .unwrap();
            let symbols = wire(r, &e, 60.).unwrap();
            let mut service = Standby::new(Some(1)).unwrap();
            let answer = symbols
                .chars()
                .map(|x| {
                    service.receive(match x {
                        'W' => Message::Work,
                        'T' => Message::Tick,
                        _ => unreachable!(),
                    })
                })
                .collect::<Vec<_>>()
                .join("+");
            if native {
                let actual = process(
                    "selvage",
                    &["wire", "free", "plus", stroke.name(), &report.to_string()],
                    "",
                );
                let input = symbols
                    .chars()
                    .map(|x| format!("{x}\n"))
                    .collect::<String>();
                assert_eq!(actual, input);
                let reply = process("ebb", &["standby", "1"], &actual);
                assert_eq!(reply.lines().collect::<Vec<_>>().join("+"), answer);
            }
            println!(
                "{},{report},{},{symbols},{answer}",
                stroke.name(),
                r.outcome(MARGIN).unwrap()
            );
        }
    }
}
