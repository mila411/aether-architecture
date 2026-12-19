//! The laboratory sees the whole present state. This CSV is never an
//! input to a local dial, and no observation or time step is performed.
use aether_optics::ether::World;
use std::io::{self, Write};

pub fn export(w: &World, mut out: impl Write) -> io::Result<()> {
    let [nx, ny, _] = w.shape();
    let k = w.law();
    write!(out, "ix,iy,iz,x,y,z,density,temperature,heat,soft,spin,qx,qy,qz,px,py,pz,w,rate,u,dx,dy,dz,vx,vy,vz")?;
    let dim = w.shape().iter().take_while(|&&n| n > 1).count();
    for a in ["x", "y", "z"].iter().take(dim) {
        write!(
            out,
            ",rest_{a},length_{a},strain_{a},tension_{a},power_{a},spin_flow_{a}"
        )?;
    }
    writeln!(out)?;
    for (i, c) in w.cells().iter().enumerate() {
        let point = [i % nx, i / nx % ny, i / nx / ny];
        let [x, y, z] = point;
        write!(out, "{x},{y},{z}")?;
        let s = c.site;
        for value in w
            .position(point)
            .unwrap()
            .into_iter()
            .chain([
                w.density(point).unwrap(),
                c.temperature(k),
                c.heat,
                c.disorder,
                s.spin(),
            ])
            .chain(s.q)
            .chain(s.p)
            .chain([s.w, s.rate, c.optical_coordinate(k)])
            .chain(c.displacement)
            .chain(c.velocity)
        {
            write!(out, ",{value:.17e}")?;
        }
        for a in 0..dim {
            let link = w.link(point, a).unwrap();
            for value in [
                c.rest[a],
                link.length,
                link.strain,
                link.tension,
                link.power,
                link.spin,
            ] {
                write!(out, ",{value:.17e}")?;
            }
        }
        writeln!(out)?;
    }
    out.flush()
}
