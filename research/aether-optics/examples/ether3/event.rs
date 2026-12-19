//! Local witnesses of a change of the zero set. No tracking, fitting to
//! loop positions or assumptions about the number of events between frames.
use super::{
    birth::{make_packet, packet, Drive},
    math::*,
    medium::{prepare, Mesh, OFFSET},
    Result,
};
use aether_optics::matter::{Law, Site};

#[derive(Clone, Copy, Default)]
struct Jet {
    v: f64,
    dt: f64,
    grad: V,
    mixed: V,
    hess: [V; 3],
}

// Local units are one cell and one time step. Cubic in each spatial
// coordinate and Hermite in time using the actual velocities at both ends.
struct Patch {
    data: [[[f64; 4]; 2]; 64],
}

fn basis(t: f64) -> [[f64; 4]; 3] {
    [
        cubic(t),
        [
            -0.5 + t * (2. - 1.5 * t),
            t * (-5. + 4.5 * t),
            0.5 + t * (4. - 4.5 * t),
            t * (-1. + 1.5 * t),
        ],
        [2. - 3. * t, -5. + 9. * t, 4. - 9. * t, -1. + 3. * t],
    ]
}

impl Patch {
    fn evaluate(&self, [x, y, z, t, _]: [f64; 5]) -> [Jet; 2] {
        let [u, v, w] = [x, y, z].map(basis);
        let blend = t * t * (3. - 2. * t);
        let slope = 6. * t * (1. - t);
        let mut out = [Jet::default(); 2];
        for (i, values) in self.data.iter().enumerate() {
            let (a, b, c) = (i % 4, i / 4 % 4, i / 16);
            let weight = u[0][a] * v[0][b] * w[0][c];
            let grad = [
                u[1][a] * v[0][b] * w[0][c],
                u[0][a] * v[1][b] * w[0][c],
                u[0][a] * v[0][b] * w[1][c],
            ];
            let xy = u[1][a] * v[1][b] * w[0][c];
            let xz = u[1][a] * v[0][b] * w[1][c];
            let yz = u[0][a] * v[1][b] * w[1][c];
            let hess = [
                [u[2][a] * v[0][b] * w[0][c], xy, xz],
                [xy, u[0][a] * v[2][b] * w[0][c], yz],
                [xz, yz, u[0][a] * v[0][b] * w[2][c]],
            ];
            for (f, &[q, p, r, s]) in out.iter_mut().zip(values) {
                let val = q + blend * (r - q) + t * (1. - t) * ((1. - t) * p - t * s);
                let rate = slope * (r - q) + (1. - t) * (1. - 3. * t) * p + t * (3. * t - 2.) * s;
                f.v += weight * val;
                f.dt += weight * rate;
                f.grad = add(f.grad, mul(grad, val));
                f.mixed = add(f.mixed, mul(grad, rate));
                for (row, h) in f.hess.iter_mut().zip(hess) {
                    *row = add(*row, mul(h, val));
                }
            }
        }
        out
    }
}

fn solve(mut a: [[f64; 6]; 5]) -> Option<[f64; 5]> {
    for i in 0..5 {
        let p = (i..5).max_by(|&x, &y| a[x][i].abs().total_cmp(&a[y][i].abs()))?;
        a.swap(i, p);
        let d = a[i][i];
        if d.abs() < 1e-12 {
            return None;
        }
        for x in &mut a[i][i..] {
            *x /= d;
        }
        let row = a[i];
        for (k, other) in a.iter_mut().enumerate() {
            if k == i {
                continue;
            }
            let scale = other[i];
            for (x, y) in other[i..].iter_mut().zip(&row[i..]) {
                *x -= scale * y;
            }
        }
    }
    Some(a.map(|row| row[5]))
}

struct Event {
    position: V,
    time: f64,
    curvature: [f64; 2],
    speed: f64,
    residual: f64,
}

impl Event {
    fn kind(&self) -> &'static str {
        if self.curvature[0] > 0. {
            "birth"
        } else if self.curvature[1] < 0. {
            "death"
        } else {
            "saddle"
        }
    }
}

// Solve a=b=0, grad b = lambda grad a. A nonsingular root makes
// time a smooth function of two local coordinates on the space-time
// zero surface. Its two principal curvatures distinguish a minimum,
// maximum and saddle of time, independently of the two field labels.
fn locate(patch: &Patch, h: f64, dt: f64) -> Option<Event> {
    let mut x = [0.5; 5];
    let mut order = 0;
    for step in 0..14 {
        let pair = patch.evaluate(x);
        if step == 0 {
            order = usize::from(norm(pair[1].grad) > norm(pair[0].grad));
            let normal = pair[order].grad;
            if norm(normal) < 1e-10 {
                return None;
            }
            x[4] = dot(pair[1 - order].grad, normal) / dot(normal, normal);
        }
        let (a, b) = (pair[order], pair[1 - order]);
        let lambda = x[4];
        let mismatch = sub(b.grad, mul(a.grad, lambda));
        let mixed = sub(b.mixed, mul(a.mixed, lambda));
        let d = b.dt - lambda * a.dt;
        let hess: [V; 3] = std::array::from_fn(|k| sub(b.hess[k], mul(a.hess[k], lambda)));
        let error = a.v.abs().max(b.v.abs()).max(norm(mismatch));
        if error < 1e-11 {
            if !x[..4].iter().all(|&p| (0.0..1.).contains(&p))
                || d.abs() < 1e-9
                || norm(a.grad) < 1e-9
            {
                return None;
            }
            let n = mul(a.grad, 1. / norm(a.grad));
            let u = cross(
                n,
                if n[0].abs() < 0.8 {
                    [1., 0., 0.]
                } else {
                    [0., 1., 0.]
                },
            );
            let u = mul(u, 1. / norm(u));
            let v = cross(n, u);
            let form = |l, r| -dt * dot(l, hess.map(|row| dot(row, r))) / (h * h * d);
            let (xx, xy, yy) = (form(u, u), form(u, v), form(v, v));
            let centre = 0.5 * (xx + yy);
            let half = ((0.5 * (xx - yy)).powi(2) + xy * xy).sqrt();
            let curvature = [centre - half, centre + half];
            if curvature.iter().any(|v| !v.is_finite() || v.abs() < 1e-6) {
                return None;
            }
            return Some(Event {
                position: [x[0], x[1], x[2]],
                time: x[3],
                curvature,
                speed: d.abs() / (dt * (1. + lambda * lambda).sqrt()),
                residual: error,
            });
        }
        let mut rows = [[0.; 6]; 5];
        for (r, f) in rows.iter_mut().zip([a, b]) {
            r[..3].copy_from_slice(&f.grad);
            r[3] = f.dt;
            r[5] = -f.v;
        }
        for k in 0..3 {
            rows[k + 2][..3].copy_from_slice(&hess[k]);
            rows[k + 2][3] = mixed[k];
            rows[k + 2][4] = -a.grad[k];
            rows[k + 2][5] = -mismatch[k];
        }
        let delta = solve(rows)?;
        for (a, d) in x.iter_mut().zip(delta) {
            *a += d;
        }
        if x[..4].iter().any(|&v| !(-0.5..1.5).contains(&v)) {
            return None;
        }
    }
    None
}

fn scan(mesh: Mesh, before: &[Site], after: &[Site], t: f64, found: &mut Vec<Event>) -> usize {
    let n = mesh.side;
    let signs = |x: f64| u8::from(x <= 0.) + 2 * u8::from(x >= 0.);
    let mask = |s: &Site| signs(s.q[0]) + 4 * signs(s.q[1]);
    let masks: Vec<u8> = before
        .iter()
        .zip(after)
        .map(|(a, b)| mask(a) | mask(b))
        .collect();
    let mut tried = 0;
    for i in 0..n * n * n {
        let origin = [i % n, i / n % n, i / n / n];
        let [x, y, z] = origin;
        let index = |a, b, c| ((c % n * n) + b % n) * n + a % n;
        // A deliberately conservative selection of witnesses. One
        // Newton start per cell with both signs in its 16 corner values.
        // Interior overshoots and multiple roots can be missed.
        let mut bits = 0;
        for c in z..=z + 1 {
            for b in y..=y + 1 {
                bits |= masks[index(x, b, c)] | masks[index(x + 1, b, c)];
            }
        }
        if bits != 15 {
            continue;
        }
        tried += 1;
        let data = std::array::from_fn(|k| {
            let j = index(x + n - 1 + k % 4, y + n - 1 + k / 4 % 4, z + n - 1 + k / 16);
            let (a, b) = (before[j], after[j]);
            std::array::from_fn(|d| [a.q[d], a.p[d] * mesh.dt(), b.q[d], b.p[d] * mesh.dt()])
        });
        if let Some(mut item) = locate(&Patch { data }, mesh.h(), mesh.dt()) {
            let base = origin.map(|x| x as f64 - 0.5 * (n - 1) as f64);
            item.position = mul(add(base, item.position), mesh.h());
            item.time = t + item.time * mesh.dt();
            found.push(item);
        }
    }
    tried
}

fn follow(mesh: Mesh, case: &str, r: f64, windows: &[(usize, usize)]) -> Result {
    let mut v = match case {
        "packet" => packet(mesh, 0.5, 0, 1.)?,
        "inward" => make_packet(mesh, 0.5, 0, 1., Drive::Inward)?,
        "outward" => make_packet(mesh, 0.5, 0, 1., Drive::Outward)?,
        _ => prepare(mesh, Law::default(), case, r)?,
    };
    let mut tick = 0;
    for &(start, end) in windows {
        while tick < start * mesh.ticks {
            v.step(mesh.dt())?;
            tick += 1;
        }
        let mut events = Vec::new();
        let mut tried = 0;
        let mut previous = Vec::with_capacity(v.sites().len());
        while tick < end * mesh.ticks {
            previous.clear();
            previous.extend_from_slice(v.sites());
            v.step(mesh.dt())?;
            tried += scan(
                mesh,
                &previous,
                v.sites(),
                tick as f64 * mesh.dt(),
                &mut events,
            );
            tick += 1;
        }
        events.sort_by(|a, b| a.time.total_cmp(&b.time));
        let [ox, oy, oz] = mesh.offset;
        let id = format!(
            "{case},{r},{},{},{ox},{oy},{oz},{start},{end},{tried},{}",
            mesh.side,
            mesh.ticks,
            events.len()
        );
        if events.is_empty() {
            println!("{id},none,,,,,,,,");
        }
        for e in events {
            let [x, y, z] = e.position;
            let [a, b] = e.curvature;
            println!(
                "{id},{},{:.10},{x:.10},{y:.10},{z:.10},{a:.10},{b:.10},{:.10},{:.4e}",
                e.kind(),
                e.time,
                e.speed,
                e.residual
            );
        }
    }
    Ok(())
}

pub fn experiment(name: Option<&str>) -> Result {
    println!("case,radius,side,ticks,origin_x,origin_y,origin_z,from,to,candidates,found,kind,time,x,y,z,k_low,k_high,cross_rate,residual");
    if matches!(name, Some("radial" | "radial-check")) {
        let sizes: &[usize] = if name == Some("radial") {
            &[48, 72, 96, 144]
        } else {
            &[24]
        };
        for &n in sizes {
            for direction in [Drive::Inward, Drive::Outward] {
                follow(Mesh::new(n), direction.name(), 0., &[(2, 5)])?;
            }
        }
        return Ok(());
    }
    let mesh = match name {
        None | Some("check") => Mesh::new(24),
        Some("sample" | "coarse") => Mesh::new(48),
        Some("fine") => Mesh::new(72),
        Some("verify") => Mesh::new(96),
        Some("high") => Mesh::new(144),
        Some("time") => Mesh {
            ticks: 24,
            ..Mesh::new(72)
        },
        Some("shift") => Mesh {
            offset: add(OFFSET, [0.17, -0.13, 0.11]),
            ..Mesh::new(72)
        },
        _ => return Err("see ether3 --help for the event trials"),
    };
    follow(mesh, "linked", 2., &[(0, 1)])?;
    follow(mesh, "packet", 0., &[(0, 1)])?;
    if mesh.side > 24 && name != Some("sample") {
        follow(mesh, "linked", 3., &[(3, 5), (8, 10)])?;
        follow(mesh, "trefoil", 2.5, &[(3, 5)])?;
    }
    Ok(())
}

#[test]
fn exact_paraboloids_and_a_saddle_have_the_expected_time_signature() {
    // a=z, b=0.1*z+t+A*x²+B*y², centred inside the cell.
    for (s, kind) in [
        ([-2., -1.], "birth"),
        ([1., 2.], "death"),
        ([-1., 1.], "saddle"),
    ] {
        let data = std::array::from_fn(|i| {
            let x = (i % 4) as f64 - 1.33;
            let y = (i / 4 % 4) as f64 - 1.42;
            let z = (i / 16) as f64 - 1.71;
            let f = 0.1 * z + s[0] * x * x + s[1] * y * y - 0.24;
            [[z, 0., z, 0.], [f, 1., f + 1., 1.]]
        });
        let e = locate(&Patch { data }, 1., 1.).unwrap();
        assert_eq!(e.kind(), kind);
        assert!((e.time - 0.24).abs() < 1e-11);
        assert!(norm(sub(e.position, [0.33, 0.42, 0.71])) < 1e-11);
        assert!((e.curvature[0] + 2. * s[1]).abs() < 1e-10);
    }
}
