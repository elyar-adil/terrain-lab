use super::*;

// Align cameras to a ground street near the selected point. In the XZ plan
// the traffic kernel drives on the positive lane offset side (-z tangent component, x tangent component).
pub(super) fn locate(city: &ModernCity, v: &mut View, focus: [f32; 2], mode: usize) -> bool {
    let mut nearest = None;
    let mut best = f32::INFINITY;
    for road in &city.hd_roads {
        let section = road.cross_section();
        if road.bridge || road.layer != 0 || road.oneway || section.sidewalk_metres < 1.0 {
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
    let Some((x, z, u, w, road, section)) = nearest else {
        return false;
    };
    let lane = road
        .lanes
        .iter()
        .filter(|l| l.direction == 1 && l.width_metres >= 2.6)
        .map(|l| l.offset_metres.abs())
        .min_by(f32::total_cmp)
        .unwrap_or(2.);
    let (offset, height, pitch) = match mode {
        0 => (
            road.width_metres * 0.5 - section.sidewalk_metres * 0.41,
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
