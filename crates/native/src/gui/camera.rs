use super::*;

// Align cameras to a ground street near the selected point. In the XZ plan
// the traffic kernel drives on the positive lane offset side (-z tangent component, x tangent component).
pub(super) fn locate(city: &ModernCity, v: &mut View, focus: [f32; 2], mode: usize) -> bool {
    let mut nearest = None;
    let mut best = f32::INFINITY;
    for road in &city.hd_roads {
        let section = road.cross_section();
        if road.bridge
            || road.layer != 0
            || road.oneway
            || (mode == 0 && section.sidewalk_metres < 1.0)
        {
            continue;
        }
        let Some(a) = road.centreline.first() else {
            continue;
        };
        let [ax, az] = city.frame.to_local(*a);
        let length: f32 = road
            .centreline
            .windows(2)
            .map(|pair| {
                let [x, z] = city.frame.to_local(pair[0]);
                let [u, w] = city.frame.to_local(pair[1]);
                (x - u).hypot(z - w)
            })
            .sum();
        if length < 69. {
            continue;
        }
        let mut prev = [ax, az];
        let mut dist = 0.;
        for q in &road.centreline[1..] {
            let [x, z] = city.frame.to_local(*q);
            let d = (prev[0] - x).hypot(prev[1] - z);
            if d > 0.1 && dist + d >= 22. && dist < length - 22. {
                let (u, w) = ((x - prev[0]) / d, (z - prev[1]) / d);
                let t = ((focus[0] - prev[0]) * u + (focus[1] - prev[1]) * w)
                    .clamp((22. - dist).max(0.), (length - 22. - dist).min(d));
                let (px, pz) = (prev[0] + t * u, prev[1] + t * w);
                let score = (px - focus[0]).hypot(pz - focus[1])
                    + if road.width_metres < 18. { 24. } else { 0. };
                if score < best {
                    best = score;
                    nearest = Some((px, pz, u, w, road, section));
                }
            }
            prev = [x, z];
            dist += d;
        }
    }
    let Some((x, z, u, w, _, section)) = nearest else {
        return false;
    };
    let lane = section.lane_offset(1, 0);
    let (offset, height, pitch) = match mode {
        0 => (
            city_scene::network::kerb_half(&section) + section.sidewalk_metres * 0.75,
            1.80,
            0.068,
        ),
        1 => (lane, 1.53, 0.028),
        _ => (0., 102., -0.86),
    };
    let forward = if mode == 2 { 96. } else { 32. };
    let turn = if mode == 0 { 0.19 } else { 0. };
    v.eye = [x - w * offset, height, z + u * offset];
    v.target = [
        v.eye[0] + (u - w * turn) * forward,
        height + pitch * forward,
        v.eye[2] + (w + u * turn) * forward,
    ];
    v.radius = if mode == 2 { 240. } else { 170. };
    true
}

/// Move only along the pavement on a new snap. The walking target is
/// turned towards the shops, so recover the original road tangent first.
pub(super) fn space_walker(v: &mut View, geometry: &city_scene::mesh::SceneGeometry) {
    let [x, _, z] = v.eye;
    let dx = v.target[0] - x;
    let dz = v.target[2] - z;
    let len = dx.hypot(dz);
    let (u, w) = (dx / len, dz / len);
    let tangent = (u + 0.19 * w, w - 0.19 * u);
    let norm = tangent.0.hypot(tangent.1);
    let mut best = -1.;
    for step in 0..=12 {
        for t in [-0.5 * step as f32, 0.5 * step as f32] {
            let (a, b) = (x + t * tangent.0 / norm, z + t * tangent.1 / norm);
            let mut score = 4.0_f32;
            for g in &geometry.instances {
                let radius = if g.key.starts_with("tree/") {
                    0.42
                } else if g.key.starts_with("furniture/lamp") || g.key.starts_with("furniture/pole")
                {
                    0.18
                } else {
                    continue;
                };
                for i in &g.instances {
                    if i.y.abs() > 1. {
                        continue;
                    }
                    let (px, pz) = (i.x - a, i.z - b);
                    let along = (px * u + pz * w).clamp(0., 4.);
                    let clearance = (px - along * u).hypot(pz - along * w) - radius;
                    score = score.min(clearance.max(0.) + along * 0.14);
                }
            }
            if score > best {
                best = score;
                v.eye[0] = a;
                v.eye[2] = b;
                if score >= 0.85 {
                    return;
                }
            }
        }
    }
}

/// Only run on a new vehicle snap. Move along the lane tangent within the
/// approach margin, keeping the target fixed so a final render sees the exact
/// same district and traffic. Manual moves and restored cameras stay literal.
pub(super) fn space_driver(view: &mut View, geometry: &city_scene::mesh::SceneGeometry) {
    let [x, _, z] = view.eye;
    let dx = view.target[0] - x;
    let dz = view.target[2] - z;
    let len = dx.hypot(dz).max(0.001);
    let (u, w) = (dx / len, dz / len);
    let cars: Vec<_> = geometry
        .instances
        .iter()
        .filter(|g| g.key.starts_with("car/body"))
        .flat_map(|g| &g.instances)
        .filter(|car| car.y.abs() < 1.5 && ((car.z - z) * u - (car.x - x) * w).abs() < 1.85)
        .map(|car| (car.x - x) * u + (car.z - z) * w)
        .collect();
    // Prefer 12 m of headway, leaving at least 4 m behind the camera.
    // In a queue use the best local gap instead of crossing into another lane.
    let mut best = -1.;
    for i in 0..=24 {
        for offset in [-0.5 * i as f32, 0.5 * i as f32] {
            let score = cars.iter().fold(12.0_f32, |score, s| {
                let gap = *s - offset;
                score.min(if gap >= 0. {
                    gap
                } else {
                    -gap + 2. * (-gap - 4.).max(0.)
                })
            });
            if score > best {
                best = score;
                view.eye[0] = x + u * offset;
                view.eye[2] = z + w * offset;
                if best >= 12. {
                    return;
                }
            }
        }
    }
}

pub(super) fn adjust(v: &mut View, drag: egui::Vec2, m: [f32; 3]) {
    let [x, y, z] = v.eye;
    let [a, b, c] = v.target;
    let d = (a - x).hypot(c - z);
    let yaw = (c - z).atan2(a - x) - drag.x * 0.004;
    let pitch = ((b - y).atan2(d) + drag.y * 0.004).clamp(-1.45, 1.45);
    let (s, k) = yaw.sin_cos();
    v.eye = [
        x + k * m[0] - s * m[1],
        (y + m[2]).max(0.55),
        z + s * m[0] + k * m[1],
    ];
    v.target = [
        v.eye[0] + k * d,
        v.eye[1] + pitch.tan() * d,
        v.eye[2] + s * d,
    ];
}

#[cfg(test)]
mod tests {
    use super::*;
    fn view() -> View {
        View {
            lens: Default::default(),
            environment: Default::default(),
            render_scale: 0.,
            eye: [0., 1.8, 0.],
            target: [32., 2., 0.],
            sun: [0.2, 1., 0.1],
            exposure: 0.,
            samples: 1,
            bounces: 2,
            fov: 52.,
            radius: 175.,
            width: 960,
            height: 540,
        }
    }
    #[test]
    fn walker_avoids_foreground_pole_without_changing_target() {
        use city_scene::mesh::{Instance, InstanceGroup, SceneGeometry};
        let mut v = view();
        v.target = [32., 2., 32. * 0.19];
        let target = v.target;
        let mut geo = SceneGeometry::default();
        geo.instances.push(InstanceGroup {
            key: "furniture/lamp".into(),
            instances: vec![Instance::new(0.2, 0., 0., 0., 1., [1.; 3])],
        });
        space_walker(&mut v, &geo);
        assert!(v.eye[0].abs() > 0.5);
        assert!(v.eye[2].abs() < 0.001);
        assert_eq!(v.target, target);
    }
    #[test]
    fn driver_snap_respects_neighbouring_lanes_and_decks() {
        use city_scene::mesh::{Instance, InstanceGroup, SceneGeometry};
        let mut v = view();
        let mut geo = SceneGeometry::default();
        let car = |x, y, z| Instance::new(x, y, z, 0., 1., [1.; 3]);
        geo.instances.push(InstanceGroup {
            key: "car/body~2".into(),
            instances: vec![car(3., 0., 3.5), car(1., 9., 0.)],
        });
        space_driver(&mut v, &geo);
        assert_eq!(v.eye, view().eye);
        geo.instances[0].instances.push(car(4., 0., 0.));
        space_driver(&mut v, &geo);
        assert_eq!(v.eye, [-8., 1.8, 0.]);
        assert_eq!(v.target, view().target);
    }
    #[test]
    fn right_strafe_follows_raster_camera() {
        let mut v = view();
        let forward = raster::vec(v.target) - raster::vec(v.eye);
        adjust(&mut v, egui::Vec2::ZERO, [0., 1., 0.]);
        assert_eq!(v.eye, [0., 1.8, 1.]);
        assert_eq!(raster::vec(v.target) - raster::vec(v.eye), forward);
    }
    #[test]
    fn steep_drag_and_descent_keep_a_valid_camera() {
        let mut v = view();
        adjust(&mut v, egui::vec2(900., 3000.), [0., 0., -5.]);
        assert!(v.eye[1] > 0.15);
        assert!(v.validate().is_ok());
    }
}
