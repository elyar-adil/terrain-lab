//! Coarse skyline and terrain beyond the fully modelled district.
use super::{Result, View};
use city_scene::{
    math::{Vec2, Vec3},
    mesh::{MeshBuilder, SceneGeometry},
};
use std::{collections::HashSet, fs, path::Path};
use terrain_core::SimulationConfig;
use urban::{BuildingFacade, ModernBuilding, ModernCity};

// Keep the actual floor count and cladding family on every face of a distant
// building. The blue channel encodes the relative glazed width for the GPU.
fn elevation(b: &ModernBuilding) -> (f32, [f32; 3]) {
    use BuildingFacade::*;
    let (bay, warmth, glazing) = match b.facade {
        CurtainWall => (2.8, 0.12, 0.96),
        ConcreteGlass => (3.6, 0.22, 0.79),
        StoneCivic => (3.8, 0.61, 0.46),
        BrickResidential => (3.2, 0.95, 0.48),
        PlasterResidential => (3.3, 0.69, 0.54),
        MetalIndustrial => (5.4, 0.06, 0.26),
    };
    // The parcel keeps neighbouring towers related. Local identity breaks
    // up the rhythms of blinds without varying paint at each corner.
    (bay, [warmth, (b.parcel_id % 251) as f32 / 251., glazing])
}

pub fn surround(
    city: &ModernCity,
    local: &ModernCity,
    dir: &Path,
    view: &View,
    geo: &mut SceneGeometry,
) -> Result<()> {
    let [x, _, z] = view.target;
    let mut mesh = MeshBuilder::new();
    let near: HashSet<_> = local.buildings.iter().map(|b| b.id).collect();
    for b in &city.buildings {
        if near.contains(&b.id) || b.footprint.len() < 3 {
            continue;
        }
        let ring: Vec<_> = b
            .footprint
            .iter()
            .map(|p| {
                let [u, v] = city.frame.to_local(*p);
                Vec2::new(u, v)
            })
            .collect();
        if ring[0].distance(Vec2::new(x, z)) > 1800. {
            continue;
        }
        let (module, finish) = elevation(b);
        for i in 0..ring.len() {
            let (a, end) = (ring[i], ring[(i + 1) % ring.len()]);
            let w = a.distance(end);
            let height = b.height_metres;
            // Never wrap a partial opening round a corner or through a roof.
            if w < 2.5 || height < 2.8 {
                mesh.wall("wall.render", a, end, -2., height, None);
                continue;
            }
            let bays = (w / module).round().max(1.);
            let floors = (b.floors as f32).clamp(1., (height / 2.4).floor().max(1.));
            let bottom = -2. * floors / height;
            mesh.quad_uv(
                "skyline",
                Vec3::from_plan(a, -2.),
                Vec3::from_plan(end, -2.),
                Vec3::from_plan(end, height),
                Vec3::from_plan(a, height),
                [(0., bottom), (bays, bottom), (bays, floors), (0., floors)],
                Some(finish),
            );
        }
        mesh.ground_uv("roof", &ring, b.height_metres, None);
    }
    // A standalone plan can also be rendered without its world files.
    if dir.join("height.f32").is_file() {
        let cfg: SimulationConfig = serde_json::from_slice(&fs::read(dir.join("config.json"))?)?;
        let n = cfg.grid_size;
        let heights = fs::read(dir.join("height.f32"))?;
        if !(2..=4096).contains(&n)
            || heights.len() != 4 * n * n
            || !(1.0..=1000.0).contains(&cfg.world_size_km)
        {
            return Err("invalid terrain extent".into());
        }
        let rgb = image::open(dir.join("terrain.png"))?.into_rgb8();
        let step = cfg.world_size_km / (n - 1) as f32;
        let h = |i: usize, j: usize| {
            let k = 4 * (j * n + i);
            f32::from_le_bytes(heights[k..k + 4].try_into().unwrap())
        };
        let origin = city.frame.to_world(x, z);
        let ix = ((origin.x_km / step).round() as usize).min(n - 1);
        let iz = ((origin.y_km / step).round() as usize).min(n - 1);
        let base = h(ix, iz);
        let point = |i: usize, j: usize| {
            let [u, v] = city.frame.to_local(urban::Point {
                x_km: i as f32 * step,
                y_km: j as f32 * step,
            });
            // Preserve a common street datum through the neighbourhood.
            let weight = (((u - x).hypot(v - z) - view.radius - 1500. * step) / 900.).clamp(0., 1.);
            Vec3::new(u, -0.35 + (h(i, j) - base) * weight, v)
        };
        let range = (12. / step).ceil().min(240.) as usize;
        for j in iz.saturating_sub(range)..(iz + range).min(n - 1) {
            for i in ix.saturating_sub(range)..(ix + range).min(n - 1) {
                let px = rgb.get_pixel(
                    (i * rgb.width() as usize / n) as u32,
                    (j * rgb.height() as usize / n) as u32,
                );
                mesh.quad(
                    "hinterland",
                    point(i, j),
                    point(i, j + 1),
                    point(i + 1, j + 1),
                    point(i + 1, j),
                    Some(px.0.map(|c| c as f32 / 255.)),
                );
            }
        }
    } else {
        let p = |a: f32, b: f32| Vec3::new(x + a, -0.35, z + b);
        mesh.quad(
            "hinterland",
            p(-3000., -3000.),
            p(-3000., 3000.),
            p(3000., 3000.),
            p(3000., -3000.),
            Some([0.38, 0.41, 0.27]),
        );
    }
    geo.meshes.extend(mesh.build().meshes);
    Ok(())
}
