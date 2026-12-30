//! Record the local forces through the first retreat. The independent
//! coasting foot owns only the kinetic energy present at the peak.
use super::{save, MESHES};
use aether_trestle::{
    bench::{preset, Reading, MARK},
    Contact, Mount, Site,
};
use std::path::Path;

fn receive(c: Mount, z: f64, rate: usize, waves: &[f64]) -> (Reading, Site, f64) {
    let mut s = Site::default();
    let mut r = Reading::default();
    let port = Contact::new(c, [0., 0., z], rate).unwrap();
    for t in 1..=waves.len() + 3 * rate {
        let a = waves.get(t - 1).copied().unwrap_or(0.);
        port.advance(&mut s, [0., 0., a]);
        r.see(t, s)
    }
    let f = c.pair.strain(s.y);
    let limit = (0..2)
        .map(|i| {
            c.pair.drag[i]
                - f[i].abs()
                - c.pair.mass[i] * z * s.v[2].abs() / (2. * c.mass() + z / rate as f64)
        })
        .fold(f64::INFINITY, f64::min);
    (r, s, if s.sliding() { -1. } else { limit - 1e-14 })
}
pub fn run(dir: &Path, sample: bool, v: f64) {
    let mut table=String::from("q,peak,blank,flight,C_first,C_only,last_cause,B_then,at_peak,at_blank,gap0,gap1,dH,dR,dP,s0,s1,k0,k1,w_spring,w_dry,step_loss,wave,cost,minimum,incoming,failed_falls,min_hand_v,max_foot_gap,max_C_coast,end_C_coast,coast_margin,end_only,only_margin,energy_error\n");
    let mut traces =
        String::from("t,x,y,origin,v0,v1,v2,a0,a1,a2,out,spring,dry,loss,coast,Cx,Cy,Cp,Cf,Ccf\n");
    let mut pieces = String::from("q,end,b_end,energy,first,blank,low,high,final,still,margin\n");
    for &q in MESHES {
        if sample && q != 4 {
            continue;
        }
        let t = preset("cut", q, v).unwrap();
        let rate = t.rate();
        let h = 1. / rate as f64;
        let d = t.layout;
        let c = d.mounts[2];
        let foot = d.mounts[1].foot;
        let z = d.half.z;
        let flight = d.flight(rate);
        let mut lines = Vec::new();
        let mut short = t;
        short.duration = 16;
        let (_, r) = short.record(|_, w, x| lines.push((w.sites(), *x))).unwrap();
        let w = r.win;
        let first = r.read[2].first;
        let latest = first - flight;
        let at = |i: usize| lines[i - 1].0[1];
        let (a, b) = (at(w.peak), at(w.blank));
        let mut last = a;
        let mut incoming = 0_f64;
        let (mut dry, mut spring, mut radiation, mut loss) = (0., 0., 0., 0.);
        let (mut falls, mut slow, mut diff) = (0usize, f64::INFINITY, 0_f64);
        let mut emitted = Vec::new();
        let mut inertial = Vec::new();
        let mut coast = a.v[2];
        let mut actual = Site::default();
        let mut control = Site::default();
        let port = Contact::new(c, [0., 0., z], rate).unwrap();
        for i in w.peak + 1..=w.blank {
            let y = at(i);
            let s = lines[i - 1].1;
            let flow = s.flow[1];
            let speed = y.v[2];
            let f = flow.dry_push.iter().sum::<f64>();
            let k = flow.spring_push.iter().sum::<f64>();
            incoming = incoming.max(s.incoming[1].iter().map(|v| v.abs()).fold(0., f64::max));
            dry += speed * f;
            spring += speed * k;
            let debit = 0.5 * foot * (speed - last.v[2]).powi(2);
            loss += debit;
            radiation += h * z * s.sent.powi(2);
            if y.y[0] >= last.y[0] {
                falls += 1
            }
            slow = slow.min(y.v[0]);
            coast *= foot / (foot + 0.5 * h * z);
            diff = diff.max((coast - speed).abs());
            emitted.push(s.sent);
            inertial.push(coast / 2.);
            port.advance(&mut actual, [0., 0., s.sent]);
            port.advance(&mut control, [0., 0., coast / 2.]);
            let p = lines[i + flight - 1].0[2];
            assert_eq!(s.sent, lines[i + flight - 1].1.incoming[2][2]);
            if q == 4 {
                row!(
                    &mut traces,
                    i,
                    y.y[0],
                    y.y[1],
                    y.origin,
                    y.v[0],
                    y.v[1],
                    speed,
                    s.incoming[1][0],
                    s.incoming[1][1],
                    s.incoming[1][2],
                    s.sent,
                    k,
                    f,
                    debit,
                    coast / 2.,
                    p.y[0],
                    p.y[1],
                    p.origin,
                    actual.y[0],
                    control.y[0]
                )
            }
            last = y;
        }
        let (rr, stand, limit) = receive(c, z, rate, &emitted);
        let (r0, zero, m0) = receive(c, z, rate, &inertial);
        let k0 = 0.5 * foot * a.v[2].powi(2);
        let k1 = 0.5 * foot * b.v[2].powi(2);
        let need = 4. * (c.pair.drag[0] * MARK + 0.5 * c.pair.stiffness() * MARK * MARK);
        let error = spring + dry - (k1 - k0 + loss + 2. * radiation);
        let p = b.origin - a.origin;
        let isolated = if rr.first == 0 {
            0
        } else {
            w.peak + flight + rr.first
        };
        row!(
            &mut table,
            q,
            w.peak,
            w.blank,
            flight,
            first,
            isolated,
            latest,
            at(latest).y[0],
            a.y[0],
            b.y[0],
            a.gap(),
            b.gap(),
            p + b.y[0] - a.y[0],
            p + b.y[1] - a.y[1],
            p,
            a.v[2],
            b.v[2],
            k0,
            k1,
            spring,
            dry,
            loss,
            radiation,
            2. * radiation,
            need,
            incoming,
            falls,
            slow,
            diff,
            r0.high.max(-r0.low),
            zero.y[0],
            m0,
            stand.y[0],
            limit,
            error
        );
        assert!(
            falls == 0
                && incoming == 0.
                && error.abs() < 1e-20
                && w.peak < latest
                && latest < w.blank
        );
        for n in 0..=emitted.len() {
            if q != 4 && n != 0 && n != emitted.len() && n % q != 0 {
                continue;
            }
            let (m, s, slack) = receive(c, z, rate, &emitted[..n]);
            let date = |j| if j == 0 { 0 } else { w.peak + flight + j };
            let energy = emitted[..n].iter().map(|x| h * z * x * x).sum::<f64>();
            row!(
                &mut pieces,
                q,
                w.peak + n,
                at(w.peak + n).y[0],
                energy,
                date(m.first),
                date(m.blank),
                m.low,
                m.high,
                s.y[0],
                !s.sliding(),
                slack
            );
        }
    }
    save(dir, "release", table);
    save(dir, "retreat", traces);
    save(dir, "prefix", pieces)
}
