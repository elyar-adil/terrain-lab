//! Persistent OpenGL resources. All GL calls run on the eframe paint thread
//! with its context current. Scene generation stays on the worker.
use super::*;
use city_scene::{mesh::Instance, scene::NativeScene};
use eframe::glow::{self as gl, Context as Gl, HasContext};
use std::sync::Mutex;
mod groundcover;
mod labels;
mod lights;
mod motion;
mod shadows;
use motion::Motion;
mod skyline;
mod weather;

const SIZE: i32 = 2048;

/// Allocate extra spatial samples below QHD, keeping the requested output
/// and the calibrated frustum independent of the rounded sensor dimensions.
pub(super) fn sensor_size(w: i32, h: i32, scale: f32) -> [i32; 2] {
    let scale = if scale == 0. {
        (2560. * 1440. / (w as f32 * h as f32)).sqrt().clamp(1., 2.)
    } else {
        scale
    };
    [w, h].map(|n| (n as f32 * scale).round() as i32)
}
type Program = gl::NativeProgram;
type Texture = gl::NativeTexture;
type Buffer = gl::NativeBuffer;
#[derive(Default)]
pub struct Live {
    state: Arc<Mutex<Option<Renderer>>>,
    pub error: Arc<Mutex<Option<String>>>,
}

impl Live {
    pub fn restart(&self) {
        if let Some(r) = self.state.lock().unwrap().as_mut() {
            if let Some(m) = r.motion.as_mut() {
                *m = Motion::new(m.template.clone());
            }
            r.weather_time = 0.;
            r.lights.invalidate();
            r.last_camera = None;
        }
    }
    pub fn paint(&self, ui: &Ui, rect: egui::Rect, scene: Arc<NativeScene>, v: View, dt: f32) {
        let state = self.state.clone();
        let error = self.error.clone();
        let ctx = ui.ctx().clone();
        let cb = eframe::egui_glow::CallbackFn::new(move |info, painter| {
            let g = painter.gl();
            let px = info.viewport_in_pixels();
            let mut slot = state.lock().unwrap();
            let result = (|| {
                if slot.is_none() {
                    *slot = Some(Renderer::new(g)?);
                }
                slot.as_mut().unwrap().paint(
                    g,
                    &scene,
                    v,
                    [px.left_px, px.from_bottom_px, px.width_px, px.height_px],
                    dt,
                )
            })();
            if let Err(e) = result {
                *error.lock().unwrap() = Some(e);
                ctx.request_repaint();
            }
        });
        ui.painter().add(egui::PaintCallback {
            rect,
            callback: Arc::new(cb),
        });
    }
    pub fn destroy(&self, g: &Gl) {
        if let Some(r) = self.state.lock().unwrap().take() {
            r.destroy(g)
        }
    }
}

fn program(g: &Gl, vs: &str, fs: &str) -> std::result::Result<Program, String> {
    unsafe {
        let p = g.create_program()?;
        for (kind, src) in [(gl::VERTEX_SHADER, vs), (gl::FRAGMENT_SHADER, fs)] {
            let s = g.create_shader(kind)?;
            g.shader_source(s, src);
            g.compile_shader(s);
            if !g.get_shader_compile_status(s) {
                let msg = g.get_shader_info_log(s);
                g.delete_shader(s);
                g.delete_program(p);
                return Err(msg);
            }
            g.attach_shader(p, s);
            g.delete_shader(s);
        }
        g.link_program(p);
        if !g.get_program_link_status(p) {
            let msg = g.get_program_info_log(p);
            g.delete_program(p);
            return Err(msg);
        }
        Ok(p)
    }
}
struct Batch {
    vao: gl::NativeVertexArray,
    buffers: [Buffer; 3],
    count: i32,
    instances: Vec<[f32; 15]>,
    wheels: [f32; 3],
    distant_lamps: Option<[[f32; 4]; 2]>,
    radius: f32,
    tree: bool,
    deciduous: bool,
    // Index into the traffic simulation, fixed at spawn for every part.
    agents: Vec<usize>,
    far_car: bool,
    casts: bool,
    kind: i32,
    base: [f32; 3],
    map: Option<(Texture, f32, f32)>,
}

// Bake each storey's actual opening intervals. Each texel describes a
// single pane in normalized wall coordinates, including its sill and head.
const ROW_WIDTH: usize = 1028;

// Foliage does not use the facade row. Keep the density of the species in
// the low byte, bit 8 for evergreen foliage. A zero density marks plant
// forms with no simplified canopy to take over from their cards at range.
fn foliage_flags(mat: &str) -> u16 {
    use city_scene::species::by_key;
    mat.strip_prefix("tree/")
        .and_then(|key| key.split('/').next())
        .and_then(by_key)
        .map_or(0, |species| {
            let density = if species.canopy.is_plant_form() {
                0
            } else {
                (species.density * 255.).round().clamp(1., 255.) as u16
            };
            density | ((species.evergreen as u16) << 8)
        })
}

fn openings(scene: &NativeScene) -> Vec<[f32; 4]> {
    use city_scene::facades::cn_grammar::*;
    let mut rows = vec![[0.; 4]; ROW_WIDTH * scene.elevations.len().max(1)];
    for (row, e) in scene.elevations.iter().enumerate() {
        let h = e.storey_m;
        // Four trailing texels hold metric frame and cladding parameters.
        let meta = row * ROW_WIDTH + 1024;
        let [r, g, b] = e.frame;
        rows[meta] = [
            e.width,
            h,
            e.weather,
            if e.flags & FLAG_DEEP_REVEAL != 0 {
                0.21
            } else {
                0.105
            },
        ];
        rows[meta + 1] = [r, g, b, e.grille_storeys as f32];
        let [r, g, b] = e.tint;
        rows[meta + 2] = [
            r,
            g,
            b,
            match e.glass {
                Glass::Curtain => 2.,
                Glass::Office => 1.,
                _ => 0.,
            },
        ];
        let [r, g, b] = e.trim;
        rows[meta + 3] = [
            r,
            g,
            b,
            if e.flags & FLAG_SLAB_BAND != 0 {
                0.14
            } else {
                0.
            },
        ];
        for span in &e.spans {
            let w = span.x1 - span.x0;
            let (low, high, count) = match span.part {
                Part::Window {
                    sill, head, panes, ..
                } => (sill, head, panes),
                Part::Bay { panes, .. } => (BAY_SILL_M, bay_head(h), panes),
                Part::Stair => (1.35, h - 0.25, 2),
                Part::Balcony { .. } | Part::Loggia { .. } => (0., door_head(h), 3),
                Part::Curtain { module } => (0., h, (w / module).round() as u8),
                _ => continue,
            };
            let step = w / count.max(1) as f32;
            for k in 0..count.max(1) {
                let x = (span.x0 + step * k as f32) / e.width;
                let end = x + step / e.width;
                let col = |x: f32| (1024. * x).round().clamp(0., 1024.) as usize + row * ROW_WIDTH;
                rows[col(x)..col(end)].fill([x, end, low / h, high / h]);
            }
        }
    }
    rows
}

struct Renderer {
    weather: weather::Weather,
    lights: lights::Lights,
    weather_time: f64,
    environment: environment::Environment,
    motion: Option<Motion>,
    seconds: f32,
    district_shadows: [Texture; 2],
    near_shadows: [Texture; 2],
    shadow_region: Option<[f32; 3]>,
    windows: Texture,
    sky: Texture,
    atmosphere: Program,
    sky_key: Option<(u32, [f32; 3], f32, f32)>,
    skyline: skyline::Map,
    surface: Program,
    finish: Program,
    develop: Program,
    sensor: Texture,
    sensor_fbo: gl::NativeFramebuffer,
    quad: gl::NativeVertexArray,
    fbo: gl::NativeFramebuffer,
    depth: Texture,
    color: Texture,
    size: [i32; 2],
    output_size: [i32; 2],
    maps: Vec<Texture>,
    batches: Vec<Batch>,
    garden: groundcover::Garden,
    source: std::sync::Weak<NativeScene>,
    anchor: [f32; 3],
    last_sun: Option<([f32; 3], f32)>,
    last_camera: Option<([f32; 3], [f32; 3], f32, f32, crate::lens::Lens)>,
}

fn allocate(g: &Gl, t: Texture, w: i32, h: i32, depth: bool) {
    unsafe {
        g.bind_texture(gl::TEXTURE_2D, Some(t));
        let (internal, format, ty) = if depth {
            (gl::DEPTH_COMPONENT24, gl::DEPTH_COMPONENT, gl::UNSIGNED_INT)
        } else {
            (gl::RGBA16F, gl::RGBA, gl::HALF_FLOAT)
        };
        g.tex_image_2d(
            gl::TEXTURE_2D,
            0,
            internal as i32,
            w,
            h,
            0,
            format,
            ty,
            gl::PixelUnpackData::Slice(None),
        );
        for param in [gl::TEXTURE_MIN_FILTER, gl::TEXTURE_MAG_FILTER] {
            g.tex_parameter_i32(gl::TEXTURE_2D, param, gl::NEAREST as i32);
        }
        for param in [gl::TEXTURE_WRAP_S, gl::TEXTURE_WRAP_T] {
            g.tex_parameter_i32(gl::TEXTURE_2D, param, gl::CLAMP_TO_EDGE as i32);
        }
    }
}
impl Renderer {
    fn new(g: &Gl) -> std::result::Result<Self, String> {
        unsafe {
            let daylight = concat!(
                include_str!("environment.glsl"),
                "\n",
                include_str!("daylight.glsl")
            );
            let shader = include_str!("city.frag")
                .replace("#include <daylight>", daylight)
                .replace("#include <conditions>", include_str!("conditions.glsl"))
                .replace("#include <paving>", include_str!("paving.glsl"))
                .replace("#include <labels>", include_str!("labels.glsl"))
                .replace("#include <district>", include_str!("district.glsl"));
            let surface = program(g, include_str!("city.vert"), &shader)?;
            let screen = include_str!("screen.frag").replace("#include <daylight>", daylight);
            let finish = program(g, include_str!("screen.vert"), &screen)?;
            let sky_src = include_str!("atmosphere.frag")
                .replace("#include <environment>", include_str!("environment.glsl"));
            let atmosphere = program(g, include_str!("screen.vert"), &sky_src)?;
            let sky = g.create_texture()?;
            g.bind_texture(gl::TEXTURE_2D, Some(sky));
            g.tex_image_2d(
                gl::TEXTURE_2D,
                0,
                gl::RGBA16F as i32,
                2048,
                512,
                0,
                gl::RGBA,
                gl::FLOAT,
                gl::PixelUnpackData::Slice(None),
            );
            g.tex_parameter_i32(gl::TEXTURE_2D, gl::TEXTURE_WRAP_T, gl::CLAMP_TO_EDGE as i32);
            g.tex_parameter_i32(
                gl::TEXTURE_2D,
                gl::TEXTURE_MIN_FILTER,
                gl::LINEAR_MIPMAP_LINEAR as i32,
            );
            let district_shadows = shadows::maps(g, SIZE)?;
            let near_shadows = shadows::maps(g, shadows::NEAR_SIZE)?;
            let mut maps = vec![];
            for t in raster::textures().iter().chain(labels::textures()) {
                let map = g.create_texture()?;
                maps.push(map);
                g.bind_texture(gl::TEXTURE_2D, Some(map));
                g.tex_image_2d(
                    gl::TEXTURE_2D,
                    0,
                    gl::RGBA8 as i32,
                    t.width as i32,
                    t.height as i32,
                    0,
                    gl::RGBA,
                    gl::UNSIGNED_BYTE,
                    gl::PixelUnpackData::Slice(Some(&t.rgba)),
                );
                g.generate_mipmap(gl::TEXTURE_2D);
                g.tex_parameter_i32(
                    gl::TEXTURE_2D,
                    gl::TEXTURE_MIN_FILTER,
                    gl::LINEAR_MIPMAP_LINEAR as i32,
                );
            }
            Ok(Self {
                weather: weather::Weather::new(g)?,
                lights: lights::Lights::new(g)?,
                weather_time: 0.,
                environment: Default::default(),
                windows: g.create_texture()?,
                sky,
                atmosphere,
                sky_key: None,
                skyline: skyline::Map::new(g)?,
                district_shadows,
                near_shadows,
                shadow_region: None,
                motion: None,
                seconds: 0.,
                surface,
                finish,
                develop: program(g, include_str!("screen.vert"), include_str!("lens.frag"))?,
                sensor: g.create_texture()?,
                sensor_fbo: g.create_framebuffer()?,
                maps,
                quad: g.create_vertex_array()?,
                fbo: g.create_framebuffer()?,
                depth: g.create_texture()?,
                color: g.create_texture()?,
                size: [0; 2],
                output_size: [0; 2],
                source: Default::default(),
                anchor: [0.; 3],
                last_sun: None,
                last_camera: None,
                batches: vec![],
                garden: Default::default(),
            })
        }
    }
    fn clear(&mut self, g: &Gl) {
        unsafe {
            for b in self.batches.drain(..) {
                for buf in b.buffers {
                    g.delete_buffer(buf)
                }
                g.delete_vertex_array(b.vao);
            }
        }
    }
    fn destroy(mut self, g: &Gl) {
        self.clear(g);
        self.skyline.destroy(g);
        self.weather.destroy(g);
        unsafe {
            for t in self
                .maps
                .into_iter()
                .chain(self.district_shadows)
                .chain(self.near_shadows)
                .chain([self.depth, self.color, self.windows])
            {
                g.delete_texture(t)
            }
            g.delete_vertex_array(self.quad);
            g.delete_texture(self.lights.texture);
            g.delete_texture(self.sky);
            g.delete_program(self.atmosphere);
            g.delete_framebuffer(self.fbo);
            g.delete_program(self.surface);
            g.delete_program(self.finish);
            g.delete_program(self.develop);
            g.delete_framebuffer(self.sensor_fbo);
            g.delete_texture(self.sensor);
        }
    }
    fn update_sky(&mut self, g: &Gl, seed: u32, sun: [f32; 3]) -> std::result::Result<(), String> {
        let key = (
            seed,
            sun,
            self.environment.clouds(),
            self.environment.extinction(),
        );
        if self.sky_key == Some(key) {
            return Ok(());
        }
        unsafe {
            // This framebuffer is reused for depth and colour later. Detach
            // the last frame's depth buffer before changing its dimensions.
            g.bind_framebuffer(gl::FRAMEBUFFER, Some(self.fbo));
            g.framebuffer_texture_2d(
                gl::FRAMEBUFFER,
                gl::DEPTH_ATTACHMENT,
                gl::TEXTURE_2D,
                None,
                0,
            );
            g.framebuffer_texture_2d(
                gl::FRAMEBUFFER,
                gl::COLOR_ATTACHMENT0,
                gl::TEXTURE_2D,
                Some(self.sky),
                0,
            );
            g.draw_buffer(gl::COLOR_ATTACHMENT0);
            g.read_buffer(gl::COLOR_ATTACHMENT0);
            if g.check_framebuffer_status(gl::FRAMEBUFFER) != gl::FRAMEBUFFER_COMPLETE {
                return Err("Sky framebuffer incomplete".into());
            }
            g.viewport(0, 0, 2048, 512);
            g.disable(gl::DEPTH_TEST);
            g.use_program(Some(self.atmosphere));
            lights::atmosphere(g, self.atmosphere, self.environment, 0.);
            let loc = |s| g.get_uniform_location(self.atmosphere, s);
            let light = raster::vec(sun).normalized_or_up();
            g.uniform_3_f32(loc("sun").as_ref(), light.x, light.y, light.z);
            g.uniform_2_f32(
                loc("weather").as_ref(),
                urban::hash_u32(seed, 43, 7) * 157.,
                urban::hash_u32(seed, 9, 92) * 157.,
            );
            g.bind_vertex_array(Some(self.quad));
            g.draw_arrays(gl::TRIANGLES, 0, 3);
            g.framebuffer_texture_2d(
                gl::FRAMEBUFFER,
                gl::COLOR_ATTACHMENT0,
                gl::TEXTURE_2D,
                None,
                0,
            );
            g.bind_texture(gl::TEXTURE_2D, Some(self.sky));
            g.generate_mipmap(gl::TEXTURE_2D);
            g.bind_texture(gl::TEXTURE_2D, None);
            g.enable(gl::DEPTH_TEST);
        }
        self.sky_key = Some(key);
        Ok(())
    }
    fn upload(
        &mut self,
        g: &Gl,
        scene: &Arc<NativeScene>,
        v: View,
    ) -> std::result::Result<(), String> {
        if self.source.ptr_eq(&Arc::downgrade(scene)) {
            return Ok(());
        }
        self.clear(g);
        let geo = &scene.geometry;
        self.lights.gather(scene, v.target);
        Motion::attach(&mut self.motion, scene.traffic.as_ref());
        self.seconds = self.motion.as_ref().map_or(0., |m| m.time);
        let mut fleet: [Vec<usize>; city_scene::car::CAR_VARIANTS] = Default::default();
        let mut all = Vec::new();
        let mut taxis = Vec::new();
        if let Some(sim) = &scene.traffic {
            for index in 0..sim.agent_count() {
                fleet[sim.identity(index).variant].push(index);
                all.push(index);
                if sim.identity(index).taxi {
                    taxis.push(index);
                }
            }
        }
        let panes = openings(scene);
        unsafe {
            g.bind_texture(gl::TEXTURE_2D, Some(self.windows));
            g.tex_image_2d(
                gl::TEXTURE_2D,
                0,
                gl::RGBA32F as i32,
                ROW_WIDTH as i32,
                (panes.len() / ROW_WIDTH) as i32,
                0,
                gl::RGBA,
                gl::FLOAT,
                gl::PixelUnpackData::Slice(Some(bytemuck::cast_slice(&panes))),
            );
            for param in [gl::TEXTURE_MIN_FILTER, gl::TEXTURE_MAG_FILTER] {
                g.tex_parameter_i32(gl::TEXTURE_2D, param, gl::NEAREST as i32);
            }
        }
        let identity = [Instance::new(0., 0., 0., 0., 1., [1.; 3])];
        let details = self.garden.prepare(geo, scene.seed);
        for m in geo.meshes.iter().chain(&details.meshes) {
            let mat = m.material.as_str();
            if m.indices.is_empty() {
                continue;
            }
            let list = match &m.instance_of {
                None => &identity[..],
                Some(key) => match geo
                    .instances
                    .iter()
                    .chain(&details.instances)
                    .find(|i| &i.key == key)
                {
                    Some(i) => &i.instances[..],
                    None => continue,
                },
            };
            if list.is_empty() && !mat.starts_with("detail/") {
                continue;
            }
            let key = raster::texture_key(mat);
            let map = raster::textures()
                .iter()
                .enumerate()
                .find(|(_, t)| t.name == key)
                .map(|(i, t)| (self.maps[i], t.tile_width_m, t.tile_height_m));
            let zero = raster::vec([0.; 3]);
            let (color, glass) = raster::material(
                mat,
                zero,
                raster::vec([0., 1., 0.]),
                zero,
                raster::vec([1.; 3]),
            );
            let kind = match mat {
                "sidewalk" | "parcel.paving" | "block.ground" => 17,
                "tactile.guide" | "tactile.warn" => 53,
                "parcel.green" | "median.plant" => 55,
                "tuft" => 54,
                "hedge" | "hedge.clipped" => 18,
                "flowers/red" | "flowers/pink" | "flowers/yellow" => 61,
                "garden.stone" => 62,
                "garden.metal" => 66,
                "detail/grass" => 80,
                "detail/flower" => 81,
                "detail/foliage" => 82,
                "detail/undergrass" => 83,
                "detail/grass_mid" => 84,
                "sign/letters" => 79,
                "cnfacade" => 1,
                "skyline" => 2,
                "furniture/lantern" => 19,
                "furniture/lamp.deco" => 20,
                "furniture/lamp.globe" => 63,
                "garden.spot" => 65,
                "furniture/lamp" | "furniture/lamp.double" => 64,
                "hinterland" => 3,
                "roof" | "roof.terracotta" | "roof.tile" => 4,
                "cnres.paint" | "cnres.trim" | "sign/shop" => 5,
                "cnshop/street" => 6,
                "signal.red" | "signal.amber" | "signal.green" | "signal.off" => 7,
                "road.wear" => 41,
                "viaduct.concrete" | "viaduct.planter" => 49,
                "solar.tubes" => 50,
                _ if mat.starts_with("car/glass") => 51,
                _ if mat.starts_with("car/far.glass") => 75,
                _ if mat.starts_with("car/interior") => 73,
                "car/contact" => 71,
                "car/taxi" => 72,
                "car/driver" => 76,
                _ if mat.starts_with("car/wheel") || mat.starts_with("car/far.wheel") => 74,
                "bridge.concrete" | "bridge.stone" | "kerb" => 42,
                "bridge.steel" | "furniture/railing" => 43,
                "utility.drain" => 44,
                "utility.cover" | "treepit.grate" => 45,
                _ if mat.starts_with("car/rim") => 78,
                _ if mat.starts_with("car/chrome") => 46,
                _ if mat.starts_with("car/lamp.rear") => 56,
                _ if mat.starts_with("car/lamp.front") => 57,
                _ if mat.starts_with("car/lamp.amber") => 58,
                _ if mat.starts_with("car/lens.red") => 47,
                _ if mat.starts_with("car/lens") => 48,
                _ if mat.ends_with("#bark") => 16,
                _ if mat.ends_with("#leaf") => 10,
                _ if mat.ends_with("#mass") => 11,
                _ if mat.starts_with("car/body") => 12,
                _ if mat.starts_with("car/far.body") => 77,
                _ if glass => 13,
                _ if mat.starts_with("asphalt") => 14,
                _ if m.alpha_cutout || mat.starts_with("marking.") || mat.starts_with("sign/") => {
                    15
                }
                _ => 0,
            };
            let map = if kind == 17 {
                None
            } else if kind == 1 {
                Some((self.windows, 0., 0.))
            } else {
                map
            };
            let (kind, map) = labels::bind(mat, &self.maps).unwrap_or((kind, map));
            let species = if matches!(mat, "median.plant" | "hedge" | "kerb") {
                1
            } else {
                foliage_flags(mat)
            };
            let mut vertices = Vec::with_capacity(m.positions.len() * 4);
            for (i, p) in m.positions.chunks_exact(3).enumerate() {
                vertices.extend_from_slice(p);
                vertices.extend_from_slice(&m.normals[i * 3..i * 3 + 3]);
                vertices.extend_from_slice(
                    m.uvs
                        .as_ref()
                        .map_or(&[0., 0.][..], |uv| &uv[i * 2..i * 2 + 2]),
                );
                if let Some(c) = &m.colors {
                    vertices.extend(c[i * 4..i * 4 + 3].iter().map(|&a| a as f32 / 255.))
                } else {
                    vertices.extend([1.; 3])
                }
                let row = if kind == 1 {
                    m.colors.as_ref().map_or(0, |c| u16::from(c[4 * i + 3]))
                } else {
                    species
                };
                if kind == 1
                    && let Some(e) = scene.elevations.get(row as usize)
                {
                    vertices[i * 12 + 6] /= e.width;
                }
                vertices.push(row as f32);
            }
            let mut instances = vec![];
            for i in list {
                let (s, c) = i.rotation_y.sin_cos();
                let [r, g, b] = labels::tint(kind, [i.tint_r, i.tint_g, i.tint_b]);
                instances.push([
                    i.x, i.y, i.z, s, c, i.scale_x, i.scale_y, i.scale_z, r, g, b, 0., 0., 0., 0.,
                ]);
            }
            unsafe {
                let vao = g.create_vertex_array()?;
                g.bind_vertex_array(Some(vao));
                let buffers = [g.create_buffer()?, g.create_buffer()?, g.create_buffer()?];
                for (j, data) in [
                    bytemuck::cast_slice::<f32, u8>(&vertices),
                    bytemuck::cast_slice::<[f32; 15], u8>(&instances),
                ]
                .into_iter()
                .enumerate()
                {
                    g.bind_buffer(gl::ARRAY_BUFFER, Some(buffers[j]));
                    g.buffer_data_u8_slice(gl::ARRAY_BUFFER, data, gl::STATIC_DRAW);
                    let mut offset = 0;
                    for (k, size) in [[3, 3, 2, 4], [3, 2, 3, 3]][j].into_iter().enumerate() {
                        let a = (4 * j + k) as u32;
                        g.enable_vertex_attrib_array(a);
                        g.vertex_attrib_pointer_f32(
                            a,
                            size,
                            gl::FLOAT,
                            false,
                            if j == 0 { 48 } else { 60 },
                            offset,
                        );
                        g.vertex_attrib_divisor(a, j as u32);
                        offset += size * 4;
                    }
                }
                g.enable_vertex_attrib_array(8);
                g.vertex_attrib_pointer_f32(8, 4, gl::FLOAT, false, 60, 44);
                g.vertex_attrib_divisor(8, 1);
                let variant = mat
                    .split_once('~')
                    .and_then(|(_, s)| s.parse::<usize>().ok())
                    .unwrap_or(0);
                g.bind_buffer(gl::ELEMENT_ARRAY_BUFFER, Some(buffers[2]));
                g.buffer_data_u8_slice(
                    gl::ELEMENT_ARRAY_BUFFER,
                    bytemuck::cast_slice(&m.indices),
                    gl::STATIC_DRAW,
                );
                self.batches.push(Batch {
                    vao,
                    buffers,
                    count: m.indices.len() as i32,
                    instances,
                    tree: mat.starts_with("tree/") && species & 255 != 0,
                    deciduous: matches!(kind, 10 | 11) && (1..256).contains(&species),
                    wheels: if ["car/wheel", "car/rim", "car/chrome", "car/far.wheel"]
                        .iter()
                        .any(|part| mat.starts_with(part))
                    {
                        city_scene::car::wheel_dimensions(scene.seed as u64, variant)
                    } else {
                        [0.; 3]
                    },
                    distant_lamps: (kind == 77)
                        .then(|| city_scene::car::distant_lamps(scene.seed as u64, variant)),
                    agents: if matches!(kind, 71 | 76) {
                        all.clone()
                    } else if kind == 72 {
                        taxis.clone()
                    } else if mat.starts_with("car/") {
                        fleet.get(variant).cloned().unwrap_or_default()
                    } else {
                        vec![]
                    },
                    far_car: mat.starts_with("car/far"),
                    radius: if m.instance_of.is_none() {
                        0.
                    } else {
                        m.positions
                            .chunks_exact(3)
                            .map(|p| p[0] * p[0] + p[1] * p[1] + p[2] * p[2])
                            .fold(0., f32::max)
                            .sqrt()
                    },
                    casts: m.cast_shadow && !(80..=84).contains(&kind),
                    kind,
                    base: [color.x / 255., color.y / 255., color.z / 255.],
                    map,
                });
            }
        }
        // Cover lenses and glazing see the already shaded opaque fixtures.
        self.batches.sort_by_key(|b| match b.kind {
            41 | 71 => 1,
            47 | 48 | 51 => 2,
            _ => 0,
        });
        self.source = Arc::downgrade(scene);
        self.anchor = v.target;
        self.last_sun = None;
        Ok(())
    }
    fn paint(
        &mut self,
        g: &Gl,
        scene: &Arc<NativeScene>,
        v: View,
        [x, y, width, height]: [i32; 4],
        dt: f32,
    ) -> std::result::Result<(), String> {
        if width < 1 || height < 1 {
            return Ok(());
        }
        let [w, h] = sensor_size(width, height, v.render_scale);
        if self.output_size != [width, height] {
            self.last_camera = None;
            self.output_size = [width, height];
        }
        self.upload(g, scene, v)?;
        self.garden.populate(&mut self.batches, v.eye);
        if self.environment != v.environment {
            if self.environment.season != v.environment.season {
                self.last_sun = None;
            }
            self.last_camera = None;
            self.environment = v.environment;
        }
        self.weather_time += dt as f64;
        if let Some(motion) = &mut self.motion {
            motion.sample(dt, v.environment.grip());
            self.seconds = motion.time;
            for batch in &mut self.batches {
                if batch.agents.is_empty() {
                    continue;
                }
                let first = batch.instances.len() - batch.agents.len();
                for (instance, &index) in batch.instances[first..].iter_mut().zip(&batch.agents) {
                    let pose = &motion.visible[index];
                    let (s, c) = pose.heading.sin_cos();
                    instance[..5].copy_from_slice(&[pose.x, pose.y, pose.z, s, c]);
                    let brake = if pose.stopped || pose.acceleration < -0.65 {
                        1.
                    } else {
                        0.
                    };
                    // 100 cycles per 70 s signal programme. Independent relay
                    // phases remain continuous when the signal clock wraps.
                    let phase = motion.time * (100. / city_scene::traffic::CYCLE_SECONDS)
                        + index as f32 * 0.618034;
                    let blink = if phase.fract() < 0.49 {
                        pose.indicator as f32
                    } else {
                        0.
                    };
                    instance[11..].copy_from_slice(&[
                        pose.odometer,
                        pose.curvature,
                        pose.pitch,
                        16. + brake + blink * 4.,
                    ]);
                }
            }
            if dt > 0. {
                self.last_camera = None;
            }
        }
        unsafe {
            let output = g.get_parameter_framebuffer(gl::FRAMEBUFFER_BINDING);
            g.disable(gl::BLEND);
            g.disable(gl::SCISSOR_TEST);
            g.enable(gl::DEPTH_TEST);
            g.depth_mask(true);
            g.depth_func(gl::LESS);
            g.active_texture(gl::TEXTURE0);
            let sky = self.update_sky(g, scene.seed, v.sun);
            g.bind_framebuffer(gl::FRAMEBUFFER, output);
            sky?;
            if self.last_sun.is_none_or(|(_, radius)| radius != v.radius) {
                self.skyline.bake(
                    g,
                    &self.batches,
                    self.anchor,
                    v.radius,
                    v.environment.season,
                    output,
                )?;
            }
            if self.size != [w, h] {
                allocate(g, self.depth, w, h, true);
                allocate(g, self.color, w, h, false);
                allocate(g, self.sensor, w, h, false);
                for filter in [gl::TEXTURE_MIN_FILTER, gl::TEXTURE_MAG_FILTER] {
                    g.tex_parameter_i32(gl::TEXTURE_2D, filter, gl::LINEAR as i32);
                }
                g.bind_framebuffer(gl::FRAMEBUFFER, Some(self.sensor_fbo));
                g.framebuffer_texture_2d(
                    gl::FRAMEBUFFER,
                    gl::COLOR_ATTACHMENT0,
                    gl::TEXTURE_2D,
                    Some(self.sensor),
                    0,
                );
                if g.check_framebuffer_status(gl::FRAMEBUFFER) != gl::FRAMEBUFFER_COMPLETE {
                    g.bind_framebuffer(gl::FRAMEBUFFER, output);
                    return Err("incomplete sensor framebuffer".into());
                }
                self.size = [w, h];
                self.last_camera = None;
            }
            g.bind_framebuffer(gl::FRAMEBUFFER, Some(self.fbo));
            let p = self.surface;
            g.use_program(Some(p));
            self.lights
                .bind(g, p, v, self.anchor, self.motion.as_ref(), dt > 0.);
            lights::atmosphere(g, p, v.environment, self.weather_time as f32);
            let loc = |s| g.get_uniform_location(p, s);
            let kind = loc("kind");
            let wheels = loc("wheelHub");
            let lamp_ends = loc("lampEnds[0]");
            let base = loc("base");
            let tile = loc("tile");
            g.uniform_3_f32_slice(loc("anchor").as_ref(), &self.anchor);
            g.uniform_1_f32(loc("extent").as_ref(), v.radius * 1.15);
            g.uniform_1_i32(loc("shadowMap").as_ref(), 1);
            g.uniform_1_i32(loc("nearMap").as_ref(), 6);
            g.uniform_2_f32(
                loc("pavingSeed").as_ref(),
                urban::hash_u32(scene.seed, 17, 3) * 79.,
                urban::hash_u32(scene.seed, 7, 13) * 79.,
            );
            self.skyline.bind(g, p);
            g.active_texture(gl::TEXTURE3);
            g.bind_texture(gl::TEXTURE_2D, Some(self.sky));
            g.uniform_1_i32(loc("daylightMap").as_ref(), 3);
            g.active_texture(gl::TEXTURE0);
            g.uniform_2_f32(
                loc("aspects").as_ref(),
                city_scene::traffic::aspect_at(self.seconds, "ew") as f32,
                city_scene::traffic::aspect_at(self.seconds, "ns") as f32,
            );
            let mut result = Ok(());
            // egui may repaint during pointer hover or CPU export. Reuse
            // colour and depth when only exposure or the UI has changed.
            let pose = (v.eye, v.target, v.fov, v.radius, v.lens);
            let sun = raster::vec(v.sun).normalized_or_up();
            let near = shadows::Near::new(
                raster::vec(v.eye),
                raster::vec(v.target),
                sun,
                raster::vec(self.anchor),
            );
            let relight = self.last_sun != Some((v.sun, v.radius));
            let recenter = relight || self.shadow_region != Some(near.projection);
            if relight {
                self.last_camera = None;
            }
            g.uniform_3_f32_slice(loc("nearRegion").as_ref(), &near.projection);
            g.uniform_2_f32_slice(loc("nearFocus").as_ref(), &near.focus);
            // Each cascade caches fixed casters, then adds moving vehicles.
            // Below the horizon there is no solar contribution at all.
            for pass in 0..5 {
                let shadow = pass != 4;
                let close = matches!(pass, 2 | 3);
                let fixed = matches!(pass, 0 | 2);
                if self.last_camera == Some(pose)
                    || (shadow && sun.y <= -0.005)
                    || (fixed && !(if close { recenter } else { relight }))
                {
                    continue;
                }
                let [base_depth, active_depth] = if close {
                    self.near_shadows
                } else {
                    self.district_shadows
                };
                let side = if close { shadows::NEAR_SIZE } else { SIZE };
                let (a, b) = if shadow { (side, side) } else { (w, h) };
                g.viewport(0, 0, a, b);
                g.framebuffer_texture_2d(
                    gl::FRAMEBUFFER,
                    gl::DEPTH_ATTACHMENT,
                    gl::TEXTURE_2D,
                    Some(if !shadow {
                        self.depth
                    } else if fixed {
                        base_depth
                    } else {
                        active_depth
                    }),
                    0,
                );
                g.framebuffer_texture_2d(
                    gl::FRAMEBUFFER,
                    gl::COLOR_ATTACHMENT0,
                    gl::TEXTURE_2D,
                    (!shadow).then_some(self.color),
                    0,
                );
                let draw = if shadow {
                    gl::NONE
                } else {
                    gl::COLOR_ATTACHMENT0
                };
                g.draw_buffer(draw);
                g.read_buffer(draw);
                if g.check_framebuffer_status(gl::FRAMEBUFFER) != gl::FRAMEBUFFER_COMPLETE {
                    result = Err("Incomplete OpenGL framebuffer".into());
                    break;
                }
                g.clear_color(0., 0., 0., 0.);
                if shadow && !fixed {
                    g.framebuffer_texture_2d(
                        gl::FRAMEBUFFER,
                        gl::DEPTH_ATTACHMENT,
                        gl::TEXTURE_2D,
                        Some(base_depth),
                        0,
                    );
                    g.bind_texture(gl::TEXTURE_2D, Some(active_depth));
                    g.copy_tex_sub_image_2d(gl::TEXTURE_2D, 0, 0, 0, 0, 0, side, side);
                    g.bind_texture(gl::TEXTURE_2D, None);
                    g.framebuffer_texture_2d(
                        gl::FRAMEBUFFER,
                        gl::DEPTH_ATTACHMENT,
                        gl::TEXTURE_2D,
                        Some(active_depth),
                        0,
                    );
                } else {
                    g.clear(gl::DEPTH_BUFFER_BIT | gl::COLOR_BUFFER_BIT);
                }
                camera(g, p, v, width, height);
                g.uniform_1_i32(loc("shadowPass").as_ref(), shadow as i32);
                g.uniform_1_i32(loc("nearPass").as_ref(), close as i32);
                g.active_texture(gl::TEXTURE1);
                g.bind_texture(
                    gl::TEXTURE_2D,
                    (!shadow).then_some(self.district_shadows[1]),
                );
                g.active_texture(gl::TEXTURE6);
                g.bind_texture(gl::TEXTURE_2D, (!shadow).then_some(self.near_shadows[1]));
                g.active_texture(gl::TEXTURE0);
                let mut visible = Vec::new();
                let eye = raster::vec(v.eye);
                let f = (raster::vec(v.target) - eye).normalized_or_up();
                let right = v.lens.right(f);
                let up = right.cross(f);
                let sy = (v.fov.to_radians() * 0.5).tan();
                let sy = sy * v.lens.overscan(sy, width as f32 / height as f32);
                let sx = sy * width as f32 / height as f32;
                for b in &self.batches {
                    if b.deciduous && v.environment.season == environment::Season::Winter {
                        continue;
                    }
                    if shadow && (!b.casts || fixed != b.agents.is_empty() || b.kind == 41) {
                        continue;
                    }
                    if (80..=84).contains(&b.kind)
                        && v.environment.season == environment::Season::Winter
                    {
                        continue;
                    }
                    let mut count = b.instances.len();
                    if b.radius > 0. {
                        visible.clear();
                        for instance in &b.instances {
                            let [x, y, z, _, _, a, bh, c, ..] = *instance;
                            let d = raster::vec([x, y, z]) - eye;
                            let r = b.radius * a.abs().max(bh.abs()).max(c.abs());
                            if (80..=84).contains(&b.kind) {
                                let range = groundcover::range(b.kind);
                                if b.kind == 84 && d.dot(d) < 3.8 * 3.8 {
                                    continue;
                                }
                                if d.dot(d) > range * range {
                                    continue;
                                }
                            }
                            if close && !near.contains(raster::vec([x, y, z]), r) {
                                continue;
                            }
                            if !b.agents.is_empty() {
                                let lod = match b.kind {
                                    71 => d.length() > 140.,
                                    72 => d.length() > 180.,
                                    _ => b.far_car != (shadow || d.length() > 62.),
                                };
                                if (x - self.anchor[0]).abs().max((z - self.anchor[2]).abs())
                                    > v.radius + 8.
                                    || lod
                                {
                                    continue;
                                }
                            }
                            if b.tree && b.kind == 10 {
                                // The crown core also fills the gaps between close
                                // sprays. Only the individual cards are range-limited.
                                let dist = if shadow {
                                    raster::vec([x, y, z]).distance(raster::vec(self.anchor))
                                } else {
                                    d.length()
                                };
                                if !close && dist > if shadow { 95. } else { 175. } {
                                    continue;
                                }
                            }
                            if !shadow {
                                let z = d.dot(f);
                                if z < -r
                                    || d.dot(right).abs() > z * sx + r * sx.hypot(1.)
                                    || d.dot(up).abs() > z * sy + r * sy.hypot(1.)
                                {
                                    continue;
                                }
                            }
                            visible.push(*instance);
                        }
                        count = visible.len();
                        if count == 0 {
                            continue;
                        }
                        g.bind_buffer(gl::ARRAY_BUFFER, Some(b.buffers[1]));
                        g.buffer_data_u8_slice(
                            gl::ARRAY_BUFFER,
                            bytemuck::cast_slice(&visible),
                            gl::STREAM_DRAW,
                        );
                    }
                    g.uniform_1_i32(kind.as_ref(), b.kind);
                    g.uniform_3_f32_slice(wheels.as_ref(), &b.wheels);
                    if let Some(ends) = b.distant_lamps {
                        g.uniform_4_f32_slice(lamp_ends.as_ref(), ends.as_flattened());
                    }
                    g.uniform_3_f32_slice(base.as_ref(), &b.base);
                    if let Some((t, u, v)) = b.map {
                        g.bind_texture(gl::TEXTURE_2D, Some(t));
                        g.uniform_2_f32(tile.as_ref(), u, v);
                    } else {
                        g.uniform_2_f32(tile.as_ref(), 0., 0.)
                    }
                    let translucent = matches!(b.kind, 47 | 48 | 51);
                    if translucent {
                        g.enable(gl::BLEND);
                        // Keep the surface depth for haze. Clear the deferred
                        // facade/wet-road normal marker behind this vehicle.
                        g.blend_func_separate(
                            gl::SRC_ALPHA,
                            gl::ONE_MINUS_SRC_ALPHA,
                            gl::ZERO,
                            gl::ZERO,
                        );
                    } else if matches!(b.kind, 41 | 71) {
                        g.enable(gl::BLEND);
                        g.blend_func_separate(gl::ZERO, gl::SRC_COLOR, gl::ZERO, gl::ONE);
                        g.depth_mask(false);
                    }
                    g.bind_vertex_array(Some(b.vao));
                    // A single glazing mesh contains both sides of the cabin.
                    // Blend the far panes first. Otherwise the mesh's triangle
                    // order determines whether the opposite window is visible.
                    if b.kind == 51 {
                        g.enable(gl::CULL_FACE);
                        g.cull_face(gl::FRONT);
                        g.draw_elements_instanced(
                            gl::TRIANGLES,
                            b.count,
                            gl::UNSIGNED_INT,
                            0,
                            count as i32,
                        );
                        g.cull_face(gl::BACK);
                    }
                    g.draw_elements_instanced(
                        gl::TRIANGLES,
                        b.count,
                        gl::UNSIGNED_INT,
                        0,
                        count as i32,
                    );
                    if b.kind == 51 {
                        g.disable(gl::CULL_FACE);
                    }
                    if matches!(b.kind, 41 | 71) || translucent {
                        g.depth_mask(true);
                        g.disable(gl::BLEND);
                        g.blend_func(gl::ONE, gl::ONE_MINUS_SRC_ALPHA);
                    }
                }
                if !shadow {
                    self.last_sun = Some((v.sun, v.radius));
                    self.shadow_region = Some(near.projection);
                    self.last_camera = Some(pose);
                }
            }
            if result.is_ok() {
                result = self.extract_lights(g, v);
            }
            g.bind_framebuffer(gl::FRAMEBUFFER, output);
            g.viewport(x, y, width, height);
            g.enable(gl::SCISSOR_TEST);
            g.disable(gl::DEPTH_TEST);
            if result.is_ok() {
                g.bind_framebuffer(gl::FRAMEBUFFER, Some(self.sensor_fbo));
                g.viewport(0, 0, w, h);
                g.disable(gl::SCISSOR_TEST);
                let p = self.finish;
                g.use_program(Some(p));
                g.uniform_1_i32(g.get_uniform_location(p, "glowMap").as_ref(), 5);
                lights::atmosphere(g, p, v.environment, self.weather_time as f32);
                camera(g, p, v, width, height);
                g.uniform_1_f32(
                    g.get_uniform_location(p, "exposure").as_ref(),
                    v.exposure.exp2(),
                );
                g.uniform_1_i32(g.get_uniform_location(p, "depthMap").as_ref(), 1);
                self.skyline.bind(g, p);
                g.uniform_3_f32_slice(g.get_uniform_location(p, "anchor").as_ref(), &self.anchor);
                g.uniform_1_i32(g.get_uniform_location(p, "daylightMap").as_ref(), 3);
                g.active_texture(gl::TEXTURE0);
                g.bind_texture(gl::TEXTURE_2D, Some(self.color));
                g.active_texture(gl::TEXTURE1);
                g.bind_texture(gl::TEXTURE_2D, Some(self.depth));
                g.bind_vertex_array(Some(self.quad));
                g.draw_arrays(gl::TRIANGLES, 0, 3);
                self.precipitation(g, v);
                g.bind_texture(gl::TEXTURE_2D, None);
                g.bind_framebuffer(gl::FRAMEBUFFER, output);
                g.viewport(x, y, width, height);
                g.enable(gl::SCISSOR_TEST);
                g.active_texture(gl::TEXTURE0);
                g.bind_texture(gl::TEXTURE_2D, Some(self.sensor));
                g.use_program(Some(self.develop));
                let u = |s| g.get_uniform_location(self.develop, s);
                let a = width as f32 / height as f32;
                let t = (v.fov.to_radians() * 0.5).tan();
                g.uniform_1_f32(u("k1").as_ref(), v.lens.k1);
                g.uniform_1_f32(u("overscan").as_ref(), v.lens.overscan(t, a));
                g.uniform_2_f32(u("tangent").as_ref(), a * t, t);
                g.uniform_2_f32(
                    u("scale").as_ref(),
                    w as f32 / width as f32,
                    h as f32 / height as f32,
                );
                g.draw_arrays(gl::TRIANGLES, 0, 3);
            }
            g.active_texture(gl::TEXTURE6);
            g.bind_texture(gl::TEXTURE_2D, None);
            g.active_texture(gl::TEXTURE5);
            g.bind_texture(gl::TEXTURE_2D, None);
            g.active_texture(gl::TEXTURE4);
            g.bind_texture(gl::TEXTURE_2D, None);
            g.active_texture(gl::TEXTURE3);
            g.bind_texture(gl::TEXTURE_2D, None);
            g.active_texture(gl::TEXTURE2);
            g.bind_texture(gl::TEXTURE_2D, None);
            g.active_texture(gl::TEXTURE0);
            g.bind_vertex_array(None);
            g.bind_texture(gl::TEXTURE_2D, None);
            g.enable(gl::BLEND);
            result
        }
    }
}
fn camera(g: &Gl, p: Program, v: View, w: i32, h: i32) {
    let f = (raster::vec(v.target) - raster::vec(v.eye)).normalized_or_up();
    let r = v.lens.right(f);
    let t = (v.fov.to_radians() * 0.5).tan();
    let t = t * v.lens.overscan(t, w as f32 / h as f32);
    unsafe {
        let loc = |s| g.get_uniform_location(p, s);
        for (name, d) in [
            ("forward", f),
            ("right", r),
            ("up", r.cross(f)),
            ("sun", raster::vec(v.sun).normalized_or_up()),
            ("eye", raster::vec(v.eye)),
        ] {
            g.uniform_3_f32(loc(name).as_ref(), d.x, d.y, d.z)
        }
        g.uniform_2_f32(loc("slope").as_ref(), t * w as f32 / h as f32, t);
    }
}

#[cfg(any(windows, target_os = "linux"))]
pub(super) mod capture;

#[cfg(test)]
mod tests;
