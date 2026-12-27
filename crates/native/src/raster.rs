//! Two-pass CPU rasterizer. City coordinates and both depth buffers are metres.
mod aggregate;
mod bvh;
mod facade;
mod lighting;
mod weather;
use weather::{Cover, Sky, StreetLights};
pub(crate) mod signs;
mod street;
use super::View;
use city_scene::facades::cn_grammar::Elevation;
use lighting::Surface;
fn mul(a: V, b: V) -> V {
    V::new(a.x * b.x, a.y * b.y, a.z * b.z)
}
use city_scene::{
    math::Vec3 as V,
    mesh::{Instance, SceneGeometry},
};
use image::{Rgb, RgbImage};
pub fn vec([x, y, z]: [f32; 3]) -> V {
    V::new(x, y, z)
}
const UP: V = V::new(0., 1., 0.);
const NEAR: f32 = 0.1;

struct Camera {
    eye: V,
    right: V,
    up: V,
    forward: V,
    scale: f32,
    w: u32,
    h: u32,
    perspective: bool,
}
impl Camera {
    fn new(eye: V, target: V, w: u32, h: u32, scale: f32, perspective: bool) -> Self {
        let forward = (target - eye).normalized_or_up();
        let right = forward.cross(UP).normalized_or_up();
        Self {
            eye,
            right,
            up: right.cross(forward),
            forward,
            scale,
            w,
            h,
            perspective,
        }
    }
    fn project(&self, p: V) -> V {
        let d = p - self.eye;
        let z = d.dot(self.forward);
        let k = if self.perspective {
            self.scale / z.max(NEAR)
        } else {
            self.scale
        };
        V::new(
            self.w as f32 * 0.5 + d.dot(self.right) * k,
            self.h as f32 * 0.5 - d.dot(self.up) * k,
            z,
        )
    }
}
struct Shadow {
    cam: Camera,
    z: Vec<f32>,
}
impl Shadow {
    fn visibility(&self, p: V) -> f32 {
        let q = self.cam.project(p);
        let mut lit = 0.;
        let mut total = 0.;
        let qx = (q.x - 0.5).floor() as i32;
        let qy = (q.y - 0.5).floor() as i32;
        for j in -1..=2 {
            for i in -1..=2 {
                let x = (qx + i) as u32;
                let y = (qy + j) as u32;
                let dx = (qx + i) as f32 + 0.5 - q.x;
                let dy = (qy + j) as f32 + 0.5 - q.y;
                let weight = (2. - dx.abs()) * (2. - dy.abs());
                total += weight;
                if x >= self.cam.w
                    || y >= self.cam.h
                    || self.z[(y * self.cam.w + x) as usize] + 0.22 >= q.z
                {
                    lit += weight;
                }
            }
        }
        lit / total
    }
}
#[derive(Clone, Copy)]
struct Vertex {
    p: V,
    shading: V,
    uv: V,
}
impl Vertex {
    fn mix(self, b: Self, t: f32) -> Self {
        Self {
            p: self.p.lerp(b.p, t),
            shading: self.shading.lerp(b.shading, t),
            uv: self.uv.lerp(b.uv, t),
        }
    }
}

fn texel(texture: &city_scene::BakedTexture, uv: V) -> (V, u8) {
    let x = ((uv.x / texture.tile_width_m).rem_euclid(1.) * texture.width as f32) as usize
        % texture.width;
    let y = ((uv.y / texture.tile_height_m).rem_euclid(1.) * texture.height as f32) as usize
        % texture.height;
    let i = 4 * (y * texture.width + x);
    let c = &texture.rgba[i..i + 4];
    (V::new(c[0] as f32, c[1] as f32, c[2] as f32), c[3])
}

// Filter sign ink separately. Shop interiors and foliage encode IDs or
// coverage in their alpha channel and need the original texels.
fn sign_ink(t: &city_scene::BakedTexture, uv: V) -> V {
    let dx = t.tile_width_m / t.width as f32;
    let dy = t.tile_height_m / t.height as f32;
    let p = uv - V::new(dx, dy, 0.) * 0.5;
    let fx = (p.x / dx).rem_euclid(1.);
    let fy = (p.y / dy).rem_euclid(1.);
    let row = |q: V| texel(t, q).0.lerp(texel(t, q + V::new(dx, 0., 0.)).0, fx);
    row(p).lerp(row(p + V::new(0., dy, 0.)), fy)
}

pub(crate) fn texture_key(mat: &str) -> String {
    let leaf = mat.ends_with("#leaf");
    let core = mat.ends_with("#mass");
    if leaf || core {
        format!("vegetation/leaf/{}", mat.split('/').nth(1).unwrap_or(""))
    } else {
        match mat {
            "tuft" => "vegetation/tuft",
            "asphalt" | "asphalt.cycle" | "asphalt.repair" | "asphalt.pavement" => "ground/asphalt",
            "sidewalk" | "block.ground" | "parcel.paving" => "ground/paving",
            "tactile.guide" => "tactile/guide",
            "tactile.warn" => "tactile/warn",
            "marking.crosswalk" => "marking/crosswalk",
            "marking.dashed-3-5" => "marking/dashed-3-5",
            "marking.dashed-6-9" => "marking/dashed-6-9",
            _ => mat,
        }
        .to_string()
    }
}
struct Pass<'a> {
    sky: Sky,
    cover: Cover,
    elevations: &'a [Elevation],
    textures: &'a [city_scene::BakedTexture],
    current: Option<&'a city_scene::BakedTexture>,
    cam: Camera,
    depth: Vec<f32>,
    output: Option<&'a mut [Surface]>,
}
impl Pass<'_> {
    fn draw<'g>(&mut self, g: &'g SceneGeometry, mut rays: Option<&mut bvh::Scene<'g>>) {
        let identity = Instance::new(0., 0., 0., 0., 1., [1.; 3]);
        // A connector ribbon darkens existing asphalt only, never depth or paint.
        for m in g
            .meshes
            .iter()
            .filter(|m| m.material != "road.wear")
            .chain(g.meshes.iter().filter(|m| m.material == "road.wear"))
        {
            let mat = m.material.as_str();
            self.cover = Cover::material(mat);
            if self.cover == Cover::Deciduous
                && self.sky.env.season == crate::environment::Season::Winter
            {
                continue;
            }
            let leaf = mat.ends_with("#leaf");
            let core = mat.ends_with("#mass");
            let texture_name = texture_key(mat);
            self.current = self.textures.iter().find(|t| t.name == texture_name);
            if mat == "car/contact"
                || (leaf && self.current.is_none())
                || (mat == "tuft" && self.current.is_none())
                || (mat == "road.wear" && !self.cam.perspective)
                || (!self.cam.perspective && !m.cast_shadow)
            {
                continue;
            }
            let instances = match &m.instance_of {
                None => std::slice::from_ref(&identity),
                Some(key) => match g.instances.iter().find(|i| &i.key == key) {
                    Some(i) => &i.instances[..],
                    None => continue,
                },
            };
            let mut vertices = Vec::with_capacity(m.positions.len() / 3);
            for ins in instances {
                // Far crowns and secondary rays use the opaque canopy core.
                let origin = V::new(ins.x, ins.y, ins.z);
                if mat.starts_with("car/") {
                    let centre = if self.cam.perspective {
                        self.cam.eye
                    } else {
                        self.cam.eye + self.cam.forward * 1500.
                    };
                    let dist = centre.distance(origin);
                    if dist > 760. || mat.starts_with("car/far") != (dist > 68.) {
                        continue;
                    }
                }
                let close = if self.cam.perspective {
                    self.cam.eye.distance(origin) <= 190.
                } else {
                    (self.cam.eye + self.cam.forward * 1500.).distance(origin) <= 150.
                };
                let proxy_only = core && close && self.current.is_some();
                if proxy_only && rays.is_none() {
                    continue;
                }
                if leaf && !close {
                    continue;
                }
                let (s, c) = ins.rotation_y.sin_cos();
                vertices.clear();
                for (i, p) in m.positions.as_chunks::<3>().0.iter().enumerate() {
                    let driver = mat == "car/driver";
                    let x = p[0] * ins.scale_x + if driver { ins.tint_r } else { 0. };
                    let z = p[2] * ins.scale_z - if driver { 0.37 } else { 0. };
                    let pos = V::new(
                        ins.x + x * c + z * s,
                        ins.y + p[1] * ins.scale_y + if driver { ins.tint_g } else { 0. },
                        ins.z + z * c - x * s,
                    );
                    let uv = m
                        .uvs
                        .as_ref()
                        .map_or(V::default(), |u| V::new(u[2 * i], u[2 * i + 1], 0.));
                    let mut uv = uv;
                    if mat == "tuft" {
                        uv.y = 1. - uv.y;
                    }
                    if mat.starts_with("car/lens") || mat.starts_with("car/lamp.") {
                        uv.z = p[0];
                    }
                    if mat == "cnfacade" {
                        uv.z = m.colors.as_ref().map_or(0., |c| c[i * 4 + 3] as f32);
                    }
                    if matches!(
                        mat,
                        "furniture/sign.guide"
                            | "furniture/gantry.board"
                            | "furniture/sign.crossing"
                            | "furniture/lantern"
                            | "furniture/lamp.deco"
                    ) {
                        uv = V::new(p[0], p[1], p[2]);
                    }
                    // Transform authored normals by the inverse transpose. This
                    // preserves continuous paint highlights and rounded leaf clusters.
                    let shading = if self.cam.perspective
                        && (leaf
                            || core
                            || matches!(mat, "furniture/lantern" | "furniture/lamp.deco")
                            || mat.ends_with("#bark")
                            || mat.starts_with("car/"))
                    {
                        let q = &m.normals[3 * i..3 * i + 3];
                        let x = q[0] / ins.scale_x.max(1e-6);
                        let z = q[2] / ins.scale_z.max(1e-6);
                        V::new(x * c + z * s, q[1] / ins.scale_y.max(1e-6), z * c - x * s)
                            .normalized_or_up()
                    } else {
                        V::default()
                    };
                    vertices.push(Vertex {
                        p: pos,
                        uv,
                        shading,
                    });
                }
                for tri in m.indices.as_chunks::<3>().0 {
                    let ids = [tri[0] as usize, tri[1] as usize, tri[2] as usize];
                    let t = ids.map(|i| vertices[i]);
                    let mut tint = if let Some(colors) = &m.colors {
                        let i = ids[0] * 4;
                        V::new(colors[i] as f32, colors[i + 1] as f32, colors[i + 2] as f32) / 255.
                    } else {
                        V::new(ins.tint_r, ins.tint_g, ins.tint_b)
                    };
                    if (leaf || core || mat == "tuft") && m.colors.is_some() {
                        tint = mul(tint, V::new(ins.tint_r, ins.tint_g, ins.tint_b));
                    }
                    if let Some(scene) = rays
                        .as_deref_mut()
                        .filter(|_| !matches!(mat, "road.wear" | "tuft"))
                    {
                        scene.add(t, mat, tint);
                    }
                    if !proxy_only {
                        self.clip(t, mat, tint);
                    }
                }
            }
        }
    }
    // Clip triangles crossing the near plane before perspective division.
    fn clip(&mut self, t: [Vertex; 3], mat: &str, tint: V) {
        let d = t.map(|a| (a.p - self.cam.eye).dot(self.cam.forward) - NEAR);
        if d.iter().all(|z| *z >= 0.) {
            self.triangle(t, mat, tint);
            return;
        }
        let mut out = [t[0]; 4];
        let mut n = 0;
        for i in 0..3 {
            let j = (i + 1) % 3;
            if d[i] >= 0. {
                out[n] = t[i];
                n += 1
            }
            if (d[i] >= 0.) != (d[j] >= 0.) {
                out[n] = t[i].mix(t[j], d[i] / (d[i] - d[j]));
                n += 1
            }
        }
        for k in 2..n {
            self.triangle([out[0], out[k - 1], out[k]], mat, tint)
        }
    }
    fn triangle(&mut self, mut t: [Vertex; 3], mat: &str, tint: V) {
        let [a, b, c] = t.map(|v| self.cam.project(v.p));
        let x0 = a.x.min(b.x).min(c.x) as u32;
        let x1 = (a.x.max(b.x).max(c.x).ceil() as u32).min(self.cam.w);
        let y0 = a.y.min(b.y).min(c.y) as u32;
        let y1 = (a.y.max(b.y).max(c.y).ceil() as u32).min(self.cam.h);
        if x0 >= x1 || y0 >= y1 {
            return;
        }
        // A pavement crossing the near plane may have a projected vertex
        // millions of pixels off-screen. Keep the edge products and all three
        // weights in f64 until after perspective correction. Otherwise a tiny
        // erroneous weight on the near vertex can pull the ground over a shop.
        let (ax, ay) = (a.x as f64, a.y as f64);
        let (ux, uy) = (b.x as f64 - ax, b.y as f64 - ay);
        let (vx, vy) = (c.x as f64 - ax, c.y as f64 - ay);
        let det = ux * vy - uy * vx;
        if det.abs() < 1e-6 {
            return;
        }
        let mut normal = (t[1].p - t[0].p).cross(t[2].p - t[0].p).normalized_or_up();
        if normal.dot(self.cam.eye - t[0].p) < 0. {
            if matches!(mat, "furniture/sign.guide" | "furniture/sign.crossing") {
                for v in &mut t {
                    v.uv.z = 0.;
                }
            }
            normal = -normal
        }
        let mut tangent = V::new(normal.z, 0., -normal.x);
        if matches!(mat, "cnshop/street" | "cnfacade") {
            for v in &t[1..] {
                if (v.p - t[0].p).dot(tangent) * (v.uv.x - t[0].uv.x) < 0. {
                    tangent = -tangent;
                    break;
                }
            }
        }
        // Leaf cards sample a random subrectangle of the species atlas.
        // Feather at the crop, not at the boundary of the complete atlas.
        let leaf = mat.ends_with("#leaf");
        let [ua, ub, uc] = t.map(|v| v.uv);
        let crop = if leaf {
            let x = ua.x.min(ub.x).min(uc.x);
            let y = ua.y.min(ub.y).min(uc.y);
            V::new(x, y, (ua.x.max(ub.x).max(uc.x) - x).max(0.0001).recip())
        } else {
            V::default()
        };
        for y in y0..y1 {
            for x in x0..x1 {
                let dx = x as f64 + 0.5 - ax;
                let dy = y as f64 + 0.5 - ay;
                let mut j = (dx * vy - dy * vx) / det;
                let mut k = (dy * ux - dx * uy) / det;
                let mut i = 1. - j - k;
                if i.min(j).min(k) < -1e-10 {
                    continue;
                }
                let z = if self.cam.perspective {
                    i /= a.z as f64;
                    j /= b.z as f64;
                    k /= c.z as f64;
                    let z = (i + j + k).recip();
                    i *= z;
                    j *= z;
                    k *= z;
                    z as f32
                } else {
                    (i * a.z as f64 + j * b.z as f64 + k * c.z as f64) as f32
                };
                let (i, j, k) = (i as f32, j as f32, k as f32);
                let idx = (y * self.cam.w + x) as usize;
                if z >= self.depth[idx] && mat != "road.wear" {
                    continue;
                }
                if leaf
                    && self.output.is_none()
                    && let Some(tex) = self.current
                {
                    let uv = t[0].uv * i + t[1].uv * j + t[2].uv * k;
                    if texel(tex, uv).1 < 128 {
                        continue;
                    }
                }
                if let Some(image) = &mut self.output {
                    let uv = t[0].uv * i + t[1].uv * j + t[2].uv * k;
                    let p = t[0].p * i + t[1].p * j + t[2].p * k;
                    if mat == "road.wear" {
                        let under = &mut image[idx];
                        if under.roughness == 0.68 && under.p.distance(p) < 0.14 {
                            under.color = under.color * street::wear(uv);
                        }
                        continue;
                    }
                    let mut normal = if t[0].shading != V::default() {
                        let n = (t[0].shading * i + t[1].shading * j + t[2].shading * k)
                            .normalized_or_up();
                        if n.dot(self.cam.eye - p) < 0. { -n } else { n }
                    } else {
                        normal
                    };
                    let (mut color, mut glass) = if mat == "cnfacade"
                        && let Some(row) = self.elevations.get(uv.z.round() as usize)
                    {
                        facade::shade(row, uv, tint, p, self.cam.eye - p, normal, tangent)
                    } else {
                        material(mat, p, normal, uv, tint)
                    };
                    let mut emission = match mat {
                        "furniture/lamp.globe" => V::new(5.5, 3.8, 2.) * self.sky.lamps,
                        "garden.spot" => V::new(3.6, 2.71, 1.88) * self.sky.lamps,
                        "furniture/lamp" | "furniture/lamp.double" | "bridge.steel"
                            if crate::environment::lights::is_optic(&rgb(tint * 255.).0) =>
                        {
                            V::new(12., 10., 7.6) * self.sky.lamps
                        }
                        "cnfacade" | "skyline" if glass => self.sky.window(p, normal, uv),
                        "signal.red" => V::new(4., 0.015, 0.008),
                        "signal.amber" => V::new(3., 1.3, 0.04),
                        "signal.green" => V::new(0.04, 2.5, 0.78),
                        m if m.starts_with("car/lens.red") || m.starts_with("car/lamp.rear") => {
                            V::new(0.035, 0.001, 0.0004)
                                + V::new(0.85, 0.012, 0.004) * self.sky.lamps
                        }
                        m if m.starts_with("car/lens") || m.starts_with("car/lamp.front") => {
                            if uv.z > 0. {
                                V::new(6., 6.3, 6.7) * self.sky.lamps
                            } else {
                                V::default()
                            }
                        }
                        _ => V::default(),
                    };
                    if let Some(texture) = self.current.filter(|_| !mat.ends_with("#mass")) {
                        let (sample, alpha) = texel(texture, uv);
                        if mat == "tuft" {
                            if alpha < 128 {
                                continue;
                            }
                            color = mul(sample, reflectance(tint) / 255.);
                            normal = (normal + UP * 1.5).normalized_or_up();
                        } else if leaf {
                            let x = (uv.x - crop.x) * crop.z - 0.5;
                            let y = (uv.y - crop.y) * crop.z - 0.5;
                            // Break up circular card outlines into small sprays.
                            let r =
                                x * x + y * y + 0.12 * (street::noise(uv.x * 8., uv.y * 8.) - 0.5);
                            if alpha < 128
                                || (r > 0.157 && r > 0.157 + 0.136 * hash(x * 34., y * 34.))
                            {
                                continue;
                            }
                            // Filtered green light and varying orientation within a spray.
                            let fleck = street::noise(uv.x * 37., uv.y * 37.);
                            color = mul(sample, reflectance(tint) / 255.)
                                * (0.76
                                    + 0.24 * fleck
                                    + 0.39
                                        * street::noise(p.x * 1.41 + p.y, p.z * 1.41 - p.y * 0.7));
                        } else if mat.starts_with("asphalt") {
                            let incidence = normal.dot(self.cam.eye - p).abs() / z.max(NEAR);
                            let pixel = z / (self.cam.scale * incidence.clamp(0.025, 1.));
                            let stone = aggregate::sample(texture, p, pixel, &mut normal);
                            color = (stone * 0.62 + V::new(37., 37., 38.)) * street::asphalt(p);
                            if mat == "asphalt.repair" {
                                color = color * 1.28
                            }
                            if mat == "asphalt.cycle" {
                                color = color * 0.91
                            }
                        } else if mat == "cnshop/street" {
                            if alpha <= 120 {
                                glass = true;
                                color = V::new(19., 27., 30.);
                                emission = street::shop(
                                    sample,
                                    alpha,
                                    p - self.cam.eye,
                                    normal,
                                    tangent,
                                    tint,
                                );
                            } else {
                                color = sample;
                            }
                        } else if mat.starts_with("flowers/") {
                            color = sample * (0.85 + 0.26 * street::noise(p.x * 2.7, p.z * 2.7));
                        } else if mat.starts_with("sign/") {
                            if alpha < 128 {
                                continue;
                            }
                            color = sign_ink(texture, uv);
                            if mat == "sign/letters" {
                                color = tint * 255.;
                            }
                            emission = mul(color, color) * (0.12 / (255. * 255.));
                        } else if mat.starts_with("marking.") || mat.starts_with("tactile.") {
                            if alpha < 128 {
                                continue;
                            }
                            color = sample;
                        } else {
                            color = color.lerp(sample, 0.8);
                            if matches!(mat, "sidewalk" | "parcel.paving" | "block.ground") {
                                color = street::paving(p, uv, p.distance(self.cam.eye));
                            }
                        }
                    }
                    let roughness = match mat {
                        "asphalt" | "asphalt.cycle" | "asphalt.repair" | "asphalt.pavement" => 0.68,
                        "roof" | "roof.tile" | "roof.terracotta" => 0.57,
                        "water" => 0.18,
                        m if m.starts_with("car/body") => 0.27,
                        m if m.starts_with("car/chrome") || m.starts_with("car/rim") => 0.24,
                        "metal.ac" | "rail.steel" | "furniture/lamp" => 0.42,
                        // Bridge decks use separate physical materials.  Their
                        // large uninterrupted faces make an overly uniform
                        // fallback grey especially obvious in a street view.
                        "bridge.steel" => 0.30,
                        "bridge.concrete" | "viaduct.concrete" => 0.88,
                        "solar.tubes" => 0.19,
                        "bridge.stone" => 0.76,
                        "sidewalk" | "parcel.paving" | "kerb" => 0.76,
                        "sign/board" | "sign/vert" => 0.52,
                        _ if glass => 0.15,
                        _ => 1.,
                    };
                    image[idx] = Surface {
                        cover: self.cover,
                        emission,
                        roughness,
                        leaf: mat.ends_with("#leaf"),
                        silk: mat == "furniture/lantern",
                        p,
                        n: normal,
                        color,
                        glass,
                    };
                }
                self.depth[idx] = z;
            }
        }
    }
}
fn rgb(c: V) -> Rgb<u8> {
    Rgb([c.x as u8, c.y as u8, c.z as u8])
}
fn hash(x: f32, z: f32) -> f32 {
    let a = (x.floor() as i32 as u32).wrapping_mul(0x85ebca6b)
        ^ (z.floor() as i32 as u32).wrapping_mul(0xc2b2ae35);
    let b = (a ^ (a >> 16)).wrapping_mul(0x7feb352d);
    (b ^ (b >> 15)) as f32 / u32::MAX as f32
}
fn reflectance(tint: V) -> V {
    V::new(tint.x.sqrt(), tint.y.sqrt(), tint.z.sqrt()) * 255.
}
pub(crate) fn material(mat: &str, p: V, n: V, uv: V, tint: V) -> (V, bool) {
    let noise = hash((p.x + p.y) * 19., p.z * 19.);
    let mut glass = false;
    let base = match mat {
        "wall.render" => V::new(178., 172., 162.),
        "cnfacade" | "skyline" if n.y.abs() < 0.4 => {
            let q = uv;
            let seed = hash((p.dot(n) * 0.3).round(), 55.);
            let u = if mat == "skyline" {
                q.x
            } else {
                q.x / (2.45 + 1.55 * seed)
            };
            let v = q.y;
            let a = u.rem_euclid(1.);
            let b = v.rem_euclid(1.);

            let pane = hash(u, v);
            let edge = if seed < 0.35 {
                0.055
            } else {
                0.1 + seed * 0.12
            };
            if a > edge && a < 1. - edge && b > edge + 0.055 && b < 0.91 {
                if (a - 0.5).abs() < 0.012 || (b - 0.72).abs() < 0.016 {
                    V::new(157., 153., 143.)
                } else {
                    glass = true;
                    V::new(46., 64., 79.) * (0.65 + pane * 0.9)
                        + V::new(58., 47., 35.) * if pane > 0.66 { 1. } else { 0. }
                }
            } else {
                let wall = if seed > 0.84 {
                    V::new(145., 85., 68.)
                } else if seed < 0.3 {
                    V::new(119., 131., 135.)
                } else {
                    V::new(188., 178., 164.)
                };
                wall * ((0.89 + seed * 0.23) * if b < 0.08 { 0.74 } else { 1. })
            }
        }
        "asphalt" | "asphalt.cycle" | "asphalt.repair" | "parcel.parking" => {
            V::new(68., 68., 70.) * (0.86 + 0.2 * noise + 0.10 * hash(p.x / 4., p.z / 4.))
        }
        "marking.black" => V::new(49., 48., 44.),
        "marking.yellow" | "tactile.guide" | "tactile.warn" => V::new(224., 168., 60.),
        m if m.starts_with("marking.") => V::new(216., 213., 200.),
        "hinterland" => tint * 215. + V::new(16., 18., 14.) * (noise - 0.5),
        "water" => {
            glass = true;
            V::new(44., 78., 85.)
        }
        "sidewalk" | "parcel.paving" | "block.ground" => {
            V::new(154., 148., 137.) * (0.88 + hash(p.x * 2., p.z * 2.) * 0.18)
        }
        "garden.metal" => reflectance(tint) * (0.9 + 0.18 * noise),
        "garden.stone" => {
            let u = p.x * 0.74 + p.z * 0.52;
            let vein = street::noise(u * 6., p.y * 11.5 + u * 2.8);
            V::new(182., 172., 154.) * (0.87 + 0.22 * vein + 0.10 * noise)
        }
        "median.plant" => V::new(83., 116., 45.) * (0.79 + noise * 0.41),
        "hedge" | "hedge.clipped" => {
            let u = p.x * 0.84 + p.z;
            let t = street::noise(u * 6., p.y * 8. + p.x) + hash(u * 51., p.y * 39. + p.x * 21.);
            V::new(69., 88., 37.) * (0.35 + 0.66 * t) * (0.55 + 0.55 * p.y.clamp(0., 1.))
        }
        "parcel.green" => V::new(85., 104., 52.) * (0.8 + noise * 0.3),
        m if m.ends_with("#mass") => {
            reflectance(tint)
                * (0.52 + noise * 0.35 + street::noise(p.x * 4. + p.y, p.z * 4.) * 0.46)
        }
        m if m.ends_with("#bark") => mul(reflectance(tint), street::bark(p)) / 82.,
        "kerb" | "treepit.edge" | "treepit.planter" => {
            V::new(149., 145., 136.) * (0.78 + 0.30 * noise)
        }
        "treepit.gravel" => V::new(91., 72., 53.) * (0.5 + hash(p.x * 71., p.z * 71.)),
        "treepit.grate" | "utility.cover" => {
            let slot =
                (p.x + p.z).rem_euclid(0.045) < 0.013 && (p.x - p.z).rem_euclid(0.16) > 0.023;
            V::new(73., 68., 61.) * if slot { 0.38 } else { 0.78 + 0.35 * noise }
        }
        "utility.drain" => {
            let gap = (0.08..0.92).contains(&uv.x)
                && (0.06..0.94).contains(&uv.y)
                && (uv.y * 13.).fract() < 0.56;
            if gap {
                V::new(21., 18., 16.)
            } else {
                V::new(87., 79., 68.) * (0.82 + noise * 0.33)
            }
        }
        "metal.ac" => V::new(192., 190., 178.) * (0.94 + noise * 0.09),
        // Concrete parapets and piers carry broad, close-range faces.  Keep
        // the albedo restrained and add low-frequency form variation so they
        // read as cast concrete rather than a flat modelling colour.
        "solar.tubes" => V::new(27., 46., 68.),
        "viaduct.concrete" => {
            let aggregate = street::noise(p.x * 1.7 + p.y * 0.31, p.z * 1.7);
            reflectance(tint) * (0.69 + aggregate * 0.12)
        }
        "bridge.concrete" => {
            let aggregate = street::noise(p.x * 1.7 + p.y * 0.31, p.z * 1.7)
                + hash(p.x * 0.21, p.z * 0.21) * 0.35;
            V::new(151., 149., 143.) * (0.86 + aggregate * 0.16)
        }
        "bridge.stone" => {
            let grain = street::noise(p.x * 2.4, p.z * 2.4) * 0.18
                + hash(p.x * 0.48 + p.y, p.z * 0.48) * 0.12;
            V::new(135., 128., 115.) * (0.88 + grain)
        }
        "bridge.steel" => {
            // Bridge steel is normally painted.  Geometry supplies the paint
            // colour as a linear tint, while this variation keeps long girders
            // from becoming one perfectly uniform strip.
            let paint = reflectance(tint);
            paint * (0.84 + 0.12 * noise) + V::new(8., 9., 10.)
        }
        "signal.red" | "signal.green" | "signal.amber" | "signal.off" => V::new(19., 25., 24.),
        "furniture/sign.roundabout" => V::new(16., 77., 149.),
        "furniture/sign.glyph" => V::new(226., 223., 211.),
        "furniture/railing" => V::new(153., 159., 157.),
        "furniture/lantern" => street::silk(uv),
        "furniture/lamp.deco"
            if (uv.x.abs() - 0.42).abs() < 0.09 && (2.93..3.51).contains(&uv.y) =>
        {
            V::new(193., 129., 51.) * (0.89 + 0.11 * (uv.y * 470.).cos())
        }
        "furniture/lamp.deco" => V::new(79., 67., 53.),
        "furniture/lamp.globe" => V::new(212., 211., 205.),
        "furniture/bin" => V::new(62., 82., 79.),
        "signal.body" => V::new(55., 59., 56.),
        "rail.steel" | "furniture/lamp" => V::new(133., 141., 142.),
        "sign/pole" => match ((uv.x + uv.y * 4.).rem_euclid(1.) * 4.) as i32 {
            0 => V::new(190., 30., 25.),
            2 => V::new(27., 66., 142.),
            _ => V::new(218., 216., 205.),
        },
        "cnshop/street" => V::new(65., 74., 78.),
        m if m.contains("glass") || m.starts_with("ground/") => {
            glass = true;
            V::new(61., 89., 107.)
        }
        m if m.starts_with("car/body") || m.starts_with("car/far.body") => {
            if tint.x >= 65536. {
                let unpack = |v: f32| {
                    let code = (v - 65536.).round();
                    if uv.x > 0. || uv.y > 0. {
                        (code / 256.).floor()
                    } else if uv.y > -0.024 {
                        233.
                    } else {
                        code % 256.
                    }
                };
                V::new(unpack(tint.x), unpack(tint.y), unpack(tint.z)) * 0.86 + V::new(5., 5., 5.)
            } else {
                V::new(tint.x.sqrt(), tint.y.sqrt(), tint.z.sqrt()) * 216. + V::new(12., 12., 12.)
            }
        }
        "car/taxi" => V::new(235., 185., 43.),
        m if m.starts_with("car/plate") => signs::plate(uv, tint),
        m if m.starts_with("car/lens.red") || m.starts_with("car/lamp.rear") => {
            V::new(181., 26., 20.)
        }
        m if m.starts_with("car/lamp.amber") => V::new(217., 128., 40.),
        m if m.starts_with("car/lens") || m.starts_with("car/lamp.front") => {
            V::new(173., 185., 190.)
        }
        m if m.starts_with("car/rim") => tint * 163. + V::new(51., 52., 54.),
        m if m.starts_with("car/chrome") => V::new(181., 188., 191.),
        "furniture/sign.guide" | "furniture/sign.crossing" | "furniture/gantry.board" => {
            signs::road(mat, uv, tint)
        }
        m if m.starts_with("car/") || m == "wire" || m == "trim.dark" => V::new(37., 39., 42.),
        "roof.terracotta" | "roof.tile" => V::new(127., 67., 45.),
        "roof" => V::new(108., 103., 95.),
        "cnres.paint" | "cnres.trim" | "sign/shop" => tint * 176. + V::new(39., 37., 35.),
        _ => V::new(150., 146., 139.),
    };
    (base, glass)
}
pub(crate) fn textures() -> &'static [city_scene::BakedTexture] {
    static CACHE: std::sync::OnceLock<Vec<city_scene::BakedTexture>> = std::sync::OnceLock::new();
    CACHE.get_or_init(|| {
        let mut textures = city_scene::leaf_cards::leaf_card_textures(256);
        textures.extend(city_scene::leaf_cards::plant_card_textures(128));
        textures.push(city_scene::leaf_cards::tuft_texture(192));
        for colour in ["pink", "red", "yellow"] {
            textures.push(city_scene::textures::flower_texture(256, colour));
        }
        let mut shop = city_scene::facades::cn_shopfront_texture(384);
        shop.tile_height_m = 1.; // Mesh V spans one storey, U stays in metres.
        textures.push(shop);
        textures.extend(signs::native_sign_textures());
        textures.push(signs::letters());
        textures.extend([
            city_scene::textures::tactile_texture(128, false),
            city_scene::textures::tactile_texture(128, true),
            city_scene::textures::crosswalk_texture(256),
            city_scene::textures::dashed_line_texture(64, 3., 5.),
            city_scene::textures::dashed_line_texture(64, 6., 9.),
            aggregate::bake(),
            city_scene::textures::paving_texture(256),
        ]);
        textures.extend(city_scene::textures::ground_floor_textures(256));
        textures
    })
}
pub fn render(g: &SceneGeometry, elevations: &[Elevation], v: &View) -> RgbImage {
    frame(g, elevations, v, false)
}

pub(super) fn frame(
    g: &SceneGeometry,
    elevations: &[Elevation],
    v: &View,
    preview: bool,
) -> RgbImage {
    let target = vec(v.target);
    let size = if preview { 1024 } else { 3072 };
    let sun = Camera::new(
        target + vec(v.sun).normalized_or_up() * 1500.,
        target,
        size,
        size,
        size as f32 / (2.3 * v.radius),
        false,
    );
    let sky = Sky::new(-sun.forward, v.environment);
    let mut pass = Pass {
        sky,
        cover: Cover::None,
        cam: sun,
        depth: vec![f32::INFINITY; (size * size) as usize],
        current: None,
        textures: textures(),
        elevations: &[],
        output: None,
    };
    if sky.solar != V::default() {
        pass.draw(g, None);
    }
    let shadow = Shadow {
        cam: pass.cam,
        z: pass.depth,
    };
    let aa = if !preview && v.width * v.height <= 2_100_000 {
        2
    } else {
        1
    };
    let (w, h) = (aa * v.width, aa * v.height);
    let t = (v.fov.to_radians() * 0.5).tan();
    let mut cam = Camera::new(
        vec(v.eye),
        target,
        w,
        h,
        h as f32 * 0.5 / (t * v.lens.overscan(t, w as f32 / h as f32)),
        true,
    );
    cam.right = v.lens.right(cam.forward);
    cam.up = cam.right.cross(cam.forward);
    // Align the haze gradient with the actual horizon, including tilted shots.
    let mut img = RgbImage::from_fn(w, h, |x, y| {
        let dir = (cam.forward * cam.scale
            + cam.up * (h as f32 * 0.5 - y as f32)
            + cam.right * (x as f32 - w as f32 * 0.5))
            .normalized_or_up();
        rgb(sky.display(dir, v.exposure.exp2()))
    });
    let textures = textures();
    let mut surfaces = vec![Surface::default(); (w * h) as usize];
    let mut scene = bvh::Scene::default();
    let mut pass = Pass {
        sky,
        cover: Cover::None,
        cam,
        depth: vec![f32::INFINITY; (w * h) as usize],
        current: None,
        textures,
        elevations,
        output: Some(&mut surfaces),
    };
    pass.draw(g, (!preview).then_some(&mut scene));
    let depth = pass.depth;
    let scale = pass.cam.scale;
    if !preview {
        scene.build();
    }
    let lamps = (sky.lamps > 0.).then(|| StreetLights::gather(g, v.target));
    lighting::resolve(
        (!preview).then_some(&scene),
        &surfaces,
        &shadow,
        &mut img,
        v,
        sky,
        lamps.as_ref(),
    );
    drop(surfaces);
    // Opposing depth samples cancel a continuous slope while retaining contacts.
    for y in 12..h - 12 {
        for x in 12..w - 12 {
            let i = (y * w + x) as usize;
            let z = depth[i];
            if !z.is_finite() || z > 450. {
                continue;
            }
            let r = (scale * 0.55 / z).clamp(1., 12.) as usize;
            let mut buildup = 0.;
            for off in [
                r,
                r * w as usize,
                r * (w + 1) as usize,
                r * (w - 1) as usize,
            ] {
                let contribution = |d: f32| {
                    let delta = z - d;
                    if delta.abs() > 2.5 {
                        0.
                    } else {
                        (delta / 0.35).clamp(-1., 1.)
                    }
                };
                buildup += (contribution(depth[i - off]) + contribution(depth[i + off])).max(0.);
            }
            let pixel = img.get_pixel_mut(x, y);
            for c in &mut pixel.0 {
                *c = (*c as f32 * (1. - 0.055 * buildup)) as u8;
            }
        }
    }
    let img = v.lens.develop(img, t);
    if aa == 1 {
        img
    } else {
        image::imageops::resize(
            &img,
            v.width,
            v.height,
            image::imageops::FilterType::Lanczos3,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn pass() -> Pass<'static> {
        Pass {
            sky: Sky::new(UP, Default::default()),
            cover: Cover::None,
            cam: Camera::new(V::default(), V::new(0., 0., -1.), 32, 32, 16., true),
            depth: vec![f32::INFINITY; 1024],
            current: None,
            textures: &[],
            elevations: &[],
            output: None,
        }
    }
    fn triangle(z: f32) -> [Vertex; 3] {
        [(-1., -1.), (1., -1.), (0., 1.)].map(|(x, y)| Vertex {
            shading: V::default(),
            p: V::new(x, y, z),
            uv: V::default(),
        })
    }
    #[test]
    fn nearest_surface_wins_in_both_orders() {
        for order in [[-2., -4.], [-4., -2.]] {
            let mut p = pass();
            for z in order {
                p.clip(triangle(z), "roof", V::default());
            }
            assert_eq!(p.depth[16 * 32 + 16], 2.);
        }
    }
    #[test]
    fn near_plane_cuts_partial_faces_and_rejects_hidden_faces() {
        let mut p = pass();
        p.clip(triangle(2.), "roof", V::default());
        assert!(p.depth.iter().all(|z| z.is_infinite()));
        let mut face = triangle(-2.);
        face[2].p.z = 0.2;
        p.clip(face, "roof", V::default());
        assert!(p.depth.iter().any(|z| z.is_finite()));
        assert!(p.depth.iter().all(|z| *z >= NEAR - 0.0001));
    }
    #[test]
    fn distant_paving_cannot_project_above_its_silhouette() {
        let mut p = pass();
        let mut face = triangle(-8.);
        face[0].p = V::new(-1800., -1., -NEAR);
        face[1].p = V::new(1800., -1., -NEAR);
        face[2].p = V::new(0., -1., -8.);
        p.clip(face, "sidewalk", V::default());
        for (y, row) in p.depth.as_chunks::<32>().0.iter().enumerate() {
            for &z in row {
                if y < 18 {
                    assert!(z.is_infinite());
                } else {
                    assert!((z - 16. / (y as f32 + 0.5 - 16.)).abs() < 0.001);
                }
            }
        }
    }
    #[test]
    fn reject_degenerate_view() {
        let v = View {
            lens: Default::default(),
            environment: Default::default(),
            render_scale: 0.,
            exposure: 0.,
            bounces: 2,
            samples: 1,
            eye: [0., 1., 0.],
            target: [0.; 3],
            sun: [0.1, 0.5, 1.],
            width: 720,
            height: 450,
            fov: 55.,
            radius: 300.,
        };
        assert!(v.validate().is_err());
    }
}
