//! Deferred diffuse transport. A cosine-weighted sample cancels the
//! Lambertian 1/pi and cosine terms, leaving albedo as the path weight.
use super::weather::{Cover, Sky, StreetLights};
use super::{Shadow, UP, V, View, bvh::Scene, mul, rgb, vec};
use image::RgbImage;
use rayon::prelude::*;

#[derive(Clone, Copy, Default)]
pub(super) struct Surface {
    pub p: V,
    pub n: V,
    pub color: V,
    pub emission: V,
    pub glass: bool,
    pub cover: Cover,
    pub roughness: f32,
    pub leaf: bool,
    pub silk: bool,
}

fn linear(rgb: V) -> V {
    let c = rgb / 255.;
    mul(c, c)
}
fn rand(seed: &mut u32) -> f32 {
    *seed = seed.wrapping_mul(747796405).wrapping_add(2891336453);
    let v = ((*seed >> ((*seed >> 28) + 4)) ^ *seed).wrapping_mul(277803737);
    ((v >> 22) ^ v) as f32 / 4294967296.
}
fn hemisphere(n: V, seed: &mut u32) -> V {
    let r = rand(seed);
    let (s, c) = (rand(seed) * std::f32::consts::TAU).sin_cos();
    let t = n
        .cross(if n.y.abs() < 0.98 {
            UP
        } else {
            V::new(1., 0., 0.)
        })
        .normalized_or_up();
    (t * c + n.cross(t) * s) * r.sqrt() + n * (1. - r).sqrt()
}
fn sun(shadow: &Shadow, p: V, n: V, sky: Sky) -> V {
    let cosine = (-shadow.cam.forward).dot(n).max(0.);
    if cosine <= 0. || sky.solar == V::default() {
        return V::default();
    }
    sky.solar * (cosine * shadow.visibility(p + n * 0.075))
}
// Cook-Torrance direct specular term with GGX distribution, Schlick
// Fresnel and separable Smith masking. Dielectric surfaces only.
fn highlight(n: V, eye: V, l: V, roughness: f32) -> f32 {
    let nv = n.dot(eye).max(0.001);
    let nl = n.dot(l).max(0.);
    if nl <= 0. {
        return 0.;
    }
    let h = (eye + l).normalized_or_up();
    let a2 = roughness.powi(4);
    let nh = n.dot(h).clamp(0., 1.);
    let d = a2 / (1. + (a2 - 1.) * nh * nh).powi(2);
    let g = |x: f32| 2. * x / (x + (a2 + (1. - a2) * x * x).sqrt());
    let f = 0.04 + 0.96 * (1. - h.dot(eye).clamp(0., 1.)).powi(5);
    d * g(nv) * g(nl) * f / (4. * nv * nl)
}
fn gather(scene: &Scene, shadow: &Shadow, s: Surface, seed: &mut u32, bounces: u8, sky: Sky) -> V {
    let mut p = s.p;
    let mut n = s.n;
    let mut weight = V::new(1., 1., 1.);
    let mut total = V::default();
    for i in 0..=bounces {
        let d = hemisphere(n, seed);
        let Some(hit) = scene.trace(p + n * 0.035, d, 450.) else {
            total = total + mul(weight, sky.ambient(d));
            break;
        };
        if i == bounces {
            break;
        }
        p = hit.p;
        n = hit.n;
        weight = mul(weight, linear(hit.color));
        total = total + mul(weight, sun(shadow, p, n, sky));
        if weight.dot(weight) < 0.0001 {
            break;
        }
    }
    total
}
// Filter irradiance, never the albedo or sharp shadows. Reject across
// creases and across parallel but disconnected planes.
fn filter(light: &mut Vec<V>, surfaces: &[Surface], w: usize, h: usize) {
    let mut tmp = vec![V::default(); light.len()];
    for step in [1, 2, 4, 8] {
        tmp.par_chunks_mut(w).enumerate().for_each(|(y, row)| {
            for (x, c) in row.iter_mut().enumerate() {
                let idx = y * w + x;
                let a = surfaces[idx];
                if a.n == V::default() {
                    continue;
                }
                let mut sum = light[idx] * 4.;
                let mut count = 4.;
                for (dx, dy) in [
                    (-1, 0),
                    (1, 0),
                    (0, -1),
                    (0, 1),
                    (-1, -1),
                    (1, 1),
                    (-1, 1),
                    (1, -1),
                ] {
                    let u = (x as i32 + step * dx) as usize;
                    let v = (y as i32 + step * dy) as usize;
                    if u >= w || v >= h {
                        continue;
                    }
                    let j = v * w + u;
                    let b = surfaces[j];
                    let angle = a.n.dot(b.n);
                    if angle < 0.85 {
                        continue;
                    }
                    let delta = b.p - a.p;
                    let depth = a.n.dot(delta).abs();
                    let weight = if dx * dy == 0 { 2. } else { 1. } * angle
                        / (1. + depth * 20. + delta.dot(delta) * 0.08);
                    sum = sum + light[j] * weight;
                    count += weight;
                }
                *c = sum / count;
            }
        });
        std::mem::swap(light, &mut tmp);
    }
}
pub(super) fn display(v: V) -> V {
    // Soft shoulder in linear space followed by display gamma.
    let f = |x: f32| {
        let x = x.max(0.) * 1.40;
        let compressed = x * (0.58 + 1.35 * x) / (1. + 1.28 * x + 1.35 * x * x);
        compressed.powf(1. / 2.2) * 255.
    };
    V::new(f(v.x), f(v.y), f(v.z))
}
pub(super) fn resolve(
    scene: Option<&Scene>,
    surfaces: &[Surface],
    shadow: &Shadow,
    img: &mut RgbImage,
    view: &View,
    sky: Sky,
    lamps: Option<&StreetLights>,
) {
    let mut light: Vec<_> = surfaces
        .par_iter()
        .enumerate()
        .map(|(i, &s)| {
            if s.n == V::default() {
                return V::default();
            }
            let Some(scene) = scene else {
                return sky.ambient(UP) * (0.42 + s.n.y.max(0.) * 0.48)
                    + V::new(0.08, 0.07, 0.055) * sky.power;
            };
            let mut li = V::default();
            for k in 0..view.samples {
                let mut seed =
                    (i as u32).wrapping_mul(0x9e3779b9) ^ (k as u32).wrapping_mul(0x7f4a7c15);
                li = li + gather(scene, shadow, s, &mut seed, view.bounces, sky);
            }
            li / view.samples as f32
        })
        .collect();
    if scene.is_some() {
        filter(
            &mut light,
            surfaces,
            img.width() as usize,
            img.height() as usize,
        );
    }
    img.as_mut()
        .par_chunks_exact_mut(3)
        .enumerate()
        .for_each(|(i, pixel)| {
            let s = surfaces[i];
            if s.n == V::default() {
                return;
            }
            let eye = (vec(view.eye) - s.p).normalized_or_up();
            let direct = sun(shadow, s.p, s.n, sky);
            let mut diffuse = light[i] + direct;
            if s.leaf {
                // Thin leaves transmit some sunlight from the opposite side.
                let forward = (-eye.dot(-shadow.cam.forward)).max(0.).powi(4);
                let transmitted = mul(sun(shadow, s.p, -s.n, sky), V::new(0.53, 0.67, 0.27));
                diffuse = mul(diffuse, V::new(1.04, 1., 0.76))
                    + transmitted * (0.76 + 0.62 * forward)
                    + V::new(0.04, 0.055, 0.023) * sky.power;
            }
            if s.silk {
                // Scattered skylight through the drum, with a grazing fibre sheen.
                let rim = (1. - eye.dot(s.n).clamp(0., 1.)).powi(3);
                diffuse = diffuse
                    + mul(sun(shadow, s.p, -s.n, sky), V::new(0.38, 0.09, 0.04))
                    + V::new(0.32, 0.18, 0.13) * ((1. + rim) * sky.power);
            }
            let (surface, film) = s.cover.albedo(s.color, s.p, s.n, sky.env);
            let albedo = linear(surface);
            let mut color = mul(albedo, diffuse) + s.emission;
            if let Some(lamps) = lamps {
                let gloss = if s.glass || s.roughness < 0.3 {
                    0.55
                } else {
                    film
                };
                color = color + lamps.illuminate(s.p, s.n, eye, albedo, gloss) * sky.lamps;
            }
            if s.silk {
                color = color
                    + V::new(0.14, 0.054, 0.036) * (1. - eye.dot(s.n).clamp(0., 1.)).powi(4)
                    + mul(V::new(1.6, 0.62, 0.22), albedo) * sky.lamps;
            }
            if s.roughness < 1. {
                color = color + direct * highlight(s.n, eye, -shadow.cam.forward, s.roughness);
            }
            // Clearcoat retains reflected sky even over very dark vehicle paint.
            if s.glass || s.roughness <= 0.27 || film > 0.01 {
                let normal = if film > 0.01 {
                    s.n.lerp(UP, 0.95).normalized_or_up()
                } else {
                    s.n
                };
                let cosine = eye.dot(normal).clamp(0., 1.);
                let ray = normal * (2. * cosine) - eye;
                let spec = match scene.and_then(|scene| scene.trace(s.p + s.n * 0.035, ray, 850.)) {
                    Some(hit) => mul(
                        linear(hit.color),
                        sun(shadow, hit.p, hit.n, sky) + sky.ambient(hit.n) * 0.55,
                    ),
                    None => sky.radiance(ray),
                };
                let f0 = if film > 0.01 {
                    0.022
                } else if s.glass {
                    0.14
                } else {
                    0.052
                };
                let fresnel = f0 + (1. - f0) * (1. - cosine).powi(5);
                let factor = if film > 0.01 { film * 0.73 } else { 1. };
                color = color.lerp(spec, fresnel * factor);
            }
            let haze = 1. - (-s.p.distance(vec(view.eye)) * sky.env.extinction()).exp();
            let air = sky.horizon(-eye);
            pixel.copy_from_slice(&rgb(display(color.lerp(air, haze) * view.exposure.exp2())).0);
        });
}

#[cfg(test)]
mod tests {
    use super::super::{Camera, Vertex};
    use super::*;
    #[test]
    fn red_wall_returns_warm_light_only_when_bounces_are_enabled() {
        let shadow = Shadow {
            cam: Camera::new(V::new(2., 4., 0.), V::default(), 8, 8, 1., false),
            z: vec![f32::INFINITY; 64],
        };
        // The test point faces a vertical red panel at x=-1.
        let s = Surface {
            p: V::default(),
            n: V::new(-1., 0., 0.),
            ..Surface::default()
        };
        let mut scene = Scene::default();
        let vertex = |y, z| Vertex {
            shading: V::default(),
            p: V::new(-1., y, z),
            uv: V::default(),
        };
        scene.add(
            [vertex(-200., -200.), vertex(200., 0.), vertex(-200., 200.)],
            "cnres.paint",
            V::new(1., 0., 0.),
        );
        scene.build();
        let mut seed = 42;
        let sky = Sky::new(-shadow.cam.forward, Default::default());
        assert_eq!(gather(&scene, &shadow, s, &mut seed, 0, sky), V::default());
        let mut seed = 42;
        let bounced = gather(&scene, &shadow, s, &mut seed, 1, sky);
        assert!(bounced.x > 0.1 && bounced.x > 5. * bounced.y && bounced.x > 5. * bounced.z);
    }
    #[test]
    fn samples_stay_on_the_unit_hemisphere() {
        let mut seed = 73;
        for n in [UP, -UP, V::new(1., 0., 0.)] {
            for _ in 0..500 {
                let d = hemisphere(n, &mut seed);
                assert!(d.dot(n) >= 0. && (d.length() - 1.).abs() < 1e-5);
            }
        }
    }
}

#[cfg(test)]
mod physical_tests {
    use super::*;
    #[test]
    fn specular_is_finite_at_grazing_angles_and_zero_for_backlighting() {
        for r in [0.18, 0.27, 0.57, 0.68] {
            let eye = V::new(1., 0., 0.);
            assert_eq!(highlight(UP, eye, -UP, r), 0.);
            assert!(highlight(UP, eye, UP, r).is_finite());
            assert!(highlight(UP, UP, UP, r) > highlight(UP, eye, UP, r));
        }
    }
}

#[cfg(test)]
mod camera_tests {
    use super::*;
    #[test]
    fn sun_is_finite_and_neutral_ramp_stays_monotone() {
        let s = V::new(0.05, 0.01, 1.).normalized_or_up();
        let sky = Sky::new(s, Default::default());
        let glare = sky.radiance(s);
        assert!(glare.is_finite() && glare.x > sky.radiance(-s).x);
        let mut last = 0.;
        for stop in -14..=14 {
            let x = 2_f32.powi(stop);
            let c = display(V::new(x, x, x));
            assert!(c.is_finite() && c.x >= last && c.x <= 255.);
            assert_eq!(c.x, c.z);
            last = c.x;
        }
    }
}
