//! Native wearing course. One texel is 1.5 mm. Alpha encodes 0–2 mm of
//! relief so the exposed face of a chip and its lighting stay registered.
use super::V;
use city_scene::{BakedTexture, math::Rng};
use std::sync::OnceLock;

const SIZE: usize = 1024;
const TILE: f32 = SIZE as f32 * 0.0015;

pub(super) fn bake() -> BakedTexture {
    let mut rng = Rng::new(0x261d_0004);
    let mut rgba = [55, 56, 58, 12].repeat(SIZE * SIZE);
    // Scatter successively larger crushed stone into fine mastic. The highest
    // face wins at overlaps. Wrap each face, including its bevel, at tile edges.
    for (count, min_mm, max_mm) in [(245_000, 2., 5.), (52_000, 5., 9.), (6_500, 9., 13.)] {
        for _ in 0..count {
            let x = rng.unit() * SIZE as f32;
            let y = rng.unit() * SIZE as f32;
            let r = rng.range(min_mm, max_mm) / 3.;
            let (s, c) = rng.range(0., std::f32::consts::TAU).sin_cos();
            let elongation = rng.range(1., 1.85);
            let cut = rng.range(0.75, 1.25);
            let shear = rng.range(-0.32, 0.32);
            let crown = rng.range(54., 125.) + 10. * r;
            let tilt = rng.range(-0.22, 0.22);
            // Dark basalt, weathered limestone and occasional pale quartz.
            let (value, warmth) = match rng.int(100) {
                0..=1 => (rng.range(119., 156.), 5.),
                2..=44 => (rng.range(86., 112.), rng.range(0., 6.)),
                _ => (rng.range(56., 84.), rng.range(-4., 1.)),
            };
            let span = (r * 1.25 + 0.5).ceil() as i32;
            for iy in y as i32 - span..=y as i32 + span {
                let dy = iy as f32 + 0.5 - y;
                for ix in x as i32 - span..=x as i32 + span {
                    let dx = ix as f32 + 0.5 - x;
                    let u = (c * dx + s * dy) / r;
                    let v = (c * dy - s * dx) * elongation / r;
                    // Clip the four corners unequally to form a fractured face.
                    let d = u
                        .abs()
                        .max((v + shear * u).abs())
                        .max((0.76 * u + 0.68 * v).abs())
                        .max((0.83 * v - 0.68 * u).abs() / cut);
                    if d >= 1. {
                        continue;
                    }
                    let i = (iy as usize % SIZE * SIZE + ix as usize % SIZE) * 4;
                    let edge = ((1. - d) * r * 1.1).min(1.);
                    let h = 12. + crown * edge * (1. + tilt * u);
                    if h <= rgba[i + 3] as f32 {
                        continue;
                    }
                    // Rolling leaves binder on the shoulders of each stone.
                    // The worn face has a small fracture across its high side.
                    let a = edge.sqrt() * (1. - 0.26 * d * d);
                    let facet = (u * shear + v * tilt - 0.08).clamp(-0.12, 0.12);
                    let face = value * (1. + facet - 0.045 * u.abs());
                    let l = 55. + (face - 55.) * a;
                    rgba[i..i + 4].copy_from_slice(&[
                        (l + warmth * a) as u8,
                        (l + 1.) as u8,
                        (l + 2. - warmth * a) as u8,
                        h as u8,
                    ]);
                }
            }
        }
    }
    BakedTexture {
        name: "ground/asphalt".into(),
        width: SIZE,
        height: SIZE,
        tile_width_m: TILE,
        tile_height_m: TILE,
        has_normal_source: true,
        rgba,
    }
}

// CPU counterpart to GL's trilinear filtering. Store floating point averages
// so the smaller levels converge to the same albedo as the full tile.
fn mips(texture: &BakedTexture) -> &'static [Vec<[f32; 4]>] {
    static MIPS: OnceLock<Vec<Vec<[f32; 4]>>> = OnceLock::new();
    MIPS.get_or_init(|| {
        let mut levels: Vec<Vec<[f32; 4]>> = vec![];
        let mut size = SIZE;
        while size > 1 {
            let mut next = Vec::with_capacity(size * size / 4);
            for y in (0..size).step_by(2) {
                for x in (0..size).step_by(2) {
                    let i = y * size + x;
                    let get = |i: usize, k: usize| match levels.last() {
                        Some(prev) => prev[i][k],
                        None => texture.rgba[4 * i + k] as f32,
                    };
                    next.push(std::array::from_fn(|k| {
                        (get(i, k) + get(i + 1, k) + get(i + size, k) + get(i + size + 1, k)) * 0.25
                    }));
                }
            }
            levels.push(next);
            size /= 2;
        }
        levels
    })
}

pub(super) fn sample(texture: &BakedTexture, p: V, pixel: f32, normal: &mut V) -> V {
    let levels = mips(texture);
    let lod = (pixel * SIZE as f32 / TILE)
        .max(1.)
        .log2()
        .min(levels.len() as f32);
    let x = (p.x + 0.081 * (p.z * 1.73).sin()) / TILE;
    let y = (p.z + 0.067 * (p.x * 2.17).sin()) / TILE;
    let at = |level: usize| {
        let size = SIZE >> level;
        let u = x * size as f32 - 0.5;
        let v = y * size as f32 - 0.5;
        let get = |x: f32, y: f32| {
            let i = y.floor() as i32 as usize % size * size + x.floor() as i32 as usize % size;
            if level == 0 {
                std::array::from_fn(|k| texture.rgba[4 * i + k] as f32)
            } else {
                levels[level - 1][i]
            }
        };
        let a = get(u, v);
        let b = get(u + 1., v);
        let c = get(u, v + 1.);
        let d = get(u + 1., v + 1.);
        let (fx, fy) = (u - u.floor(), v - v.floor());
        let channel = |k: usize| {
            (a[k] * (1. - fx) + b[k] * fx) * (1. - fy) + (c[k] * (1. - fx) + d[k] * fx) * fy
        };
        let slope = V::new(
            (b[3] - a[3]) * (1. - fy) + (d[3] - c[3]) * fy,
            0.,
            (c[3] - a[3]) * (1. - fx) + (d[3] - b[3]) * fx,
        ) * (0.002 * size as f32 / (255. * TILE));
        (V::new(channel(0), channel(1), channel(2)), slope)
    };
    let (a, da) = at(lod as usize);
    let (b, db) = at((lod as usize + 1).min(levels.len()));
    *normal = (*normal - da.lerp(db, lod.fract()) * 0.64).normalized_or_up();
    a.lerp(b, lod.fract())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aggregate_relief_and_distant_average() {
        let tile = bake();
        let mut normal = V::new(0., 1., 0.);
        let far = sample(&tile, V::default(), 4., &mut normal);
        assert_eq!(normal, V::new(0., 1., 0.));
        assert_eq!(far, sample(&tile, V::new(-2., 0., 7.), 2., &mut normal));
        // The shader subtracts this mean before applying its age tint.
        let mean = V::new(0.267, 0.270, 0.273) * 255.;
        assert!(far.distance(mean) < 1., "{far:?}");
        let bright = tile.rgba.chunks_exact(4).filter(|p| p[1] > 115).count();
        assert!((1000..13000).contains(&bright), "{bright} pale texels");
        let mut relief = 0;
        for i in 0..128 {
            let mut n = V::new(0., 1., 0.);
            sample(&tile, V::new(i as f32 * 0.009, 0., -1.2), 0.001, &mut n);
            if n.y < 0.998 {
                relief += 1;
            }
        }
        assert!(relief > 20);
    }
}
