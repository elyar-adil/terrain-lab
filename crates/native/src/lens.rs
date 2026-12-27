//! Square-pixel camera, principal point at frame centre. The radial term
//! follows SIMPLE_RADIAL in normalized camera coordinates.
use crate::{Result, View};
use city_scene::math::Vec3;
use image::RgbImage;
use serde::{Deserialize, Serialize};

#[derive(Default, Debug, Copy, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct Lens {
    pub roll_degrees: f32,
    pub k1: f32,
}

impl Lens {
    pub fn validate(self, v: &View) -> Result<()> {
        if !(-180.0..=180.).contains(&self.roll_degrees) || !(-0.5..=0.5).contains(&self.k1) {
            return Err("invalid lens.rollDegrees or lens.k1".into());
        }
        // Stay on the monotone branch of the radial curve all the way
        // to the image corners. Negative k1 otherwise admits two rays.
        let t = (v.fov.to_radians() * 0.5).tan();
        let r2 = t * t * (1. + (v.width as f32 / v.height as f32).powi(2));
        if self.k1 * r2 < -0.14 {
            return Err("barrel distortion folds inside the frame".into());
        }
        Ok(())
    }

    pub fn right(self, forward: Vec3) -> Vec3 {
        let r = forward.cross(Vec3::new(0., 1., 0.)).normalized_or_up();
        let (s, c) = self.roll_degrees.to_radians().sin_cos();
        r * c + r.cross(forward) * s
    }

    /// Return the undistorted radius divided by the sensor radius.
    pub fn inverse_scale(self, r2: f32) -> f32 {
        let k = (r2 * self.k1).max(-0.14);
        let mut scale = 1.;
        for _ in 0..6 {
            let t = k * scale * scale;
            scale -= (scale * (1. + t) - 1.) / (1. + 3. * t);
        }
        scale
    }

    /// Enlarge the pinhole frustum for barrel distortion. This keeps the
    /// output field of view and fills every corner from actual geometry.
    pub fn overscan(self, t: f32, aspect: f32) -> f32 {
        self.inverse_scale(t * t * (1. + aspect * aspect)).max(1.)
    }

    pub fn develop(self, src: RgbImage, t: f32) -> RgbImage {
        if self.k1 == 0. {
            return src;
        }
        let (w, h) = src.dimensions();
        let (cx, cy) = (w as f32 * 0.5, h as f32 * 0.5);
        let focal = cy / t;
        let extra = self.overscan(t, cx / cy);
        RgbImage::from_fn(w, h, |x, y| {
            let (u, v) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
            let k = self.inverse_scale((u * u + v * v) / (focal * focal)) / extra;
            let a = (cx + u * k - 0.5).clamp(0., w as f32 - 1.);
            let b = (cy + v * k - 0.5).clamp(0., h as f32 - 1.);
            let (x0, y0) = (a as u32, b as u32);
            let (x1, y1) = ((x0 + 1).min(w - 1), (y0 + 1).min(h - 1));
            let (fx, fy) = (a.fract(), b.fract());
            image::Rgb(std::array::from_fn(|j| {
                let row = |y| (1. - fx) * src[(x0, y)][j] as f32 + fx * src[(x1, y)][j] as f32;
                ((1. - fy) * row(y0) + fy * row(y1)).round() as u8
            }))
        })
    }
}

#[test]
fn inverse_reaches_the_last_pixel_and_is_monotone() {
    for k1 in [-0.14, -0.047, 0., 0.5] {
        let lens = Lens {
            k1,
            ..Default::default()
        };
        let mut prev = -1.;
        for i in 0..=100 {
            let r = i as f32 * 0.01;
            let a = r * lens.inverse_scale(r * r);
            assert!((a * (1. + k1 * a * a) - r).abs() < 0.00001 && a > prev);
            prev = a;
        }
    }
}
