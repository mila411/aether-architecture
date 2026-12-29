//! Freeze a laboratory copy after forgetting and change one cause at
//! a time. Neither the swap nor the cut occurs on the ordinary road.
use super::input::{Road, HIST};
use aether_harp::Reading;
use aether_reprise::{Apparatus, Event, Material, Port};
use std::fmt::Write;
pub fn cross(t: &Road) -> String {
    assert!(t.base());
    let mut beam = Reading {
        received: vec![0.],
        ..Reading::default()
    };
    let mut saved = [Apparatus::new(t.start, Material::default(), Port::Coupled).unwrap(); 2];
    let h = 1. / t.n as f64;
    for (i, a) in saved.iter_mut().enumerate() {
        for k in 1..=1956 {
            beam.received[0] = t.planes[k][i + 1];
            a.absorb(&beam, t.n).unwrap();
            a.advance(h, false, |_, _| {}).unwrap();
        }
        assert!(a.quiet() && a.recipient_energy() > 0.);
        assert!(a.local().iter().all(|x| x.to_bits() == 0));
    }
    assert_ne!(saved[0].axial(), saved[1].axial());
    let mut out=String::from("observer,recipient,operation,axial,y,u,stored,at,speed,delivered,x1967,v1967,x1973,x2020,R2020,error\n");
    for i in 0..2 {
        for j in 0..2 {
            for action in ["ordinary", "dark", "common", "mirrored", "open"] {
                let mut a = saved[i];
                let mut donor = saved[j];
                a.swap_recipients(&mut donor).unwrap();
                if action == "mirrored" {
                    a.reflect_recipient()
                }
                if action == "open" {
                    a.uncouple_seat()
                }
                let start = a.energy();
                let p = a.axial();
                let y = a.recipient();
                let stored = a.recipient_energy();
                let mut read = [0.; 3];
                let mut contact = (0., 0., 0.);
                let mut budget = start;
                let mut error = 0_f64;
                for k in 1957..=2020 {
                    beam.received[0] = match action {
                        "ordinary" => t.planes[k][1 + i],
                        "common" => t.planes[k][1],
                        _ => 0.,
                    };
                    budget += beam.received[0];
                    a.absorb(&beam, t.n).unwrap();
                    let loss = a
                        .advance(h, false, |dt, event| {
                            if let Event::Return { speed, delivered } = event {
                                assert_eq!(contact.0, 0.);
                                contact = ((k - 1) as f64 + dt * t.n as f64, speed, delivered)
                            }
                        })
                        .unwrap();
                    budget -= loss.total();
                    error = error.max((a.energy() - budget).abs());
                    if k == 1967 {
                        read[0] = a.pointer().x;
                        read[1] = a.pointer().v;
                    }
                    if k == 1973 {
                        read[2] = a.pointer().x;
                    }
                }
                assert!(error < 1e-13);
                let (at, speed, work) = contact;
                writeln!(out,"{},{},{action},{p:.16e},{:.16e},{:.16e},{stored:.16e},{at:.16e},{speed:.16e},{work:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{error:.16e}",HIST[i+1],HIST[j+1],y.x,y.v,read[0],read[1],read[2],a.pointer().x,a.local()[0]).unwrap();
            }
        }
    }
    out
}
