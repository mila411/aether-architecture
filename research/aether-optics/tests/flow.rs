use aether_optics::{ElasticSheet, Material, VelocityGradient, Wind};

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-12, "{a:e} vs {b:e}");
}

fn affine(gradient: [[f64; 2]; 2]) -> ElasticSheet<1> {
    let mut sheet = ElasticSheet::uniform(7, 5, Material::REFERENCE, 0.05).unwrap();
    for y in 0..5 {
        for x in 0..7 {
            let mass = sheet.node_mass(x, y).unwrap();
            let [u, v] = [x as f64 - 3., y as f64 - 2.];
            let impulse = gradient.map(|[a, b]| mass * (a * u + b * v));
            sheet.impulse([x as f64, y as f64], impulse, [0.]).unwrap();
        }
    }
    sheet
}

#[test]
fn translation_shear_rotation_and_expansion_are_distinguishable() {
    for (matrix, div, curl, spin) in [
        ([[0., 0.], [0., 0.]], 0., 0., 0.),
        ([[0., 0.2], [0., 0.]], 0., -0.2, 0.),
        ([[0.04, -0.1], [0.1, 0.04]], 0.08, 0.2, 0.1),
        ([[0., 0.1], [-0.1, 0.]], 0., -0.2, 0.1),
        ([[0.2, -0.1], [0.1, -0.2]], 0., 0.2, 0.),
    ] {
        let mut sheet = affine(matrix);
        sheet.boost(Wind::new(0.2, 0.1).unwrap()).unwrap();
        let p = sheet.flow_patch([1, 1], [5, 4]).unwrap();
        close(p.area, 12.);
        close(p.angle.unwrap(), 0.);
        close(p.circulation(), 12. * curl);
        close(p.gradient.divergence(), div);
        close(p.gradient.swirling_strength(), spin);
        assert_eq!(sheet.flow_elements().len(), 48);
        for element in sheet.flow_elements() {
            let reading = sheet.at(element.center).unwrap();
            let g = element.gradient;
            close(g.divergence(), div);
            close(g.vorticity(), curl);
            close(reading.vorticity, g.vorticity());
            close(reading.divergence, g.divergence());
            close(g.swirling_strength(), spin);
            close(element.area, 0.5);
            for (u, v) in element.velocity.into_iter().zip(reading.velocity) {
                close(u, v);
            }
        }
    }
    close(
        VelocityGradient([[0.4, 0.1], [-0.5, 0.2]]).swirling_strength(),
        0.2,
    );
}

#[test]
fn rotation_angle_follows_a_material_contour() {
    let mut sheet = affine([[0.02, -0.1], [0.1, 0.02]]);
    let dt = sheet.time_step();
    sheet.advance().unwrap();
    let (a, b) = (1. + 0.02 * dt, 0.1 * dt);
    let patch = sheet.flow_patch([0, 0], [6, 4]).unwrap();
    close(patch.angle.unwrap(), b.atan2(a));
    close(patch.area, 24. * (a * a + b * b));
    for (lo, hi) in [
        ([0, 0], [7, 4]),
        ([0, 0], [6, 5]),
        ([2, 3], [2, 4]),
        ([2, 3], [4, 1]),
        ([0, 1], [usize::MAX, 2]),
    ] {
        assert!(sheet.flow_patch(lo, hi).is_none());
    }
    assert!(sheet.node_mass(0, usize::MAX).is_none());
    assert!(sheet.node_mass(7, 0).is_none());
}

#[test]
fn discrete_stokes_theorem_holds_on_a_deforming_boundary() {
    let mut sheet = affine([[0.02, 0.1], [0.03, -0.01]]);
    sheet.impulse([2., 1.], [0., 0.15], [0.4]).unwrap();
    sheet.impulse([3., 3.], [-0.3, 0.22], [0.1]).unwrap();
    for _ in 0..12 {
        sheet.advance().unwrap();
    }
    let before = sheet.balance();
    let time = sheet.tick();
    let patch = sheet.flow_patch([1, 1], [5, 3]).unwrap();
    let path = [
        (1, 1),
        (2, 1),
        (3, 1),
        (4, 1),
        (5, 1),
        (5, 2),
        (5, 3),
        (4, 3),
        (3, 3),
        (2, 3),
        (1, 3),
        (1, 2),
        (1, 1),
    ];
    let mut area = 0.;
    let mut integral = 0.;
    for edge in path.windows(2) {
        let get = |(x, y)| {
            let pos = sheet.node_position(x, y).unwrap();
            (pos, sheet.at(pos).unwrap().velocity)
        };
        let (p, u) = get(edge[0]);
        let (q, v) = get(edge[1]);
        area += 0.5 * (p[0] * q[1] - p[1] * q[0]);
        for j in 0..2 {
            integral += 0.5 * (u[j] + v[j]) * (q[j] - p[j]);
        }
    }
    assert!(integral.abs() > 0.01);
    close(patch.circulation(), integral);
    close(patch.area, area);
    assert_eq!(sheet.tick(), time);
    assert_eq!(sheet.balance(), before);
}

#[test]
fn light_alone_generates_local_rotation_without_net_momentum() {
    let mut sheet = ElasticSheet::<1>::uniform(11, 9, Material::REFERENCE, 0.05).unwrap();
    sheet
        .kick_with_work(0, 0.15, |[x, y]| if x == 5 && y == 4 { 1. } else { 0. })
        .unwrap();
    assert!(sheet.flow_elements().all(|e| e.velocity == [0.; 2]));
    for _ in 0..40 {
        sheet.advance().unwrap();
    }
    let b = sheet.balance();
    assert!(b.kinetic > 1e-7);
    close(b.momentum[0], 0.);
    close(b.momentum[1], 0.);
    close(b.angular_momentum, 0.);
    assert!(sheet
        .flow_elements()
        .any(|e| e.gradient.swirling_strength() > 1e-6));
    let left = sheet.flow_patch([3, 2], [5, 4]).unwrap().circulation();
    let right = sheet.flow_patch([5, 2], [7, 4]).unwrap().circulation();
    assert!(left * right < 0., "{left} and {right}");
}

#[test]
fn area_integrals_use_quadratic_speed_and_linear_temperature() {
    let mut sheet = affine([[0.1, 0.], [0., 0.2]]);
    let mut area = 0.;
    let mut speed2 = 0.;
    for (i, e) in sheet.flow_elements().enumerate() {
        assert_eq!(e.cell, [i / 2 % 6, i / 12]);
        area += e.area;
        speed2 += e.area * e.mean_square_speed;
        assert!(e.mean_square_speed >= e.velocity[0].powi(2) + e.velocity[1].powi(2));
        close(e.temperature_rise, 0.);
    }
    // Exact integral of 0.01(x−3)² + 0.04(y−2)² on the full rectangle.
    close(area, 24.);
    close(speed2 / area, 0.01 * 3. + 0.04 * 4. / 3.);
    let fresh = ElasticSheet::<1>::uniform(5, 5, Material::REFERENCE, 0.05).unwrap();
    let mut heated = fresh
        .with_dissipation(aether_optics::Dissipation {
            absorption_rate: 0.6,
            ..Default::default()
        })
        .unwrap();
    heated.impulse([2., 2.], [0.; 2], [0.5]).unwrap();
    heated.advance().unwrap();
    let mut max_temp = 0_f64;
    for e in heated.flow_elements() {
        let reading = heated.at(e.center).unwrap();
        close(e.temperature_rise, reading.temperature_rise);
        max_temp = max_temp.max(e.temperature_rise);
    }
    assert!(max_temp > 0.);
    sheet.advance().unwrap();
    close(sheet.node_mass(2, 2).unwrap(), 1.);
}
