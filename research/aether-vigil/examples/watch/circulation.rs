use aether_vigil::{circulation::*, *};
pub fn spring() {
    println!("pace,link,gap,strength,case,source,hand,verdict,first,last,positive,negative,episodes,right,left,arrivals,minimum,delivered,overflow,reflected,input,spent,stored,error");
    for pace in PACES {
        for link in [0., 1. / 256., 1. / 64., 1. / 16., 0.25, 0.5] {
            for gap in [1, 4, 8, 12, 16, 24, 32] {
                for strength in [8., 16., 32., 64.] {
                    for (label, first, second) in [
                        ("hv", H, V),
                        ("vh", V, H),
                        ("hh", H, H),
                        ("rotated", H * 0.6 + V * 0.8, V * 0.6 + H * (-0.8)),
                    ] {
                        let c = circulate(
                            Pump {
                                first,
                                second,
                                gap,
                                strength,
                                link,
                            },
                            pace,
                            384,
                            |_, _, _, _| {},
                        );
                        let b = c.meter;
                        let r = c.log;
                        println!("{pace},{link},{gap},{strength},{label},{},{:.10e},{},{},{},{},{},{},{:.10e},{:.10e},{},{:.5e},{:.10e},{:.10e},{:.10e},{:.10e},{:.10e},{:.10e},{:.5e}",c.source,c.hand,r.label(),r.first,r.last,r.positive,r.negative,r.runs,r.plus/4.,r.minus/4.,c.arrivals,c.min,c.delivered,c.overflow,c.recoil,b.input,b.spent,c.held,b.error);
                    }
                }
            }
        }
    }
}
pub fn orbit() {
    println!(
        "pace,case,source,local,u,v,area,h,v_in,plus,minus,returning,load,input,spent,left,error"
    );
    for pace in PACES {
        for (label, first, second) in [("hv", H, V), ("vh", V, H)] {
            circulate(
                Pump {
                    first,
                    second,
                    ..Pump::default()
                },
                pace,
                256,
                |t, c, z, o| {
                    println!("{pace},{label},{},{t},{:.9e},{:.9e},{:.9e},{:.9e},{:.9e},{:.9e},{:.9e},{:.9e},{:.9e},{:.9e},{:.9e},{:.9e},{:.5e}",c.source,z.u.0.0,z.u.1.0,z.area(),o.received.0.0,o.received.1.0,o.routed.0.power(),o.routed.1.power(),o.reference.energy(),o.load.energy(),c.meter.input,c.meter.spent,c.held,c.meter.error);
                },
            );
        }
    }
}
