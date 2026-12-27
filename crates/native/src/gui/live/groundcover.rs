//! Instanced near-field growth. The source triangles are the actual soil,
//! flower and shrub meshes, so neither the camera nor the district cut
//! determines which side of the kerb gets planted.
use super::Batch;
use city_scene::math::{Rng, Vec3};
use city_scene::mesh::{InstanceGroup, MeshBuilder, MeshGroup, SceneGeometry};
use std::f32::consts::TAU;
mod tiles;
use tiles::Beds;

const GRASS: &str = "detail/grass";
const SHORT_GRASS: &str = "detail/grass_mid";
const UNDERGROWTH: &str = "detail/undergrass";
const FLOWER: &str = "detail/flower";
const LEAF: &str = "detail/foliage";
const UP: Vec3 = Vec3::new(0., 1., 0.);
type Transform = [f32; 15];

struct Patch {
    a: Vec3,
    u: Vec3,
    v: Vec3,
    min: [f32; 2],
    max: [f32; 2],
    seed: u32,
    count: usize,
    colour: [f32; 3],
}

impl Patch {
    fn sample(&self, rng: &mut Rng) -> Vec3 {
        let t = rng.unit().sqrt();
        let s = rng.unit();
        self.a + self.u * (t * s) + self.v * (t * (1. - s))
    }
}

fn patches(m: &MeshGroup, seed: u32, density: f32, colour: [f32; 3], mut add: impl FnMut(Patch)) {
    let pos = |k: u32| {
        let i = k as usize * 3;
        Vec3::new(m.positions[i], m.positions[i + 1], m.positions[i + 2])
    };
    for tri in m.indices.chunks_exact(3) {
        let (a, b, c) = (pos(tri[0]), pos(tri[1]), pos(tri[2]));
        let (u, v) = (b - a, c - a);
        let cross = u.cross(v);
        let area = if m.material == "median.plant" {
            cross.y.abs()
        } else {
            cross.length()
        } * 0.5;
        if area < 0.000001 {
            continue;
        }
        let mut hash = seed;
        for p in [a, b, c] {
            for k in [p.x, p.y, p.z] {
                hash = (hash ^ (k * 1000.).round() as i32 as u32).wrapping_mul(16777619);
            }
        }
        let count = (density * area + Rng::new(hash ^ 119).unit()) as usize;
        if count == 0 && m.material != "median.plant" {
            continue;
        }
        add(Patch {
            a,
            u,
            v,
            min: [a.x.min(b.x).min(c.x), a.z.min(b.z).min(c.z)],
            max: [a.x.max(b.x).max(c.x), a.z.max(b.z).max(c.z)],
            seed: hash,
            count,
            colour,
        });
    }
}

#[derive(Default)]
pub(super) struct Garden {
    beds: [Beds; 2],
    centre: Option<[i32; 3]>,
    seed: u32,
}

impl Garden {
    pub(super) fn prepare(&mut self, geo: &SceneGeometry, seed: u32) -> SceneGeometry {
        *self = Self::default();
        self.seed = seed;
        let mut builder = MeshBuilder::new();
        for m in &geo.meshes {
            match m.material.as_str() {
                "median.plant" => patches(m, seed, 0., [1.; 3], |t| self.beds[0].insert(t)),
                "hedge" => shrub(m, &mut builder),
                "flowers/red" | "flowers/pink" | "flowers/yellow" => {
                    let tint = match m.material.as_str() {
                        "flowers/pink" => [0.98, 0.095, 0.48],
                        "flowers/red" => [0.94, 0.042, 0.12],
                        _ => [1., 0.76, 0.038],
                    };
                    patches(m, seed, 114., tint, |t| self.beds[1].insert(t));
                }
                _ => (),
            }
        }
        if !self.beds[1].is_empty() {
            flower(&mut builder);
            builder.bind(FLOWER, FLOWER);
        }
        if !self.beds[0].is_empty() {
            middle_grass(&mut builder);
            builder.bind(SHORT_GRASS, GRASS);
            undergrowth(&mut builder);
            builder.bind(UNDERGROWTH, GRASS);
        }
        let mut details = builder.build();
        if !self.beds[0].is_empty() {
            details.meshes.push(grass());
            details.instances.push(InstanceGroup {
                key: GRASS.into(),
                instances: vec![],
            });
        }
        details
    }
    pub(super) fn populate(&mut self, batches: &mut [Batch], eye: [f32; 3]) {
        let centre = eye.map(|v| (v / 2.).round() as i32);
        if self.centre == Some(centre) {
            return;
        }
        self.centre = Some(centre);
        // Collect the outer ring once. Both denser layers reuse its exact
        // transforms. Keep a one-metre margin for motion inside the cell.
        let mut roots = Vec::new();
        self.beds[0].populate(centre, self.seed, true, &mut roots);
        for b in batches {
            match b.kind {
                81 => self.beds[1].populate(centre, self.seed, false, &mut b.instances),
                80 | 83 | 84 => {
                    let range = range(b.kind);
                    b.instances.clear();
                    b.instances.extend(roots.iter().filter(|v| {
                        let d = [v[0], v[1], v[2]]
                            .into_iter()
                            .zip(centre)
                            .map(|(p, c)| ((p - 2. * c as f32).abs() - 1.).max(0.).powi(2))
                            .sum::<f32>();
                        d <= range * range
                    }));
                }
                _ => (),
            }
        }
    }
}

pub(super) fn range(kind: i32) -> f32 {
    match kind {
        80 => 7.,
        81 => 11.,
        82 => 13.,
        83 => 3.2,
        84 => 15.,
        _ => unreachable!(),
    }
}

// At driving distance individual stems become subpixel. Keep the silhouette
// and coverage of the tuft using eight tapering fans on its original root.
fn middle_grass(b: &mut MeshBuilder) {
    let mut rng = Rng::new(716);
    for i in 0..8 {
        let a = 2.4 * i as f32;
        let base = axis(a) * rng.range(0.008, 0.041);
        let d = axis(a + rng.range(-1.2, 1.2));
        let w = UP.cross(d) * rng.range(0.005, 0.009);
        let tip = base + UP * rng.range(0.041, 0.074) + d * rng.range(0.016, 0.045);
        let g = rng.range(0.39, 0.53);
        b.tri_uv(
            SHORT_GRASS,
            base - w,
            base + w,
            tip,
            [(0., 0.), (1., 0.), (0.5, 1.)],
            Some([g * 0.73, g, g * 0.28]),
        );
    }
}

fn sprout(p: Vec3, colour: [f32; 3], rng: &mut Rng) -> Transform {
    let (s, c) = (rng.unit() * TAU).sin_cos();
    let size = rng.range(0.83, 1.21);
    let h = rng.range(0.73, 1.23);
    let light = rng.range(0.85, 1.14);
    let [r, g, b] = colour.map(|v| v * light * rng.range(0.94, 1.06));
    [
        p.x,
        p.y - 0.003,
        p.z,
        s,
        c,
        size * rng.range(0.86, 1.16),
        h,
        size,
        r,
        g,
        b,
        0.,
        0.,
        0.,
        0.,
    ]
}

fn axis(t: f32) -> Vec3 {
    Vec3::new(t.cos(), 0., t.sin())
}

// Young side shoots and last year's bent blades shelter the soil below
// the tall leaves. Only the first few metres resolve the lower canopy.
fn undergrowth(b: &mut MeshBuilder) {
    let mut rng = Rng::new(92417);
    for i in 0..30 {
        let straw = i % 6 == 0;
        let azimuth = i as f32 * 2.4 + rng.range(-0.52, 0.52);
        let base = axis(azimuth) * rng.range(0.005, 0.051);
        let d = axis(azimuth + rng.range(-1.5, 1.5));
        let w = UP.cross(d) * rng.range(0.0009, 0.0018);
        let h = if straw {
            0.013
        } else {
            rng.range(0.017, 0.048)
        };
        let length = if straw {
            0.044
        } else {
            rng.range(0.008, 0.029)
        };
        let joint = base + d * (0.31 * length) + UP * (0.74 * h);
        let tip = base + d * length + UP * (if straw { 0.005 } else { h });
        let tone = rng.range(0.30, 0.48);
        let tint = if straw {
            [tone * 1.15, tone * 0.86, tone * 0.49]
        } else {
            [tone * rng.range(0.48, 0.78), tone, tone * 0.18]
        };
        let n = ((joint - base).cross(w)).normalized_or_up();
        let m = ((tip - joint).cross(w)).normalized_or_up();
        let fold = (n + m).normalized_or_up();
        let left = joint - w * 0.64;
        let right = joint + w * 0.64;
        b.quad_uv_shaded(
            UNDERGROWTH,
            [(base - w, n), (base + w, n), (right, fold), (left, fold)],
            [(0., 0.), (1., 0.), (1., 0.62), (0., 0.62)],
            Some(tint),
        );
        b.tri_uv(
            UNDERGROWTH,
            left,
            right,
            tip,
            [(0., 0.62), (1., 0.62), (0.5, 1.)],
            Some(tint),
        );
    }
}

// Each blade is a tapered strip. Reuse the vertex pairs at the bends and
// follow the tangent there so neither the light nor the vein has a kink.
fn grass() -> MeshGroup {
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut colors = Vec::new();
    let mut uvs = Vec::new();
    let mut indices = Vec::new();
    let mut rng = Rng::new(48193);
    for i in 0..16 {
        let long = i % 3 == 0;
        let azimuth = i as f32 * 2.4 + rng.range(-0.47, 0.47);
        let base = axis(azimuth) * rng.range(0.008, 0.054);
        let d = axis(azimuth + rng.range(-1.4, 1.4));
        let lean = if long {
            rng.range(0.034, 0.066)
        } else {
            rng.range(0.011, 0.041)
        };
        let h = if long {
            rng.range(0.06, 0.094)
        } else {
            rng.range(0.035, 0.075)
        };
        let droop = if long {
            rng.range(0.26, 0.43)
        } else {
            rng.range(0.07, 0.22)
        };
        let twist = rng.range(-0.78, 0.78);
        let width = rng.range(0.00125, 0.0022);
        let green = rng.range(0.345, 0.53);
        let tint = [
            green * rng.range(0.49, 0.82),
            green,
            green * rng.range(0.18, 0.34),
        ];
        // Concentrate the second joint where the blade starts to bend.
        let steps = if long { 3 } else { 2 };
        for j in 0..=steps {
            let t = (j as f32 / steps as f32).powf(0.84);
            let centre = base + d * (lean * t * t) + UP * (h * (t - droop * t.powi(3)));
            let tangent =
                (d * (2. * lean * t) + UP * (h * (1. - 3. * droop * t * t))).normalized_or_up();
            let across = UP.cross(d) + d * (twist * t);
            let normal = across.cross(tangent).normalized_or_up();
            let edge = tangent.cross(normal) * (width * (1. - 0.76 * t * t));
            let k = (positions.len() / 3) as u32;
            let tip = j == steps;
            if tip {
                indices.extend([k - 2, k - 1, k]);
            } else if j + 1 < steps {
                indices.extend([k, k + 1, k + 2, k + 2, k + 1, k + 3]);
            }
            // Short, crowded leaves sit below the canopy for more of their
            // length. A dry edge appears on a few of the older leaf tips.
            let light = (0.72 + 4. * centre.y + 0.14 * t).min(1.13);
            let straw = if i == 7 { 0.19 * t * t } else { 0. };
            for &side in if tip { &[0.][..] } else { &[-1., 1.][..] } {
                let p = centre + edge * side;
                let n = (normal + across * (side * 0.19)).normalized_or_up();
                positions.extend([p.x, p.y, p.z]);
                normals.extend([n.x, n.y, n.z]);
                uvs.extend([0.5 + 0.5 * side, t]);
                colors.extend([
                    (255. * light * (tint[0] + straw)) as u8,
                    (255. * light * tint[1]) as u8,
                    (255. * light * tint[2]) as u8,
                    255,
                ]);
            }
        }
    }
    // Estimate sky occlusion once per prototype. Nearby blades in the
    // upper hemisphere darken a point most when directly above it.
    for (i, p) in positions.chunks_exact(3).enumerate() {
        let mut shade = 0.;
        for q in positions.chunks_exact(3) {
            let dy = q[1] - p[1];
            if dy <= 0.005 {
                continue;
            }
            let r2 = (p[0] - q[0]).powi(2) + (p[2] - q[2]).powi(2);
            shade += (1. - r2 / 0.0016).max(0.) * dy / (dy + 0.017);
        }
        for channel in &mut colors[4 * i..4 * i + 3] {
            *channel = (*channel as f32 * (1. - 0.023 * shade).max(0.68)) as u8;
        }
    }
    MeshGroup {
        material: GRASS.into(),
        positions,
        normals,
        indices,
        colors: Some(colors),
        uvs: Some(uvs),
        cast_shadow: false,
        receive_shadow: true,
        alpha_cutout: false,
        dynamic: false,
        instance_of: Some(GRASS.into()),
    }
}

// Two folded halves share the midrib. Curl the edges and keep vertex
// normals smooth along the vein. Four triangles suffice for the outline.
fn leaf(b: &mut MeshBuilder, key: &str, root: Vec3, tip: Vec3, w: Vec3, tint: [f32; 3]) {
    let axis = (tip - root).normalized_or_up();
    let mut n = axis.cross(w).normalized_or_up();
    if n.y < 0. {
        n = -n;
    }
    let v = if key == FLOWER { -1. } else { 1. };
    for sign in [-1., 1.] {
        let curl = n * (0.24 * w.length());
        let l = root.lerp(tip, 0.30) + w * (sign * 0.87) - curl;
        let r = root.lerp(tip, 0.69) + w * sign - curl;
        let side = 0.5 + sign * 0.5;
        let rim = (n + w.normalized_or_up() * (sign * 0.38)).normalized_or_up();
        b.quad_uv_shaded(
            key,
            [
                (root, (n - axis * 0.26).normalized_or_up()),
                (l, rim),
                (r, (rim + axis * 0.14).normalized_or_up()),
                (tip, (n + axis * 0.31).normalized_or_up()),
            ],
            [
                (0.5, 0.001 * v),
                (side, 0.3 * v),
                (side, 0.69 * v),
                (0.5, v),
            ],
            Some(tint),
        );
    }
}

fn flower(b: &mut MeshBuilder) {
    let top = UP * 0.094 + axis(0.5) * 0.018;
    let w = Vec3::new(0.002, 0., 0.);
    b.quad_uv(
        FLOWER,
        -w,
        w,
        top + w,
        top - w,
        [(0., -1.); 4],
        Some([0.25, 0.38, 0.04]),
    );
    for i in 0..4 {
        let d = axis(i as f32 * 2.4);
        let root = top * (0.08 + i as f32 * 0.18);
        leaf(
            b,
            FLOWER,
            root,
            root + d * 0.054 + UP * 0.032,
            d.cross(UP) * 0.016,
            [0.22, 0.38, 0.06],
        );
    }
    for i in 0..5 {
        let d = axis(i as f32 * TAU / 5.);
        let side = UP.cross(d);
        let mid = top + d * 0.024 + UP * (0.018 + 0.008 * d.x);
        let end = mid + d * 0.016 + UP * (0.009 * d.z);
        b.tri_uv(
            FLOWER,
            top,
            mid - side * 0.018,
            mid + side * 0.018,
            [(0.5, 0.), (0., 0.67), (1., 0.67)],
            Some([0.87, 0.61, 0.68]),
        );
        b.quad_uv(
            FLOWER,
            mid - side * 0.018,
            mid + side * 0.018,
            end + side * 0.009,
            end - side * 0.009,
            [(0., 0.67), (1., 0.67), (0.9, 1.), (0.1, 1.)],
            Some([1., 0.94, 0.9]),
        );
        b.tri_uv(
            FLOWER,
            end - side * 0.009,
            end + side * 0.009,
            end + d * 0.004 - UP * 0.002,
            [(0.1, 1.), (0.9, 1.), (0.5, 1.)],
            Some([1., 0.94, 0.9]),
        );
    }
}

// The nursery stock consists of overlapping crowns. Test the actual
// triangles once when preparing the prototype to skip shoots hidden
// underneath another crown, especially low down near the centre.
fn covered(origin: Vec3, ray: Vec3, t: &Patch) -> bool {
    let h = ray.cross(t.v);
    let det = t.u.dot(h);
    if det.abs() < 1e-8 {
        return false;
    }
    let s = origin - t.a;
    let u = s.dot(h) / det;
    if !(0.0..=1.0).contains(&u) {
        return false;
    }
    let q = s.cross(t.u);
    let v = ray.dot(q) / det;
    v >= 0. && u + v <= 1. && q.dot(t.v) / det > 0.038
}

fn shrub(m: &MeshGroup, b: &mut MeshBuilder) {
    let mut surface = Vec::new();
    patches(m, 149, 335., [1.; 3], |t| surface.push(t));
    for t in &surface {
        let mut rng = Rng::new(t.seed);
        let n = t.u.cross(t.v).normalized_or_up();
        for _ in 0..t.count {
            let p = t.sample(&mut rng);
            let dir = if n.dot(p - UP * 0.23) < 0. { -n } else { n };
            if p.y < 0.135 || surface.iter().any(|face| covered(p, dir, face)) {
                continue;
            }
            // New growth comes in sprays rather than following a uniform
            // radius. A few longer shoots lean away from the clipped core.
            let flush = ((p.x * 17. + p.y * 8.).sin() * (p.z * 13. - p.y * 16.).cos() + 1.) * 0.5;
            let root = p - dir * 0.030;
            let shoot = (dir + UP * 0.46 + axis(rng.unit() * TAU) * 0.43).normalized_or_up();
            let stem = root + shoot * (0.047 + 0.047 * flush.powi(2));
            let tone = rng.range(0.37, 0.56) * (0.84 + 0.32 * flush);
            let angle = rng.unit() * TAU;
            let twig = axis(angle).cross(shoot).normalized_or_up() * 0.0018;
            let fork = root.lerp(stem, 0.68);
            b.quad_uv(
                LEAF,
                root - twig,
                root + twig,
                fork + twig * 0.6,
                fork - twig * 0.6,
                [(0., 0.), (1., 0.), (1., 0.65), (0., 0.65)],
                Some([0.22, 0.26, 0.083]),
            );
            for i in 0..3 {
                let side = axis(angle + 2.4 * i as f32 + rng.range(-0.32, 0.32));
                let base = root.lerp(stem, i as f32 * 0.32);
                let tip = base
                    + shoot * rng.range(0.018, 0.040)
                    + side * rng.range(0.021, 0.046)
                    + UP * rng.range(-0.034, 0.016);
                let width = rng.range(0.011, 0.019);
                let green = tone * (0.83 + 0.13 * i as f32);
                leaf(
                    b,
                    LEAF,
                    base,
                    tip,
                    (side.cross(UP) + UP * rng.range(-0.42, 0.42)) * width,
                    [green * rng.range(0.48, 0.79), green, green * 0.27],
                );
            }
        }
    }
    b.bind(LEAF, "hedge");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn seedlings_stay_on_sloping_bed_and_repeat_after_reload() {
        let mut b = MeshBuilder::new();
        b.tri_flat(
            "median.plant",
            Vec3::default(),
            Vec3::new(1., 0.1, 0.),
            Vec3::new(0., 0., 1.),
            None,
        );
        let mut garden = Garden::default();
        let mesh = garden.prepare(&b.build(), 3);
        let medium = mesh
            .meshes
            .iter()
            .find(|m| m.material == SHORT_GRASS)
            .unwrap();
        assert_eq!(medium.indices.len() / 3, 8);
        assert_eq!(medium.instance_of.as_deref(), Some(GRASS));
        let blades = mesh.meshes.iter().find(|m| m.material == GRASS).unwrap();
        let lower = mesh
            .meshes
            .iter()
            .find(|m| m.material == UNDERGROWTH)
            .unwrap();
        assert!(blades.indices.len() / 3 <= 60);
        assert_eq!(lower.instance_of.as_deref(), Some(GRASS));
        assert_eq!(lower.indices.len() / 3, 90);
        assert!(
            lower
                .positions
                .chunks_exact(3)
                .all(|p| (0.0..0.05).contains(&p[1]))
        );
        let mut roots = Vec::new();
        garden.beds[0].populate([0; 3], 3, true, &mut roots);
        assert!((84..=112).contains(&roots.len()));
        let mut again = Vec::new();
        garden.beds[0].populate([20; 3], 3, true, &mut again);
        assert!(again.is_empty());
        garden.beds[0].populate([0; 3], 3, true, &mut again);
        assert_eq!(roots, again);
        for i in roots {
            assert!(i[0] >= 0. && i[2] >= 0. && i[0] + i[2] <= 1.00001);
            assert!((i[1] + 0.003 - 0.1 * i[0]).abs() < 0.00001);
        }
    }

    #[test]
    fn grass_is_continuous_across_tiles_and_moves_without_reseeding() {
        let mut b = MeshBuilder::new();
        let p = |x, z| Vec3::new(x, 0., z);
        b.quad(
            "median.plant",
            p(-2., -2.),
            p(2., -2.),
            p(2., 2.),
            p(-2., 2.),
            None,
        );
        let mut g = Garden::default();
        g.prepare(&b.build(), 29);
        let mut roots = vec![];
        g.beds[0].populate([0; 3], 29, true, &mut roots);
        assert_eq!(roots.len(), 16 * 196);
        let mut shifted = vec![];
        g.beds[0].populate([1, 0, 0], 29, true, &mut shifted);
        assert_eq!(roots, shifted);
        g.beds[0].populate([1, 20, 0], 29, true, &mut shifted);
        assert!(shifted.is_empty());
    }

    #[test]
    fn flower_tiles_match_direct_sampling_at_range_boundary() {
        let mut b = MeshBuilder::new();
        b.tri_flat(
            "flowers/red",
            Vec3::new(7., 0., -1.),
            Vec3::new(13., 0., 0.),
            Vec3::new(10., 0., 2.),
            None,
        );
        let source = b.build();
        let mut g = Garden::default();
        let mesh = g.prepare(&source, 31);
        assert_eq!(mesh.meshes[0].material, FLOWER);
        assert!(mesh.meshes[0].indices.len() / 3 <= 38);
        let mut expected = Vec::new();
        patches(&source.meshes[0], 31, 114., [0.94, 0.042, 0.12], |t| {
            let mut rng = Rng::new(t.seed);
            for _ in 0..t.count {
                let p = t.sample(&mut rng);
                let root = sprout(p, t.colour, &mut rng);
                let nearest = Vec3::new(1., 0., p.z.clamp(-1., 1.));
                if (p - nearest).length() <= range(81) {
                    expected.push(root);
                }
            }
        });
        let mut actual = Vec::new();
        g.beds[1].populate([0; 3], 31, false, &mut actual);
        for roots in [&mut actual, &mut expected] {
            roots.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[2].total_cmp(&b[2])));
        }
        assert!(!expected.is_empty());
        assert_eq!(actual.len(), expected.len());
        assert_eq!(actual, expected);
    }

    #[test]
    fn detail_meshes_are_finite_and_within_budget() {
        let mut b = MeshBuilder::new();
        city_scene::trees::build_shrub_prototype(&mut b);
        let source = b.build();
        let mut details = Garden::default().prepare(&source, 7);
        details.meshes.push(grass());
        for m in details.meshes {
            let n = m.positions.len() / 3;
            assert!(n > 0);
            assert!(m.indices.iter().all(|&i| (i as usize) < n));
            assert_eq!(m.normals.len(), 3 * n);
            assert_eq!(m.colors.unwrap().len(), 4 * n);
            assert_eq!(m.uvs.unwrap().len(), 2 * n);
            assert!(m.positions.iter().chain(&m.normals).all(|v| v.is_finite()));
            eprintln!(
                "{}: {} vertices, {} triangles",
                m.material,
                n,
                m.indices.len() / 3
            );
            if m.material == LEAF {
                assert!(m.indices.len() / 3 < 10000);
            }
        }
    }
}
