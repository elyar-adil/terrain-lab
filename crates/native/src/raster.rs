//! Two-pass CPU rasterizer. City coordinates and both depth buffers are metres.
mod bvh;
mod lighting;
use super::View;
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
        for j in -1..=1 {
            for i in -1..=1 {
                let x = (q.x as i32 + i) as u32;
                let y = (q.y as i32 + j) as u32;
                if x >= self.cam.w
                    || y >= self.cam.h
                    || self.z[(y * self.cam.w + x) as usize] + 0.22 >= q.z
                {
                    lit += 1.;
                }
            }
        }
        lit / 9.
    }
}
#[derive(Clone, Copy)]
struct Vertex {
    p: V,
    uv: V,
}
impl Vertex {
    fn mix(self, b: Self, t: f32) -> Self {
        Self {
            p: self.p.lerp(b.p, t),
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

struct Pass<'a> {
    textures: &'a [city_scene::BakedTexture],
    current: Option<&'a city_scene::BakedTexture>,
    cam: Camera,
    depth: Vec<f32>,
    output: Option<&'a mut [Surface]>,
}
impl Pass<'_> {
    fn draw<'g>(&mut self, g: &'g SceneGeometry, mut rays: Option<&mut bvh::Scene<'g>>) {
        let identity = Instance::new(0., 0., 0., 0., 1., [1.; 3]);
        for m in &g.meshes {
            let mat = m.material.as_str();
            let leaf = mat.ends_with("#leaf");
            let core = mat.ends_with("#mass");
            let texture_name = if leaf || core {
                format!("vegetation/leaf/{}", mat.split('/').nth(1).unwrap_or(""))
            } else {
                match mat {
                    "asphalt" | "asphalt.cycle" | "asphalt.repair" => "ground/asphalt",
                    "sidewalk" | "block.ground" | "parcel.paving" => "ground/paving",
                    _ => mat,
                }
                .to_string()
            };
            self.current = self.textures.iter().find(|t| t.name == texture_name);
            if (leaf && self.current.is_none())
                || mat.starts_with("car/far")
                || mat == "tuft"
                || mat == "road.wear"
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
                let close = self.cam.eye.distance(V::new(ins.x, ins.y, ins.z)) <= 190.;
                let proxy_only = core && close && self.current.is_some() && self.cam.perspective;
                if leaf && !close {
                    continue;
                }
                let (s, c) = ins.rotation_y.sin_cos();
                vertices.clear();
                for (i, p) in m.positions.as_chunks::<3>().0.iter().enumerate() {
                    let x = p[0] * ins.scale_x;
                    let z = p[2] * ins.scale_z;
                    let pos = V::new(
                        ins.x + x * c + z * s,
                        ins.y + p[1] * ins.scale_y,
                        ins.z + z * c - x * s,
                    );
                    let uv = m
                        .uvs
                        .as_ref()
                        .map_or(V::default(), |u| V::new(u[2 * i], u[2 * i + 1], 0.));
                    vertices.push(Vertex { p: pos, uv });
                }
                for tri in m.indices.as_chunks::<3>().0 {
                    let ids = [tri[0] as usize, tri[1] as usize, tri[2] as usize];
                    let t = ids.map(|i| vertices[i]);
                    let tint = if let Some(colors) = &m.colors {
                        let i = ids[0] * 4;
                        V::new(colors[i] as f32, colors[i + 1] as f32, colors[i + 2] as f32) / 255.
                    } else {
                        V::new(ins.tint_r, ins.tint_g, ins.tint_b)
                    };
                    if let Some(scene) = rays.as_deref_mut() {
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
    fn triangle(&mut self, t: [Vertex; 3], mat: &str, tint: V) {
        let [a, b, c] = t.map(|v| self.cam.project(v.p));
        let x0 = a.x.min(b.x).min(c.x) as u32;
        let x1 = (a.x.max(b.x).max(c.x).ceil() as u32).min(self.cam.w);
        let y0 = a.y.min(b.y).min(c.y) as u32;
        let y1 = (a.y.max(b.y).max(c.y).ceil() as u32).min(self.cam.h);
        if x0 >= x1 || y0 >= y1 {
            return;
        }
        let u = b - a;
        let v = c - a;
        let det = u.x * v.y - u.y * v.x;
        if det.abs() < 1e-6 {
            return;
        }
        let mut normal = (t[1].p - t[0].p).cross(t[2].p - t[0].p).normalized_or_up();
        if normal.dot(self.cam.eye - t[0].p) < 0. {
            normal = -normal
        }
        for y in y0..y1 {
            for x in x0..x1 {
                let dx = x as f32 + 0.5 - a.x;
                let dy = y as f32 + 0.5 - a.y;
                let mut j = (dx * v.y - dy * v.x) / det;
                let mut k = (dy * u.x - dx * u.y) / det;
                let mut i = 1. - j - k;
                if i.min(j).min(k) < -1e-5 {
                    continue;
                }
                let z = if self.cam.perspective {
                    i /= a.z;
                    j /= b.z;
                    k /= c.z;
                    let z = (i + j + k).recip();
                    i *= z;
                    j *= z;
                    k *= z;
                    z
                } else {
                    i * a.z + j * b.z + k * c.z
                };
                let idx = (y * self.cam.w + x) as usize;
                if z >= self.depth[idx] {
                    continue;
                }
                if let Some(image) = &mut self.output {
                    let uv = t[0].uv * i + t[1].uv * j + t[2].uv * k;
                    if mat == "marking.crosswalk" && uv.x.rem_euclid(1.2) > 0.58
                        || mat.starts_with("marking.dashed")
                            && uv.y.rem_euclid(if mat.ends_with("6-9") { 15. } else { 8. })
                                > if mat.ends_with("6-9") { 6. } else { 3. }
                    {
                        continue;
                    }
                    let p = t[0].p * i + t[1].p * j + t[2].p * k;
                    let (mut color, glass) = material(mat, p, normal, uv, tint);
                    if let Some(texture) = self.current.filter(|_| !mat.ends_with("#mass")) {
                        let (sample, alpha) = texel(texture, uv);
                        if mat.ends_with("#leaf") {
                            if alpha < 128 {
                                continue;
                            }
                            color = mul(sample, tint) * 1.30;
                        } else if mat.starts_with("asphalt") {
                            color = sample * 0.58 + color * 0.39;
                        } else {
                            color = color.lerp(sample, 0.8);
                        }
                    }
                    let roughness = match mat {
                        "asphalt" | "asphalt.cycle" | "asphalt.repair" => 0.68,
                        "roof" | "roof.tile" | "roof.terracotta" => 0.57,
                        "water" => 0.18,
                        m if m.starts_with("car/body") => 0.27,
                        _ => 1.,
                    };
                    image[idx] = Surface {
                        roughness,
                        leaf: mat.ends_with("#leaf"),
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
fn material(mat: &str, p: V, n: V, uv: V, tint: V) -> (V, bool) {
    let noise = hash((p.x + p.y) * 19., p.z * 19.);
    let mut glass = false;
    let base = match mat {
        "cnfacade" | "wall.render" if n.y.abs() < 0.4 => {
            let q = if mat == "cnfacade" {
                uv
            } else {
                V::new(p.x * n.z - p.z * n.x, p.y / 3.1, 0.)
            };
            let seed = hash((p.dot(n) * 0.3).round(), 55.);
            let u = q.x / (2.45 + 1.55 * seed);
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
        "parcel.green" | "median.plant" | "hedge" | "hedge.clipped" => {
            V::new(85., 104., 52.) * (0.8 + noise * 0.3)
        }
        m if m.ends_with("#mass") => V::new(65., 91., 39.) * (0.6 + noise * 0.65),
        m if m.ends_with("#bark") => V::new(76., 62., 48.),
        m if m.contains("glass") || m.starts_with("ground/") => {
            glass = true;
            V::new(61., 89., 107.)
        }
        m if m.starts_with("car/body") => tint * 210. + V::new(20., 20., 20.),
        m if m.starts_with("car/") || m == "wire" || m == "trim.dark" => V::new(37., 39., 42.),
        "roof.terracotta" | "roof.tile" => V::new(127., 67., 45.),
        "roof" => V::new(108., 103., 95.),
        "cnres.paint" | "cnres.trim" | "cnshop/street" | "sign/shop" => {
            tint * 176. + V::new(39., 37., 35.)
        }
        _ => V::new(150., 146., 139.),
    };
    (base, glass)
}
pub fn render(g: &SceneGeometry, v: &View) -> RgbImage {
    let target = vec(v.target);
    let size = 3072;
    let sun = Camera::new(
        target + vec(v.sun).normalized_or_up() * 1500.,
        target,
        size,
        size,
        size as f32 / (2.3 * v.radius),
        false,
    );
    let mut pass = Pass {
        cam: sun,
        depth: vec![f32::INFINITY; (size * size) as usize],
        current: None,
        textures: &[],
        output: None,
    };
    pass.draw(g, None);
    let shadow = Shadow {
        cam: pass.cam,
        z: pass.depth,
    };
    let aa = if v.width * v.height <= 2_100_000 {
        2
    } else {
        1
    };
    let (w, h) = (aa * v.width, aa * v.height);
    let cam = Camera::new(
        vec(v.eye),
        target,
        w,
        h,
        h as f32 * 0.5 / (v.fov.to_radians() * 0.5).tan(),
        true,
    );
    // Align the haze gradient with the actual horizon, including tilted shots.
    let mut img = RgbImage::from_fn(w, h, |x, y| {
        let dir = (cam.forward * cam.scale
            + cam.up * (h as f32 * 0.5 - y as f32)
            + cam.right * (x as f32 - w as f32 * 0.5))
            .normalized_or_up();
        let haze = V::new(182., 198., 214.);
        let sky = haze.lerp(V::new(57., 119., 187.), dir.y.clamp(0., 1.).sqrt());
        let glare = dir.dot(-shadow.cam.forward).max(0.).powi(18);
        rgb(sky + V::new(80., 68., 51.) * glare)
    });
    let mut textures = city_scene::leaf_cards::leaf_card_textures(128);
    textures.extend(city_scene::leaf_cards::plant_card_textures(128));
    textures.extend([
        city_scene::textures::asphalt_texture(256),
        city_scene::textures::paving_texture(256),
    ]);
    textures.extend(city_scene::textures::ground_floor_textures(256));
    let mut surfaces = vec![Surface::default(); (w * h) as usize];
    let mut scene = bvh::Scene::default();
    let mut pass = Pass {
        cam,
        depth: vec![f32::INFINITY; (w * h) as usize],
        current: None,
        textures: &textures,
        output: Some(&mut surfaces),
    };
    pass.draw(g, Some(&mut scene));
    let depth = pass.depth;
    let scale = pass.cam.scale;
    scene.build();
    lighting::resolve(&scene, &surfaces, &depth, &shadow, &mut img, v);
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
            cam: Camera::new(V::default(), V::new(0., 0., -1.), 32, 32, 16., true),
            depth: vec![f32::INFINITY; 1024],
            current: None,
            textures: &[],
            output: None,
        }
    }
    fn triangle(z: f32) -> [Vertex; 3] {
        [(-1., -1.), (1., -1.), (0., 1.)].map(|(x, y)| Vertex {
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
    fn reject_degenerate_view() {
        let v = View {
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
