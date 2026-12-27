//! Volumetric precipitation and a low-resolution optical scatter pass.
//! Both read scene depth and never change simulation time.
use super::*;
pub(super) struct Weather {
    bloom: Program,
    particles: Program,
    map: Texture,
    fbo: gl::NativeFramebuffer,
    size: [i32; 2],
}

impl Weather {
    pub fn new(g: &Gl) -> std::result::Result<Self, String> {
        let vs = include_str!("../precipitation.vert").replace(
            "#include <environment>",
            include_str!("../environment.glsl"),
        );
        unsafe {
            Ok(Self {
                bloom: program(
                    g,
                    include_str!("../screen.vert"),
                    include_str!("../bloom.frag"),
                )?,
                particles: program(g, &vs, include_str!("../precipitation.frag"))?,
                map: g.create_texture()?,
                fbo: g.create_framebuffer()?,
                size: [0; 2],
            })
        }
    }

    pub fn destroy(self, g: &Gl) {
        unsafe {
            g.delete_program(self.bloom);
            g.delete_program(self.particles);
            g.delete_texture(self.map);
            g.delete_framebuffer(self.fbo);
        }
    }
}

impl Renderer {
    /// A small part of each bright lamp's energy scatters across the lens.
    /// Keep this mip chain separate from the surface buffer. Averaging its
    /// encoded RGB would turn small intense lights into extremely dim ones.
    pub(super) fn extract_lights(&mut self, g: &Gl, v: View) -> std::result::Result<(), String> {
        if raster::vec(v.sun).normalized_or_up().y >= 0.03 {
            return Ok(());
        }
        let size = self.size.map(|n| (n + 1) / 2);
        let [w, h] = size;
        let effect = &mut self.weather;
        unsafe {
            g.active_texture(gl::TEXTURE5);
            g.bind_texture(gl::TEXTURE_2D, Some(effect.map));
            g.bind_framebuffer(gl::FRAMEBUFFER, Some(effect.fbo));
            if effect.size != size {
                allocate(g, effect.map, w, h, false);
                g.tex_parameter_i32(
                    gl::TEXTURE_2D,
                    gl::TEXTURE_MIN_FILTER,
                    gl::LINEAR_MIPMAP_LINEAR as i32,
                );
                g.tex_parameter_i32(gl::TEXTURE_2D, gl::TEXTURE_MAG_FILTER, gl::LINEAR as i32);
                g.framebuffer_texture_2d(
                    gl::FRAMEBUFFER,
                    gl::COLOR_ATTACHMENT0,
                    gl::TEXTURE_2D,
                    Some(effect.map),
                    0,
                );
                if g.check_framebuffer_status(gl::FRAMEBUFFER) != gl::FRAMEBUFFER_COMPLETE {
                    return Err("incomplete lamp scatter framebuffer".into());
                }
                effect.size = size;
            }
            g.viewport(0, 0, w, h);
            g.disable(gl::DEPTH_TEST);
            g.use_program(Some(effect.bloom));
            let loc = |s| g.get_uniform_location(effect.bloom, s);
            g.uniform_1_f32(loc("extinction").as_ref(), v.environment.extinction());
            g.uniform_1_i32(loc("depthMap").as_ref(), 1);
            g.active_texture(gl::TEXTURE0);
            g.bind_texture(gl::TEXTURE_2D, Some(self.color));
            g.active_texture(gl::TEXTURE1);
            g.bind_texture(gl::TEXTURE_2D, Some(self.depth));
            g.bind_vertex_array(Some(self.quad));
            g.draw_arrays(gl::TRIANGLES, 0, 3);
            g.active_texture(gl::TEXTURE5);
            g.generate_mipmap(gl::TEXTURE_2D);
            g.active_texture(gl::TEXTURE0);
        }
        Ok(())
    }

    /// Draw instanced camera-facing particle trails. The active framebuffer
    /// is still in undistorted coordinates, so the lens applies to all layers.
    pub(super) fn precipitation(&mut self, g: &Gl, v: View) {
        let e = v.environment;
        if e.rain <= 0. && e.snow <= 0. {
            return;
        }
        let [w, h] = self.size;
        let p = self.weather.particles;
        let loc = |s| unsafe { g.get_uniform_location(p, s) };
        unsafe {
            g.use_program(Some(p));
            g.enable(gl::BLEND);
            g.blend_func_separate(
                gl::SRC_ALPHA,
                gl::ONE_MINUS_SRC_ALPHA,
                gl::ONE,
                gl::ONE_MINUS_SRC_ALPHA,
            );
            camera(g, p, v, self.output_size[0], self.output_size[1]);
            lights::atmosphere(g, p, e, self.weather_time as f32);
            self.skyline.bind(g, p);
            self.lights
                .bind(g, p, v, self.anchor, self.motion.as_ref(), false);
            g.uniform_2_f32(loc("resolution").as_ref(), w as f32, h as f32);
            g.uniform_3_f32_slice(loc("anchor").as_ref(), &self.anchor);
            g.uniform_1_i32(loc("depthMap").as_ref(), 1);
            for (snow, rate) in [e.rain, e.snow].into_iter().enumerate() {
                if rate <= 0. {
                    continue;
                }
                let amount = if snow == 0 { 87_000. } else { 41_000. };
                g.uniform_1_i32(loc("snow").as_ref(), snow as i32);
                g.draw_arrays_instanced(gl::TRIANGLE_STRIP, 0, 4, (rate * amount).round() as i32);
            }
            g.blend_func(gl::ONE, gl::ONE_MINUS_SRC_ALPHA);
            g.disable(gl::BLEND);
            g.active_texture(gl::TEXTURE1);
        }
    }
}
