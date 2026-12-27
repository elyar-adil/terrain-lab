//! A compact world-space light grid. Each cell contains indices into the
//! same RGBA32F texture as the light records. No per-light draw calls.
use super::*;
use crate::environment::{
    Environment, Season,
    lights::{CELL, Cells, GRID, Lamp, Optic, SLOTS},
};
use city_scene::{
    car::{CAR_VARIANTS, light_dimensions},
    math::Vec3,
};

const WIDTH: usize = GRID * SLOTS / 4;
const LIST_LEN: usize = WIDTH * GRID;

pub(super) fn atmosphere(g: &Gl, p: Program, e: Environment, seconds: f32) {
    let season = match e.season {
        Season::Spring => 0,
        Season::Summer => 1,
        Season::Autumn => 2,
        Season::Winter => 3,
    };
    unsafe {
        let loc = |name| g.get_uniform_location(p, name);
        g.uniform_1_i32(loc("season").as_ref(), season);
        g.uniform_1_f32(loc("extinction").as_ref(), e.extinction());
        g.uniform_1_f32(loc("cloudCover").as_ref(), e.clouds());
        g.uniform_1_f32(loc("film").as_ref(), e.film());
        g.uniform_1_f32(loc("snowCover").as_ref(), e.snow_cover);
        g.uniform_2_f32(loc("precipitation").as_ref(), e.rain, e.snow);
        g.uniform_1_f32(loc("weatherTime").as_ref(), seconds);
    }
}

pub(super) struct Lights {
    pub texture: Texture,
    cells: Cells,
    poles: Vec<Lamp>,
    data: Vec<[f32; 4]>,
    headlights: [[f32; 3]; CAR_VARIANTS],
    dirty: bool,
    rows: usize,
}

impl Lights {
    pub fn invalidate(&mut self) {
        self.dirty = true;
    }

    pub fn new(g: &Gl) -> std::result::Result<Self, String> {
        let texture = unsafe { g.create_texture()? };
        Ok(Self {
            texture,
            cells: Cells::new([0.; 3]),
            poles: vec![],
            data: vec![],
            headlights: [[0.; 3]; CAR_VARIANTS],
            dirty: true,
            rows: 0,
        })
    }

    pub fn gather(&mut self, scene: &NativeScene, anchor: [f32; 3]) {
        self.cells = Cells::new(anchor);
        self.poles = Lamp::collect(&scene.geometry);
        self.headlights = std::array::from_fn(|index| light_dimensions(scene.seed as u64, index));
        self.dirty = true;
    }

    fn pack(&mut self, motion: Option<&Motion>, anchor: [f32; 3], radius: f32) {
        self.cells.cells.fill([0; SLOTS]);
        self.data.clear();
        self.data.resize(LIST_LEN, [0.; 4]);
        for lamp in &self.poles {
            let p = lamp.position;
            let id = (self.data.len() - LIST_LEN) / 2;
            self.cells.add(p, lamp.radius, id as u32);
            self.data.push([p.x, p.y, p.z, lamp.radius]);
            self.data.push(match lamp.optic {
                Optic::Globe => [0., 0., 1., 0.],
                Optic::Road => [0.; 4],
                Optic::Spot(n) => [n.x, n.y, n.z, 1.],
            });
        }
        if let Some(motion) = motion {
            for (i, pose) in motion.visible.iter().enumerate() {
                if (pose.x - anchor[0]).abs().max((pose.z - anchor[2]).abs()) > radius + 8. {
                    continue;
                }
                let variant = motion.sim.identity(i).variant;
                let [x, y, half] = self.headlights[variant];
                let (s, c) = pose.heading.sin_cos();
                let (sin, cos) = pose.pitch.sin_cos();
                let offset = cos * x - sin * y;
                let p = Vec3::new(
                    pose.x + offset * c,
                    pose.y + sin * x + cos * y,
                    pose.z - offset * s,
                );
                if !self.cells.in_range(p, 42.) {
                    continue;
                }
                let id = (self.data.len() - LIST_LEN) / 2;
                // 36 m beams are narrow at the vehicle. A bounding disc around
                // the middle avoids inserting them in dozens of rear cells.
                self.cells
                    .add(p + Vec3::new(c, 0., -s) * 17., 22., id as u32);
                self.data.push([p.x, p.y, p.z, -36.]);
                self.data.push([c, -s, half, pose.pitch.tan()]);
            }
        }
        for (pixel, ids) in self.data[..LIST_LEN]
            .iter_mut()
            .zip(self.cells.cells.as_flattened().chunks_exact(4))
        {
            *pixel = std::array::from_fn(|i| ids[i] as f32);
        }
        self.data
            .resize(self.data.len().div_ceil(WIDTH) * WIDTH, [0.; 4]);
    }

    pub fn bind(
        &mut self,
        g: &Gl,
        p: Program,
        v: View,
        anchor: [f32; 3],
        motion: Option<&Motion>,
        animate: bool,
    ) {
        let env = v.environment;
        let enabled = raster::vec(v.sun).normalized_or_up().y < 0.03
            || env.rain.max(env.snow) > 0.08
            || env.extinction() > 0.0025;
        self.dirty |= animate;
        unsafe {
            let loc = |name| g.get_uniform_location(p, name);
            g.uniform_1_i32(loc("lightGrid").as_ref(), 4);
            if !enabled {
                return;
            }
            g.uniform_4_f32(
                loc("lightBounds").as_ref(),
                self.cells.origin[0],
                self.cells.origin[1],
                1. / CELL,
                GRID as f32,
            );
            g.active_texture(gl::TEXTURE4);
            g.bind_texture(gl::TEXTURE_2D, Some(self.texture));
            if self.dirty {
                self.pack(motion, anchor, v.radius);
                let rows = self.data.len() / WIDTH;
                if rows > self.rows {
                    self.rows = rows + 4;
                    g.tex_image_2d(
                        gl::TEXTURE_2D,
                        0,
                        gl::RGBA32F as i32,
                        WIDTH as i32,
                        self.rows as i32,
                        0,
                        gl::RGBA,
                        gl::FLOAT,
                        gl::PixelUnpackData::Slice(None),
                    );
                    for param in [gl::TEXTURE_MIN_FILTER, gl::TEXTURE_MAG_FILTER] {
                        g.tex_parameter_i32(gl::TEXTURE_2D, param, gl::NEAREST as i32);
                    }
                }
                g.tex_sub_image_2d(
                    gl::TEXTURE_2D,
                    0,
                    0,
                    0,
                    WIDTH as i32,
                    rows as i32,
                    gl::RGBA,
                    gl::FLOAT,
                    gl::PixelUnpackData::Slice(Some(bytemuck::cast_slice(&self.data))),
                );
                self.dirty = false;
            }
            g.active_texture(gl::TEXTURE0);
        }
    }
}
