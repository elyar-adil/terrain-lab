//! Spatial light lists shared by the software and GL renderers. Only lamps
//! whose footprint intersects a 16 m square can shade surfaces in the square.
use city_scene::{math::Vec3, mesh::SceneGeometry};

pub(crate) const GRID: usize = 80;
pub(crate) const SLOTS: usize = 24;
pub(crate) const CELL: f32 = 16.;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Lamp {
    pub position: Vec3,
    pub radius: f32,
    pub optic: Optic,
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum Optic {
    Road,
    Globe,
    Spot(Vec3),
}

impl Lamp {
    pub fn collect(geometry: &SceneGeometry) -> Vec<Self> {
        let mut lamps = Vec::new();
        for mesh in &geometry.meshes {
            let globe = mesh.material == "furniture/lamp.globe";
            let spot = mesh.material == "garden.spot";
            if !spot
                && !globe
                && !matches!(
                    mesh.material.as_str(),
                    "furniture/lamp" | "furniture/lamp.double" | "bridge.steel"
                )
            {
                continue;
            }
            // A cast fitting has two adjacent downward-facing optical panels.
            // Read their actual positions, including elevated, baked fixtures.
            let mut centres: Vec<(Vec3, Optic)> = Vec::new();
            if globe {
                if mesh.positions.is_empty() {
                    continue;
                }
                let mut p = Vec3::default();
                for v in mesh.positions.chunks_exact(3) {
                    p = p + Vec3::new(v[0], v[1], v[2]);
                }
                centres.push((p / (mesh.positions.len() / 3) as f32, Optic::Globe));
            } else if let Some(colours) = &mesh.colors {
                let mut count = 0;
                for (i, (p, tint)) in mesh
                    .positions
                    .chunks_exact(3)
                    .zip(colours.chunks_exact(4))
                    .enumerate()
                {
                    if !is_optic(tint) {
                        continue;
                    }
                    let pos = Vec3::new(p[0], p[1], p[2]);
                    if let Some((prev, _)) = centres.last_mut()
                        && prev.distance(pos) < 0.65
                    {
                        count += 1;
                        *prev = prev.lerp(pos, 1. / count as f32);
                    } else {
                        let optic = if spot {
                            let Some(n) = mesh.normals.get(i * 3..i * 3 + 3) else {
                                continue;
                            };
                            Optic::Spot(Vec3::new(n[0], n[1], n[2]).normalized_or_up())
                        } else {
                            Optic::Road
                        };
                        centres.push((pos, optic));
                        count = 1;
                    }
                }
            }
            let radius = if globe {
                15.
            } else if spot {
                13.
            } else {
                30.
            };
            if let Some(key) = &mesh.instance_of {
                let Some(group) = geometry.instances.iter().find(|g| &g.key == key) else {
                    continue;
                };
                for item in &group.instances {
                    let (s, c) = item.rotation_y.sin_cos();
                    for &(p, optic) in &centres {
                        let x = p.x * item.scale_x;
                        let z = p.z * item.scale_z;
                        let position = Vec3::new(
                            item.x + c * x + s * z,
                            item.y + p.y * item.scale_y,
                            item.z + c * z - s * x,
                        );
                        let optic = match optic {
                            Optic::Spot(n) => {
                                let x = n.x / item.scale_x.max(1e-6);
                                let z = n.z / item.scale_z.max(1e-6);
                                Optic::Spot(
                                    Vec3::new(
                                        c * x + s * z,
                                        n.y / item.scale_y.max(1e-6),
                                        c * z - s * x,
                                    )
                                    .normalized_or_up(),
                                )
                            }
                            other => other,
                        };
                        lamps.push(Self {
                            position,
                            radius,
                            optic,
                        });
                    }
                }
            } else {
                lamps.extend(centres.into_iter().map(|(position, optic)| Self {
                    position,
                    radius,
                    optic,
                }));
            }
        }
        lamps
    }
}

// Match the LED tray defined in city_scene::furniture::RoadLamp. The steel
// group of a bridge also contains railings, cables and whole girders.
pub fn is_optic(tint: &[u8]) -> bool {
    tint[0].abs_diff(211) <= 1 && tint[1].abs_diff(219) <= 1 && tint[2].abs_diff(214) <= 1
}

pub(crate) struct Cells {
    pub origin: [f32; 2],
    pub cells: Vec<[u32; SLOTS]>,
}
impl Cells {
    pub fn new(anchor: [f32; 3]) -> Self {
        let side = CELL * GRID as f32 * 0.5;
        Self {
            origin: [anchor[0] - side, anchor[2] - side],
            cells: vec![[0; SLOTS]; GRID * GRID],
        }
    }

    pub fn add(&mut self, p: Vec3, radius: f32, id: u32) {
        let (x, z) = (p.x - self.origin[0], p.z - self.origin[1]);
        let bound = |v: f32| ((v / CELL).floor() as usize).min(GRID);
        let end = |v: f32| ((v / CELL).ceil() as usize).min(GRID);
        for j in bound(z - radius)..end(z + radius) {
            for i in bound(x - radius)..end(x + radius) {
                let a = (x - (i as f32 + 0.5) * CELL).abs() - CELL * 0.5;
                let b = (z - (j as f32 + 0.5) * CELL).abs() - CELL * 0.5;
                if a.max(0.).powi(2) + b.max(0.).powi(2) > radius * radius {
                    continue;
                }
                if let Some(slot) = self.cells[j * GRID + i].iter_mut().find(|s| **s == 0) {
                    *slot = id + 1;
                }
            }
        }
    }

    #[cfg(feature = "gui")]
    pub fn in_range(&self, p: Vec3, r: f32) -> bool {
        let w = GRID as f32 * CELL;
        let (x, z) = (p.x - self.origin[0], p.z - self.origin[1]);
        x >= -r && z >= -r && x < w + r && z < w + r
    }

    pub fn cell(&self, p: Vec3) -> &[u32] {
        let x = (p.x - self.origin[0]) / CELL;
        let z = (p.z - self.origin[1]) / CELL;
        if !(0.0..GRID as f32).contains(&x) || !(0.0..GRID as f32).contains(&z) {
            return &[];
        }
        &self.cells[z as usize * GRID + x as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use city_scene::mesh::Instance;
    #[test]
    fn clipped_lights_cross_grid_edges() {
        let mut cells = Cells::new([0.; 3]);
        cells.add(Vec3::new(-0.1, 9., -0.1), 32., 12);
        for x in [-32., 0., 31.5] {
            assert_eq!(cells.cell(Vec3::new(x, 0., -0.1))[0], 13);
        }
        assert!(cells.cell(Vec3::new(-801., 0., 1.)).is_empty());
        assert_eq!(cells.cell(Vec3::new(-200., 0., -0.1))[0], 0);
    }
    #[test]
    fn bind_both_arms_of_a_median_lamp_to_the_pole_transform() {
        use city_scene::mesh::{InstanceGroup, MeshGroup};
        let m = MeshGroup {
            material: "furniture/lamp.double".into(),
            positions: vec![0., 12., -2.8, 0., 12., 2.8],
            colors: Some(vec![211, 219, 214, 255, 211, 219, 214, 255]),
            instance_of: Some("pole".into()),
            normals: vec![],
            uvs: None,
            indices: vec![],
            cast_shadow: true,
            receive_shadow: true,
            alpha_cutout: false,
            dynamic: false,
        };
        let g = SceneGeometry {
            meshes: vec![m],
            instances: vec![InstanceGroup {
                key: "pole".into(),
                instances: vec![Instance::new(
                    3.,
                    4.,
                    5.,
                    std::f32::consts::FRAC_PI_2,
                    1.,
                    [1.; 3],
                )],
            }],
        };
        let lamps = Lamp::collect(&g);
        assert_eq!(lamps.len(), 2);
        assert!(lamps[0].position.distance(Vec3::new(0.2, 16., 5.)) < 0.001);
        assert!(lamps[1].position.distance(Vec3::new(5.8, 16., 5.)) < 0.001);
    }
}
