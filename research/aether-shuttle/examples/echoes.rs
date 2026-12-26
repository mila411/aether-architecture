use super::num;
use aether_shuttle::{
    combined::{joint, Method},
    echo::{balance, circulate, infer, Mirror, Pulse, Train},
};
pub const RIGS: [&str; 4] = ["moving", "twin", "soft", "brake"];
pub fn echoes() {
    println!("mirror,share,pulse,drift,expense,intensity,launch,stroke,reading,encounter,front,end,extension,returned,heat,absorbed,shaft,estimate,mobility,residual,accepted,error");
    for id in RIGS.into_iter().chain(["layer"]) {
        let m = Mirror::named(id).unwrap();
        for s in [0., 1. / 128., 1. / 64.] {
            let mut t = Train::default();
            let mut data = vec![];
            let mut shaft = 0.;
            for (i, p) in [Pulse::FIRST, Pulse::CHALLENGE, Pulse::THIRD]
                .into_iter()
                .enumerate()
            {
                let v = m.send(&mut t, p, s).unwrap();
                data.push(v.meter);
                let r = infer(&data, s);
                shaft += (1. - s) * v.returned;
                println!("{id},{s},{},{:.10},{},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{:.10},{shaft:.10},{},{},{},{},{:.5e}",
                    i+1,m.span.drift,p.energy,p.intensity,v.meter.launch,v.meter.stroke,v.meter.paid,v.encounter,v.front,v.end,v.extension,v.returned,v.slider_heat,v.lost,num(r.map(|e|e.drift)),num(r.map(|e|e.mobility)),num(r.map(|e|e.residual)),r.is_some_and(|e|e.accepted()),v.peak_error);
            }
        }
    }
}
pub fn adaptive() {
    println!("mirror,other,step,reflectance,intensity,launch,stroke,paid,difference,estimate,front,end,extension,returned,heat,absorbed,error");
    for id in RIGS {
        let m = Mirror::named(id).unwrap();
        for r in [0.5, 0.75, 1.] {
            for (i, b) in balance(m, r, 1. / 128., 36)
                .unwrap()
                .into_iter()
                .enumerate()
            {
                let v = b.echo;
                println!("{id},{r},{},{},{:.12},{:.12},{:.12},{:.12},{:.11e},{},{:.10},{:.10},{:.10},{:.12},{:.12},{:.12},{:.5e}",
                    i+1,b.reflection,b.intensity,v.meter.launch,v.meter.stroke,v.meter.paid,b.difference,num(b.inference),v.front,v.end,v.extension,v.returned,v.slider_heat,v.lost,v.peak_error);
            }
        }
    }
}
pub fn circuits() {
    println!("mirror,bounce,expense,intensity,launch,stroke,paid,front,end,extension,heat,work,reserve,estimate,residual");
    for id in RIGS {
        let m = Mirror::named(id).unwrap();
        let mut data = vec![];
        let mut heat = 0.;
        for (i, b) in circulate(m, 0.5, 12).unwrap().into_iter().enumerate() {
            let v = b.echo;
            heat += v.slider_heat;
            data.push(v.meter);
            let r = infer(&data, 0.5);
            println!("{id},{},{:.12},{:.12},{:.12},{:.12},{:.12},{:.10},{:.10},{:.10},{heat:.12},{:.12},{:.12},{},{}",
                i+1,b.launch.energy,b.launch.intensity,v.meter.launch,v.meter.stroke,v.meter.paid,v.front,v.end,v.extension,b.stored,b.next.energy,num(r.map(|e|e.drift)),num(r.map(|e|e.residual)));
        }
    }
}
pub fn pairing() {
    println!("mirror,method,pitch,n,drift,start,read_at,ready,past,remote,midpoint,estimate,assigned,actual,work_at,accumulated,reserve");
    for id in RIGS {
        let m = Mirror::named(id).unwrap();
        for mode in ["ring", "servo"] {
            for pitch in [3, 4, 5, 8, 12, 14, 16, 28, 32, 36, 40, 48] {
                for n in [64, 256, 512] {
                    if n != 256 && ![8, 40].contains(&pitch) {
                        continue;
                    }
                    let j = joint(m, Method::named(mode).unwrap(), pitch, n).unwrap();
                    let c = j.local;
                    println!("{id},{mode},{pitch},{n},{:.10},{:.10},{:.10},{},{:.10},{:.10},{:.10},{},{},{:.10},{},{:.10},{:.10}",
                    m.span.drift,j.start,j.read_at,num(j.ready),c.past,c.far,c.midpoint,num(c.estimate),num(c.assigned),j.actual,num(j.work_at),j.accumulated,j.reserve);
                }
            }
        }
    }
}

pub fn tipping() {
    use aether_shuttle::echo::far_speed;
    println!("mirror,step,intensity,reflection,expense,return_work,front,end,along,across,slider,absorber,first,second,consistent");
    for id in RIGS {
        let m = Mirror {
            reflection: 0.5,
            ..Mirror::named(id).unwrap()
        };
        let mut t = Train::default();
        let mut readings = vec![];
        for (i, (intensity, energy)) in [(0.04, 0.01), (0.08, 0.01), (16. / 17., 1.)]
            .into_iter()
            .enumerate()
        {
            let e = m
                .send(&mut t, Pulse { intensity, energy }, 1. / 128.)
                .unwrap();
            let z = e.tip;
            let v = z.candidates(m.reflection);
            readings.push((z, m.reflection));
            println!("{id},{},{intensity:.12},{},{energy},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{},{},{}",
               i+1,m.reflection,e.returned,e.front,e.end,z.along,z.across,z.drag_work,z.absorbed,
               num(v.first().copied()),num(v.get(1).copied()),num(far_speed(&readings)));
        }
    }
}
