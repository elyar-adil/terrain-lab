//! Persistent OpenGL resources. All GL calls run on the eframe paint thread
//! with its context current. Scene generation stays on the worker.
use super::*;
use city_scene::{mesh::Instance, scene::NativeScene};
use eframe::glow::{self as gl, Context as Gl, HasContext};
use std::sync::Mutex;

const SIZE: i32 = 2048;
type Program = gl::NativeProgram;
type Texture = gl::NativeTexture;
type Buffer = gl::NativeBuffer;
#[derive(Default)]
pub struct Live {
    state: Arc<Mutex<Option<Renderer>>>,
    pub error: Arc<Mutex<Option<String>>>,
}

impl Live {
    pub fn paint(&self, ui: &Ui, rect: egui::Rect, scene: Arc<NativeScene>, v: View) {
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
    instances: Vec<[f32; 11]>,
    radius: f32,
    tree: bool,
    casts: bool,
    kind: i32,
    base: [f32; 3],
    map: Option<(Texture, f32, f32)>,
}

// Bake each storey's actual opening intervals. Each texel describes a
// single pane in normalized wall coordinates, including its sill and head.
fn openings(scene: &NativeScene) -> Vec<[f32; 4]> {
    use city_scene::facades::cn_grammar::*;
    let mut rows = vec![[0.; 4]; 1024 * scene.elevations.len().max(1)];
    for (row, e) in scene.elevations.iter().enumerate() {
        let h = e.storey_m;
        for span in &e.spans {
            let w = span.x1 - span.x0;
            let (low, high, count) = match span.part {
                Part::Window {
                    sill, head, panes, ..
                } => (sill, head, panes),
                Part::Bay { panes, .. } => (BAY_SILL_M, bay_head(h), panes),
                Part::Stair => (1.35, h - 0.25, 2),
                Part::Balcony { .. } | Part::Loggia { .. } => (0., door_head(h), 3),
                Part::Curtain { module } => (0.82, h, (w / module).round() as u8),
                _ => continue,
            };
            let step = w / count.max(1) as f32;
            for k in 0..count.max(1) {
                let x = (span.x0 + step * k as f32) / e.width;
                let end = x + step / e.width;
                let col = |x: f32| (1024. * x).round().clamp(0., 1024.) as usize + row * 1024;
                rows[col(x)..col(end)].fill([x, end, low / h, high / h]);
            }
        }
    }
    rows
}

struct Renderer {
    windows: Texture,
    surface: Program,
    finish: Program,
    quad: gl::NativeVertexArray,
    fbo: gl::NativeFramebuffer,
    shadow: Texture,
    depth: Texture,
    color: Texture,
    size: [i32; 2],
    maps: Vec<Texture>,
    batches: Vec<Batch>,
    source: std::sync::Weak<NativeScene>,
    anchor: [f32; 3],
    last_sun: Option<[f32; 3]>,
    last_camera: Option<([f32; 3], [f32; 3], f32, f32)>,
}

fn allocate(g: &Gl, t: Texture, w: i32, h: i32, depth: bool) {
    unsafe {
        g.bind_texture(gl::TEXTURE_2D, Some(t));
        let (internal, format, ty) = if depth {
            (gl::DEPTH_COMPONENT24, gl::DEPTH_COMPONENT, gl::UNSIGNED_INT)
        } else {
            (gl::RGBA8, gl::RGBA, gl::UNSIGNED_BYTE)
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
            let surface = program(g, include_str!("city.vert"), include_str!("city.frag"))?;
            let finish = program(g, include_str!("screen.vert"), include_str!("screen.frag"))?;
            let shadow = g.create_texture()?;
            allocate(g, shadow, SIZE, SIZE, true);
            g.tex_parameter_i32(
                gl::TEXTURE_2D,
                gl::TEXTURE_COMPARE_MODE,
                gl::COMPARE_REF_TO_TEXTURE as i32,
            );
            for filter in [gl::TEXTURE_MIN_FILTER, gl::TEXTURE_MAG_FILTER] {
                g.tex_parameter_i32(gl::TEXTURE_2D, filter, gl::LINEAR as i32);
            }
            let mut maps = vec![];
            for t in raster::textures() {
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
                windows: g.create_texture()?,
                surface,
                finish,
                shadow,
                maps,
                quad: g.create_vertex_array()?,
                fbo: g.create_framebuffer()?,
                depth: g.create_texture()?,
                color: g.create_texture()?,
                size: [0; 2],
                source: Default::default(),
                anchor: [0.; 3],
                last_sun: None,
                last_camera: None,
                batches: vec![],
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
        unsafe {
            for t in
                self.maps
                    .into_iter()
                    .chain([self.shadow, self.depth, self.color, self.windows])
            {
                g.delete_texture(t)
            }
            g.delete_vertex_array(self.quad);
            g.delete_framebuffer(self.fbo);
            g.delete_program(self.surface);
            g.delete_program(self.finish);
        }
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
        let panes = openings(scene);
        unsafe {
            g.bind_texture(gl::TEXTURE_2D, Some(self.windows));
            g.tex_image_2d(
                gl::TEXTURE_2D,
                0,
                gl::RGBA32F as i32,
                1024,
                (panes.len() / 1024) as i32,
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
        for m in &geo.meshes {
            let mat = m.material.as_str();
            if mat.starts_with("car/far")
                || matches!(mat, "tuft" | "road.wear")
                || m.indices.is_empty()
            {
                continue;
            }
            let list = match &m.instance_of {
                None => &identity[..],
                Some(key) => match geo.instances.iter().find(|i| &i.key == key) {
                    Some(i) => &i.instances[..],
                    None => continue,
                },
            };
            if list.is_empty() {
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
                "parcel.green" | "hedge" | "hedge.clipped" | "median.plant" => 18,
                "cnfacade" => 1,
                "skyline" => 2,
                "furniture/lantern" => 19,
                "furniture/lamp.deco" => 20,
                "hinterland" => 3,
                "roof" | "roof.terracotta" | "roof.tile" => 4,
                "cnres.paint" | "cnres.trim" | "sign/shop" => 5,
                "cnshop/street" => 6,
                "signal.red" => 7,
                "signal.amber" => 8,
                "signal.green" => 9,
                _ if mat.ends_with("#bark") => 16,
                _ if mat.ends_with("#leaf") => 10,
                _ if mat.ends_with("#mass") => 11,
                _ if mat.starts_with("car/body") => 12,
                _ if glass => 13,
                _ if mat.starts_with("asphalt") => 14,
                _ if m.alpha_cutout || mat.starts_with("marking.") || mat.starts_with("sign/") => {
                    15
                }
                _ => 0,
            };
            let map = if kind == 1 {
                Some((self.windows, 0., 0.))
            } else {
                map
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
                    m.colors.as_ref().map_or(0, |c| c[4 * i + 3])
                } else {
                    0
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
                instances.push([
                    i.x, i.y, i.z, s, c, i.scale_x, i.scale_y, i.scale_z, i.tint_r, i.tint_g,
                    i.tint_b,
                ]);
            }
            unsafe {
                let vao = g.create_vertex_array()?;
                g.bind_vertex_array(Some(vao));
                let buffers = [g.create_buffer()?, g.create_buffer()?, g.create_buffer()?];
                for (j, data) in [
                    bytemuck::cast_slice::<f32, u8>(&vertices),
                    bytemuck::cast_slice::<[f32; 11], u8>(&instances),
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
                            if j == 0 { 48 } else { 44 },
                            offset,
                        );
                        g.vertex_attrib_divisor(a, j as u32);
                        offset += size * 4;
                    }
                }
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
                    tree: mat.starts_with("tree/"),
                    radius: if m.instance_of.is_none() {
                        0.
                    } else {
                        m.positions
                            .chunks_exact(3)
                            .map(|p| p[0] * p[0] + p[1] * p[1] + p[2] * p[2])
                            .fold(0., f32::max)
                            .sqrt()
                    },
                    casts: m.cast_shadow,
                    kind,
                    base: [color.x / 255., color.y / 255., color.z / 255.],
                    map,
                });
            }
        }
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
        [x, y, w, h]: [i32; 4],
    ) -> std::result::Result<(), String> {
        if w < 1 || h < 1 {
            return Ok(());
        }
        self.upload(g, scene, v)?;
        unsafe {
            let output = g.get_parameter_framebuffer(gl::FRAMEBUFFER_BINDING);
            g.disable(gl::BLEND);
            g.disable(gl::SCISSOR_TEST);
            g.enable(gl::DEPTH_TEST);
            g.depth_mask(true);
            g.depth_func(gl::LESS);
            g.active_texture(gl::TEXTURE0);
            if self.size != [w, h] {
                allocate(g, self.depth, w, h, true);
                allocate(g, self.color, w, h, false);
                self.size = [w, h];
                self.last_camera = None;
            }
            g.bind_framebuffer(gl::FRAMEBUFFER, Some(self.fbo));
            let p = self.surface;
            g.use_program(Some(p));
            let loc = |s| g.get_uniform_location(p, s);
            let kind = loc("kind");
            let base = loc("base");
            let tile = loc("tile");
            g.uniform_3_f32_slice(loc("anchor").as_ref(), &self.anchor);
            g.uniform_1_f32(loc("extent").as_ref(), v.radius * 1.15);
            g.uniform_1_i32(loc("shadowMap").as_ref(), 1);
            let mut result = Ok(());
            // egui may repaint during pointer hover or CPU export. Reuse
            // colour and depth when only exposure or the UI has changed.
            let pose = (v.eye, v.target, v.fov, v.radius);
            if self.last_sun != Some(v.sun) {
                self.last_camera = None;
            }
            for shadow in [true, false] {
                if !shadow && self.last_camera == Some(pose) {
                    continue;
                }
                if shadow && self.last_sun == Some(v.sun) {
                    continue;
                }
                let (a, b) = if shadow { (SIZE, SIZE) } else { (w, h) };
                g.viewport(0, 0, a, b);
                g.framebuffer_texture_2d(
                    gl::FRAMEBUFFER,
                    gl::DEPTH_ATTACHMENT,
                    gl::TEXTURE_2D,
                    Some(if shadow { self.shadow } else { self.depth }),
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
                g.clear(gl::DEPTH_BUFFER_BIT | gl::COLOR_BUFFER_BIT);
                camera(g, p, v, w, h);
                g.uniform_1_i32(loc("shadowPass").as_ref(), shadow as i32);
                g.active_texture(gl::TEXTURE1);
                g.bind_texture(gl::TEXTURE_2D, (!shadow).then_some(self.shadow));
                g.active_texture(gl::TEXTURE0);
                let mut visible = Vec::new();
                let eye = raster::vec(v.eye);
                let f = (raster::vec(v.target) - eye).normalized_or_up();
                let right = f.cross(raster::vec([0., 1., 0.])).normalized_or_up();
                let up = right.cross(f);
                let sy = (v.fov.to_radians() * 0.5).tan();
                let sx = sy * w as f32 / h as f32;
                for b in &self.batches {
                    if shadow && !b.casts {
                        continue;
                    }
                    let mut count = b.instances.len();
                    if b.radius > 0. {
                        visible.clear();
                        for instance in &b.instances {
                            let [x, y, z, _, _, a, bh, c, ..] = *instance;
                            let d = raster::vec([x, y, z]) - eye;
                            let r = b.radius * a.abs().max(bh.abs()).max(c.abs());
                            if b.tree && matches!(b.kind, 10 | 11) {
                                // Shadow LOD stays anchored while the camera moves.
                                let dist = if shadow {
                                    raster::vec([x, y, z]).distance(raster::vec(self.anchor))
                                } else {
                                    d.length()
                                };
                                if (b.kind == 10) != (dist < if shadow { 85. } else { 150. }) {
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
                    g.uniform_3_f32_slice(base.as_ref(), &b.base);
                    if let Some((t, u, v)) = b.map {
                        g.bind_texture(gl::TEXTURE_2D, Some(t));
                        g.uniform_2_f32(tile.as_ref(), u, v);
                    } else {
                        g.uniform_2_f32(tile.as_ref(), 0., 0.)
                    }
                    g.bind_vertex_array(Some(b.vao));
                    g.draw_elements_instanced(
                        gl::TRIANGLES,
                        b.count,
                        gl::UNSIGNED_INT,
                        0,
                        count as i32,
                    );
                }
                if shadow {
                    self.last_sun = Some(v.sun)
                } else {
                    self.last_camera = Some(pose)
                }
            }
            g.bind_framebuffer(gl::FRAMEBUFFER, output);
            g.viewport(x, y, w, h);
            g.enable(gl::SCISSOR_TEST);
            g.disable(gl::DEPTH_TEST);
            if result.is_ok() {
                let p = self.finish;
                g.use_program(Some(p));
                camera(g, p, v, w, h);
                g.uniform_1_f32(
                    g.get_uniform_location(p, "exposure").as_ref(),
                    v.exposure.exp2(),
                );
                g.uniform_1_i32(g.get_uniform_location(p, "depthMap").as_ref(), 1);
                g.active_texture(gl::TEXTURE0);
                g.bind_texture(gl::TEXTURE_2D, Some(self.color));
                g.active_texture(gl::TEXTURE1);
                g.bind_texture(gl::TEXTURE_2D, Some(self.depth));
                g.bind_vertex_array(Some(self.quad));
                g.draw_arrays(gl::TRIANGLES, 0, 3);
                g.bind_texture(gl::TEXTURE_2D, None);
            }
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
    let r = f.cross(raster::vec([0., 1., 0.])).normalized_or_up();
    let t = (v.fov.to_radians() * 0.5).tan();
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

#[cfg(all(test, target_os = "linux"))]
mod tests;
