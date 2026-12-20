//! Material detail anchored in metre coordinates. Remains stationary across views.
use super::{V, hash, mul};

fn smooth(t: f32) -> f32 {
    let x = t.clamp(0., 1.);
    x * x * (3. - 2. * x)
}
pub(super) fn noise(x: f32, z: f32) -> f32 {
    let u = smooth(x - x.floor());
    let v = smooth(z - z.floor());
    let mix = |a, b, t| a + (b - a) * t;
    mix(
        mix(hash(x, z), hash(x + 1., z), u),
        mix(hash(x, z + 1.), hash(x + 1., z + 1.), u),
        v,
    )
}

pub(super) fn wear(uv: V) -> f32 {
    let r = ((uv.x - 0.5).abs() - 0.30).abs();
    1. - 0.18 * smooth(1. - r / 0.17) * smooth(uv.y.min(1. - uv.y) * 6.)
}

pub(super) fn asphalt(p: V) -> f32 {
    let (x, z) = (p.x, p.z);
    let coarse = noise(x * 0.23, z * 0.23);
    let grit = noise(x * 13., z * 13.);
    let fine = hash(x * 135., z * 135.);
    let age = noise(x * 0.51, z * 0.51);
    // Sparse branching bitumen seams, with fractured edges at three scales.
    let warp = noise(x * 3., z * 3.) * 0.10 + grit * 0.036;
    let joint = (noise(x * 0.75, z * 0.75) + warp - 0.51).abs();
    let seal = smooth((0.016 - joint) * 100.) * smooth((age - 0.55) * 6.);
    (0.68 + 0.23 * coarse + 0.13 * age + 0.12 * grit + 0.15 * fine) * (1. - 0.51 * seal)
}

pub(super) fn bark(p: V) -> V {
    let u = p.x * 0.87 + p.z * 0.62;
    let warp = noise(u * 7., p.y * 3.) * 0.055;
    let ridge = noise((u + warp) * 44., p.y * 6.);
    let groove = noise(u * 118., p.y * 21.);
    V::new(89., 76., 60.) * (0.52 + 0.55 * ridge + 0.42 * groove)
}

// Unpack the shopfront's sRGB-encoded local coordinates and intersect a ray
// with the walls of a recessed display. Only the front glass reflects the street.
pub(super) fn shop(sample: V, id: u8, ray: V, n: V, tangent: V, seed: V) -> V {
    let decode = |c: f32| {
        let c = c / 255.;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    let width = if decode(sample.z) > 0.91 { 8.2 } else { 4. };
    let height = 2.94;
    let x = decode(sample.x) * width;
    let y = decode(sample.y) * height;
    let style = hash(id as f32, seed.y * 255.);
    let depth = 3.4 + style * 3.2;
    let dx = ray.dot(tangent);
    let dy = ray.y;
    let dz = (-ray.dot(n)).max(1e-5);
    let to_wall = |s: f32, d: f32, end: f32| {
        if d.abs() < 1e-6 {
            f32::INFINITY
        } else if d > 0. {
            (end - s) / d
        } else {
            -s / d
        }
    };
    let t = to_wall(x, dx, width)
        .min(to_wall(y, dy, height))
        .min(depth / dz);
    let (a, b, c) = (x + t * dx, y + t * dy, t * dz);
    let kind = ((1. - seed.x) * 255.).round() as i32;
    let lamp =
        V::new(1., 0.65, 0.37).lerp(V::new(0.8, 0.91, 1.), if kind == 2 { 0.1 } else { style });
    // Counters sit forward of the back wall. Keep one side clear for entry.
    if kind == 2 {
        let k = 1.72 / dz;
        let xx = x + k * dx;
        let yy = y + k * dy;
        if k < t && (0.15..width * 0.71).contains(&xx) && yy < 1.07 {
            let batten = if xx.rem_euclid(0.084) < 0.015 {
                0.5
            } else {
                1.
            };
            return lamp * if yy > 0.995 { 0.24 } else { 0.092 * batten };
        }
    }
    let falloff = 1. - (c / depth) * 0.49;
    if b >= height - 0.001 {
        let strip = if kind == 0 {
            (a - 0.7).rem_euclid(1.45) < 0.09 && c.rem_euclid(1.65) > 0.32
        } else {
            (a.rem_euclid(1.3) - 0.65).hypot(c.rem_euclid(1.6) - 0.8) < 0.135
        };
        return lamp * if strip { 2.2 } else { 0.085 * falloff };
    }
    if b < 0.001 {
        let joint = a.rem_euclid(0.65) < 0.009 || c.rem_euclid(0.65) < 0.009;
        return lamp * if joint { 0.029 } else { 0.064 };
    }
    let along = if c >= depth - 0.001 { a } else { c };
    if kind == 1 {
        // Privacy film, ribbed timber partitions and framed mirrors.
        if (0.63..1.62).contains(&y) {
            return lamp * 0.093;
        }
        let u = along.rem_euclid(1.28);
        if (0.19..1.09).contains(&u) && (0.78..2.19).contains(&b) {
            return lamp * if u < 0.235 || u > 1.045 { 0.25 } else { 0.038 };
        }
        return lamp
            * if along.rem_euclid(0.093) < 0.016 {
                0.012
            } else {
                0.045 * falloff
            };
    }
    if kind == 2 {
        // Illuminated menu boxes over the service counter.
        let u = along.rem_euclid(1.15);
        if c >= depth - 0.001 && (1.59..2.43).contains(&b) && u > 0.066 {
            let photo = (u - 0.58).hypot(b - 2.12) < 0.245;
            let price = b < 1.81 && u > 0.32 && u < 0.8 && b.rem_euclid(0.08) < 0.039;
            return if photo {
                V::new(0.28, 0.107, 0.03)
            } else if price {
                lamp * 0.64
            } else {
                lamp * 0.067
            };
        }
        return lamp * if b < 1.2 { 0.015 } else { 0.09 * falloff };
    }
    if kind == 3 {
        let i = (along * 3.6).floor();
        let h = 1.8 + 0.32 * hash(i, 42.);
        if (1.93..2.).contains(&b) {
            return lamp * 0.27;
        }
        if b > 0.67 && b < h && (along * 3.6).fract() > 0.06 {
            return mul(
                lamp,
                V::new(0.17, 0.076, 0.042).lerp(V::new(0.06, 0.09, 0.15), hash(i, 47.)),
            ) * falloff;
        }
    }
    if kind == 3 || !(0.36..=2.24).contains(&b) || along < 0.45 || along.rem_euclid(2.62) < 0.25 {
        return lamp * (0.025 + style * 0.075);
    }
    let shelf = b / 0.32;
    if shelf.fract() < 0.10 || along.rem_euclid(1.25) < 0.038 {
        return lamp * 0.018;
    }
    let col = along / 0.152;
    let stock = hash(col + style * 23., shelf);
    if shelf.fract() > 0.58 + stock * 0.39 || col.fract() < 0.08 {
        return lamp * 0.009;
    }
    let pack = V::new(0.87, 0.24, 0.09).lerp(V::new(0.45, 0.75, 0.75), hash(shelf, col * 0.22));
    mul(lamp, pack) * ((0.05 + 0.32 * stock) * falloff)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tracks_are_paired_and_fade_into_unpainted_asphalt() {
        let at = |u, v| wear(V::new(u, v, 0.));
        assert!(at(0.2, 0.5) < 0.9);
        assert!((at(0.2, 0.5) - at(0.8, 0.5)).abs() < 1e-5);
        for (u, v) in [(0.5, 0.5), (0.2, 0.), (0.8, 1.), (1., 0.5)] {
            assert_eq!(at(u, v), 1.);
        }
    }
    #[test]
    fn grazing_rays_and_parallel_room_axes_are_finite() {
        for d in [
            V::new(0., 0., -1.),
            V::new(1., 0., -0.0001),
            V::new(0., -1., -0.02),
        ] {
            for tag in 0..4 {
                let a = shop(
                    V::new(159., 142., 249.),
                    14,
                    d,
                    V::new(0., 0., 1.),
                    V::new(1., 0., 0.),
                    V::new(1. - tag as f32 / 255., 0.95, 1.),
                );
                assert!(a.is_finite());
            }
        }
    }
}
