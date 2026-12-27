//! An orthographic pass captures off-screen occluders at district upload.
//! RGB is the roof or canopy colour. Signed alpha stores height in metres,
//! with negative heights reserved for trees, which do not extend to grade.
use super::*;

const RESOLUTION: i32 = 1536;

pub(super) struct Map {
    program: Program,
    texture: Texture,
    framebuffer: gl::NativeFramebuffer,
    depth: gl::NativeRenderbuffer,
    scale: f32,
}

impl Map {
    pub(super) fn new(g: &Gl) -> std::result::Result<Self, String> {
        let program = program(
            g,
            include_str!("../skyline.vert"),
            include_str!("../skyline.frag"),
        )?;
        unsafe {
            let texture = g.create_texture()?;
            g.bind_texture(gl::TEXTURE_2D, Some(texture));
            g.tex_image_2d(
                gl::TEXTURE_2D,
                0,
                gl::RGBA16F as i32,
                RESOLUTION,
                RESOLUTION,
                0,
                gl::RGBA,
                gl::FLOAT,
                gl::PixelUnpackData::Slice(None),
            );
            for param in [gl::TEXTURE_MIN_FILTER, gl::TEXTURE_MAG_FILTER] {
                g.tex_parameter_i32(gl::TEXTURE_2D, param, gl::NEAREST as i32);
            }
            let depth = g.create_renderbuffer()?;
            g.bind_renderbuffer(gl::RENDERBUFFER, Some(depth));
            g.renderbuffer_storage(
                gl::RENDERBUFFER,
                gl::DEPTH_COMPONENT24,
                RESOLUTION,
                RESOLUTION,
            );
            g.bind_renderbuffer(gl::RENDERBUFFER, None);
            Ok(Self {
                program,
                texture,
                framebuffer: g.create_framebuffer()?,
                depth,
                scale: 1.,
            })
        }
    }

    pub(super) fn bake(
        &mut self,
        g: &Gl,
        batches: &[Batch],
        anchor: [f32; 3],
        radius: f32,
        season: environment::Season,
        output: Option<gl::NativeFramebuffer>,
    ) -> std::result::Result<(), String> {
        self.scale = 0.5 / (radius + 180.);
        unsafe {
            g.bind_framebuffer(gl::FRAMEBUFFER, Some(self.framebuffer));
            g.framebuffer_texture_2d(
                gl::FRAMEBUFFER,
                gl::COLOR_ATTACHMENT0,
                gl::TEXTURE_2D,
                Some(self.texture),
                0,
            );
            g.framebuffer_renderbuffer(
                gl::FRAMEBUFFER,
                gl::DEPTH_ATTACHMENT,
                gl::RENDERBUFFER,
                Some(self.depth),
            );
            if g.check_framebuffer_status(gl::FRAMEBUFFER) != gl::FRAMEBUFFER_COMPLETE {
                g.bind_framebuffer(gl::FRAMEBUFFER, output);
                return Err("incomplete district reflection map".into());
            }
            g.viewport(0, 0, RESOLUTION, RESOLUTION);
            g.clear_color(0., 0., 0., 0.);
            g.clear(gl::COLOR_BUFFER_BIT | gl::DEPTH_BUFFER_BIT);
            g.use_program(Some(self.program));
            let loc = |name| g.get_uniform_location(self.program, name);
            g.uniform_3_f32(loc("district").as_ref(), anchor[0], anchor[2], self.scale);
            let tree = loc("canopy");
            for b in batches.iter().filter(|b| matches!(b.kind, 4 | 11)) {
                if b.deciduous && season == environment::Season::Winter {
                    continue;
                }
                // A season change can follow several culled street passes.
                // Restore the complete instance buffer for the roof map.
                if b.radius > 0. {
                    g.bind_buffer(gl::ARRAY_BUFFER, Some(b.buffers[1]));
                    g.buffer_data_u8_slice(
                        gl::ARRAY_BUFFER,
                        bytemuck::cast_slice(&b.instances),
                        gl::STREAM_DRAW,
                    );
                }
                g.uniform_1_i32(tree.as_ref(), i32::from(b.tree));
                g.bind_vertex_array(Some(b.vao));
                g.draw_elements_instanced(
                    gl::TRIANGLES,
                    b.count,
                    gl::UNSIGNED_INT,
                    0,
                    b.instances.len() as i32,
                );
            }
            g.bind_framebuffer(gl::FRAMEBUFFER, output);
        }
        Ok(())
    }

    pub(super) fn bind(&self, g: &Gl, p: Program) {
        unsafe {
            g.active_texture(gl::TEXTURE2);
            g.bind_texture(gl::TEXTURE_2D, Some(self.texture));
            g.uniform_1_i32(g.get_uniform_location(p, "districtMap").as_ref(), 2);
            g.uniform_1_f32(
                g.get_uniform_location(p, "districtScale").as_ref(),
                self.scale,
            );
            g.active_texture(gl::TEXTURE0);
        }
    }

    pub(super) fn destroy(self, g: &Gl) {
        unsafe {
            g.delete_texture(self.texture);
            g.delete_renderbuffer(self.depth);
            g.delete_framebuffer(self.framebuffer);
            g.delete_program(self.program);
        }
    }
}
