use super::*;

/// The second flash has no special role in the receiver.
pub fn pulses() {
    println!("case,t,flashes,site,prev_right,prev_left,earlier,active,new,gap,first,last,even,odd,offer,paid,effects,count,maximum,energy,input,reflected,emitted,work,dump,recoil,heat,escaped,error");
    for (name, total, stride, step, amp) in [
        ("once", 1, 2, 16, 4.),
        ("twice", 2, 2, 16, 4.),
        ("train", 4, 2, 16, 4.),
        ("fixed", 4, 2, 0, 4.),
        ("mirror", 4, 2, -16, 4.),
        ("slow", 4, 1, 8, 4.),
        ("reverse", 4, 2, 16, -4.),
    ] {
        let mut s = Water::new(
            N,
            Material {
                stride,
                ..Material::default()
            },
            Boundary::Open,
        );
        let mut a = Record::new(N);
        let mut flashes = 0;
        for t in 0..=40 {
            let hit = t % 8 == 0 && t / 8 < total;
            let site = (C as isize + step * (t / 8).min(total - 1) as isize) as usize;
            let before = s.field[site];
            let old = bit(a.ever[site]);
            let mut y = Event::default();
            if hit {
                flashes += 1;
            }
            let f = a.step(
                &mut s,
                |i| {
                    (
                        if hit && i == site {
                            flash(amp)
                        } else {
                            Beam::OFF
                        },
                        true,
                    )
                },
                |i, out| {
                    if i == site {
                        y = out
                    }
                },
            );
            let l = f.l;
            println!("{name},{t},{flashes},{site},{},{},{old},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
              before.right,before.left,f.active,f.fresh,f.gap,f.first,f.last,y.light.even,y.light.odd,y.offer,bit(y.paid()),
              f.paid,a.actions,f.possible,s.energy(),l.input,l.reflected,l.emitted,l.work,l.dump,l.recoil,l.heat,l.escape,a.error);
        }
    }
}

pub fn ring() {
    println!("case,t,active,gap,new,at,maximum,effects,count,far_right,far_left,even,odd,paid,energy,input,reflected,emitted,work,dump,recoil,heat,escaped,error");
    for (name, edge, connected, restitution) in [
        ("idle", Boundary::Ring, false, 1.),
        ("lost", Boundary::Ring, true, 0.),
        ("return", Boundary::Ring, true, 1.),
        ("open", Boundary::Open, true, 1.),
    ] {
        let mut s = Water::new(
            if edge == Boundary::Ring { 32 } else { N },
            Material {
                restitution,
                ..Material::engine()
            },
            edge,
        );
        let origin = s.field.len() / 2;
        let far = if edge == Boundary::Ring {
            0
        } else {
            origin + 16
        };
        let mut a = Record::new(s.field.len());
        for t in 0..=80 {
            let prev = s.field[far];
            let mut y = Event::default();
            let f = a.step(
                &mut s,
                |i| {
                    (
                        if t == 0 && i == origin {
                            flash(4.)
                        } else {
                            Beam::OFF
                        },
                        connected,
                    )
                },
                |i, out| {
                    if i == far {
                        y = out
                    }
                },
            );
            let l = f.l;
            println!(
                "{name},{t},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
                f.active,
                f.gap,
                f.fresh,
                f.peak,
                f.possible,
                f.paid,
                a.actions,
                prev.right,
                prev.left,
                y.light.even,
                y.light.odd,
                bit(y.paid()),
                s.energy(),
                l.input,
                l.reflected,
                l.emitted,
                l.work,
                l.dump,
                l.recoil,
                l.heat,
                l.escape,
                a.error
            );
        }
    }
}
