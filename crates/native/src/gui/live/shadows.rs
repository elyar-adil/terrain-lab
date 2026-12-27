//! Two stable orthographic cascades. A near region follows the camera in
//! whole shadow texels. Its depth can therefore be cached across small pans
//! and moving traffic can be added without redrawing the static district.
use super::*;
use city_scene::math::Vec3;

pub(super) const NEAR_SIZE: i32 = 1536;
const HALF_METRES: f32 = 48.;
const STEP: f32 = 16.;

pub(super) fn maps(g: &Gl, n: i32) -> std::result::Result<[Texture; 2], String> {
    unsafe {
        let base = g.create_texture()?;
        allocate(g, base, n, n, true);
        let active = g.create_texture()?;
        allocate(g, active, n, n, true);
        g.tex_parameter_i32(
            gl::TEXTURE_2D,
            gl::TEXTURE_COMPARE_MODE,
            gl::COMPARE_REF_TO_TEXTURE as i32,
        );
        for filter in [gl::TEXTURE_MIN_FILTER, gl::TEXTURE_MAG_FILTER] {
            g.tex_parameter_i32(gl::TEXTURE_2D, filter, gl::LINEAR as i32);
        }
        Ok([base, active])
    }
}

#[derive(Clone, Copy)]
pub(super) struct Near {
    pub projection: [f32; 3],
    pub focus: [f32; 2],
    x: Vec3,
    y: Vec3,
    anchor: Vec3,
}

impl Near {
    pub fn new(eye: Vec3, target: Vec3, sun: Vec3, anchor: Vec3) -> Self {
        let x = (-sun).cross(Vec3::new(0., 1., 0.)).normalized_or_up();
        let y = x.cross(-sun);
        let focus = eye + (target - eye).normalized_or_up() * 18.;
        let snap = |axis: Vec3| (axis.dot(focus) / STEP).round() * STEP - axis.dot(anchor);
        let centre = focus - anchor;
        Self {
            projection: [snap(x), snap(y), HALF_METRES],
            focus: [x.dot(centre), y.dot(centre)],
            x,
            y,
            anchor,
        }
    }
    pub fn contains(self, p: Vec3, r: f32) -> bool {
        let p = p - self.anchor;
        let [x, y, w] = self.projection;
        (p.dot(self.x) - x).abs() <= w + r && (p.dot(self.y) - y).abs() <= w + r
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stable_world_texels_across_motion_and_tile_changes() {
        let sun = Vec3::new(0.8, 0.6, 0.);
        let eye = Vec3::new(20., 2., -51.);
        let target = Vec3::new(104., 2., -51.);
        let a = Near::new(eye, target, sun, target);
        let b = Near::new(eye + Vec3::new(0.02, 0., 0.), target, sun, target);
        assert_eq!(a.projection, b.projection);
        let coord = |map: Near| {
            (map.x.dot(eye - map.anchor) - map.projection[0]) * NEAR_SIZE as f32
                / (2. * map.projection[2])
        };
        let c = Near::new(eye, target + Vec3::new(0., 0., 40.), sun, eye);
        let delta = coord(a) - coord(c);
        assert!((delta - delta.round()).abs() < 0.0001);
        assert!(a.contains(eye, 0.));
        assert!(a.contains(eye + sun * 96., 0.));
        assert!(!a.contains(eye + Vec3::new(0., 0., 140.), 4.));
    }
}
