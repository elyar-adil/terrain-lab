//! The city scene: everything a renderer needs, assembled and serialised.
//!
//! This is the boundary the rest of the project is built around.  `urban`
//! decides *what* a city is; this module turns that plan into finished vertex
//! buffers, instanced prototype lists, baked textures, signal states and a
//! traffic fleet, and hands the renderer nothing it has to derive.
//!
//! # Why the payload is shaped the way it is
//!
//! Buffers are **base64 `f32`**, matching the heightfield and mask encoding the
//! project already uses.  JSON arrays of floats cost roughly 1.5x the bytes and
//! several times the parse time, and a city is tens of megabytes of vertex
//! data — the difference between a payload that streams and one that does not.
//!
//! Instanced geometry is stored **once** and referenced by key.  Ten tree
//! prototypes carry every tree in every city, so a leaf-detailed avenue costs
//! two draw calls rather than one per tree.  This is the single biggest reason
//! the previous port could not afford leaf-level foliage: it built every tree
//! individually and then capped the whole world at 1 200 of them.

use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde::Serialize;

use urban::ModernCity;

use crate::buildings;
use crate::furniture::{self, FurnitureOutput};
use crate::math::Rng;
use crate::mesh::{MeshBuilder, SceneGeometry};
use crate::network::{self, Network};
use crate::spec::JunctionSpec;
use crate::street::{self, SignalRig, StreetOutput};
use crate::textures::BakedTexture;
use crate::traffic::{self, TrafficState};
use crate::trees::{self, TreePrototype};

/// Knobs that trade payload size against fidelity.
///
/// The defaults are chosen so a 1.8 km city with a few thousand buildings lands
/// in the low tens of megabytes — the same order as the rest of the generation
/// payload — while still being leaf-detailed and fully traffic-simulated.
#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SceneBudget {
    /// Hard cap on buildings.  Beyond this the extras are dropped, not the
    /// shells, so a skyline never develops a hole where the detail stopped.
    pub max_buildings: usize,
    /// Per-city tree budget.
    pub max_trees: usize,
    /// Facade texture bake resolution.
    pub facade_texture_size: usize,
    /// Ground texture bake resolution.
    pub ground_texture_size: usize,
    /// Bake the standard texture set into the scene. A streamed tile leaves it
    /// out: the set is the same for every tile of a city (about 50 MB of pixels),
    /// so the host asks for it once (`standard_textures`) and reuses it.
    #[serde(skip)]
    pub standard_textures: bool,
    /// Vehicle count.
    pub vehicles: usize,
    /// Rooftop plant, balconies and signage are only worth generating for
    /// buildings at least this large; below it they are sub-pixel.
    pub detail_min_footprint_m2: f32,
}

impl Default for SceneBudget {
    fn default() -> Self {
        Self {
            max_buildings: 4000,
            max_trees: trees::TREE_BUDGET,
            facade_texture_size: 256,
            ground_texture_size: 256,
            standard_textures: true,
            // A Chinese arterial at midday carries wall-to-wall traffic in the
            // reference photographs; a fleet that renders as forty scattered
            // cars reads as an empty city. Poses cost ten floats each, so the
            // budget is bounded by the simulation, not the payload.
            vehicles: 160,
            detail_min_footprint_m2: 180.0,
        }
    }
}

/// One mesh group's buffers, base64 encoded.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EncodedMesh {
    pub material: String,
    pub positions: String,
    pub normals: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub colors: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uvs: Option<String>,
    pub indices: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instance_of: Option<String>,
    pub vertex_count: usize,
    pub triangle_count: usize,
    pub cast_shadow: bool,
    pub receive_shadow: bool,
    pub alpha_cutout: bool,
    pub dynamic: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EncodedInstances {
    pub key: String,
    pub count: usize,
    /// Ten floats per instance: `x, y, z, rotationY, scaleX, scaleY, scaleZ,
    /// tintR, tintG, tintB`.
    pub data: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EncodedTexture {
    pub name: String,
    pub width: usize,
    pub height: usize,
    pub tile_width_m: f32,
    pub tile_height_m: f32,
    pub has_normal_source: bool,
    /// `u8` RGBA.
    pub data: String,
}

/// Everything a renderer needs for one city.  All coordinates are **city-local
/// metres** relative to `origin`, so the renderer only has to add a single
/// offset and a terrain height.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CityScene {
    pub version: u32,
    pub seed: u32,
    /// World kilometre point the local frame's origin sits at.
    pub origin: [f32; 2],
    pub rotation_radians: f32,
    /// Local extent, metres, so the renderer can frame the city without reading
    /// every vertex.
    pub extent_m: [f32; 4],
    pub meshes: Vec<EncodedMesh>,
    pub instances: Vec<EncodedInstances>,
    pub textures: Vec<EncodedTexture>,
    pub signals: Vec<SignalRig>,
    pub traffic: TrafficState,
    pub network: network::export::NetworkRecord,
    pub stats: SceneStats,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SceneStats {
    pub buildings: usize,
    pub trees: usize,
    pub tree_instances: usize,
    pub tufts: usize,
    pub parked_cars: usize,
    pub vehicles: usize,
    pub roads: usize,
    pub lanes: usize,
    pub connectors: usize,
    pub junctions: usize,
    pub signals: usize,
    pub bollards: usize,
    pub lamps: usize,
    pub poles: usize,
    pub railings: usize,
    pub signs: usize,
    pub shelters: usize,
    pub shrubs: usize,
    pub wire_spans: usize,
    pub rail_sleepers: usize,
    pub rail_masts: usize,
    pub rail_piers: usize,
    pub rail_level_crossings: usize,
    pub rail_overpasses: usize,
    pub rail_stations: usize,
    pub rail_train_cars: usize,
    pub draw_calls: usize,
    pub vertices: usize,
    pub triangles: usize,
    /// Engineering problems found while deriving.  Reported, never hidden.
    pub warnings: Vec<String>,
    pub tree_roles: Vec<(String, usize)>,
    /// Placement audit before the viewport clips the district.
    pub survey: crate::trees::SurveyPlacementStats,
}

fn encode_f32(values: &[f32]) -> String {
    let mut bytes = Vec::with_capacity(values.len() * 4);
    for value in values {
        bytes.extend_from_slice(&value.to_le_bytes());
    }
    STANDARD.encode(bytes)
}

fn encode_u32(values: &[u32]) -> String {
    let mut bytes = Vec::with_capacity(values.len() * 4);
    for value in values {
        bytes.extend_from_slice(&value.to_le_bytes());
    }
    STANDARD.encode(bytes)
}

fn encode_bytes(values: &[u8]) -> String {
    STANDARD.encode(values)
}

fn encode_geometry(geometry: SceneGeometry) -> (Vec<EncodedMesh>, Vec<EncodedInstances>) {
    let mut meshes: Vec<EncodedMesh> = Vec::with_capacity(geometry.meshes.len());
    let mut instances: Vec<EncodedInstances> = Vec::with_capacity(geometry.instances.len());
    for group in geometry.meshes {
        let vertex_count = group.positions.len() / 3;
        meshes.push(EncodedMesh {
            material: group.material,
            positions: encode_f32(&group.positions),
            normals: encode_f32(&group.normals),
            colors: group.colors.as_deref().map(encode_bytes),
            uvs: group.uvs.as_deref().map(encode_f32),
            indices: encode_u32(&group.indices),
            instance_of: group.instance_of.clone(),
            vertex_count,
            triangle_count: group.indices.len() / 3,
            cast_shadow: group.cast_shadow,
            receive_shadow: group.receive_shadow,
            alpha_cutout: group.alpha_cutout,
            dynamic: group.dynamic,
        });
    }
    for list in geometry.instances {
        let mut data = Vec::with_capacity(list.instances.len() * 10);
        for instance in &list.instances {
            data.extend_from_slice(&[
                instance.x,
                instance.y,
                instance.z,
                instance.rotation_y,
                instance.scale_x,
                instance.scale_y,
                instance.scale_z,
                instance.tint_r,
                instance.tint_g,
                instance.tint_b,
            ]);
        }
        instances.push(EncodedInstances {
            key: list.key,
            count: list.instances.len(),
            data: encode_f32(&data),
        });
    }
    (meshes, instances)
}

/// The texture set every scene of a city shares, baked for its climate.
pub fn standard_textures(climate: &urban::SiteClimate, budget: &SceneBudget) -> Vec<BakedTexture> {
    crate::bake::standard_set_in(
        budget.facade_texture_size,
        budget.ground_texture_size,
        climate,
    )
}

fn encode_textures(textures: &[BakedTexture]) -> Vec<EncodedTexture> {
    textures
        .iter()
        .map(|texture| EncodedTexture {
            name: texture.name.clone(),
            width: texture.width,
            height: texture.height,
            tile_width_m: texture.tile_width_m,
            tile_height_m: texture.tile_height_m,
            has_normal_source: texture.has_normal_source,
            data: encode_bytes(&texture.rgba),
        })
        .collect()
}

fn extent_of(network: &Network) -> [f32; 4] {
    let mut extent = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
    for junction in &network.junctions {
        extent[0] = extent[0].min(junction.centre.x);
        extent[1] = extent[1].min(junction.centre.y);
        extent[2] = extent[2].max(junction.centre.x);
        extent[3] = extent[3].max(junction.centre.y);
    }
    if extent[0] > extent[2] {
        return [0.0, 0.0, 0.0, 0.0];
    }
    extent
}

/// Derive a whole city scene.
pub fn build_city_scene(city: &ModernCity, budget: SceneBudget) -> CityScene {
    build_scene(derive_city(city), city, None, budget, None)
}

/// A city's street network, derived once for the whole town: what every one
/// of its tiles is cut from (`build_city_scene_tile`).
pub fn derive_city(city: &ModernCity) -> Network {
    network::derive(
        &city.nodes,
        &city.sd_roads,
        &city.hd_roads,
        city.frame,
        JunctionSpec::default(),
        city.seed,
    )
}

/// How far round a tile the street layer is drawn before it is cropped: past
/// the reach of any junction's box, corners and crossings, so whatever
/// reaches into the tile is drawn.
pub const TILE_CONTEXT_M: f32 = 120.0;

/// One square tile `[min, max)` of a city (local metres), as the desktop app
/// streams them. Its buildings, plots and water are the tile's share of the
/// plan (`ModernCity::clipped_rect`). Its streets are the part of the whole
/// town's network (`derive_city`, derived once and kept) near the tile, drawn
/// and cropped to the square: two tiles cut from one network meet exactly.
/// Built from the plan's own streets in the tile, an edge junction lost the
/// arms whose middle lay in the next tile; derived from the tile's own
/// neighbourhood, a deck's heights differed on either side of the edge.
pub fn build_city_scene_tile(
    city: &ModernCity,
    network: &Network,
    min: [f32; 2],
    max: [f32; 2],
    budget: SceneBudget,
) -> CityScene {
    let content = city.clipped_rect(min, max);
    build_scene(
        network.near(min, max, TILE_CONTEXT_M),
        &content,
        Some((min, max)),
        budget,
        None,
    )
}

/// Native consumers take ownership of the raw buffers before transport encoding.
pub fn native_geometry(city: &ModernCity, budget: SceneBudget) -> (SceneGeometry, SceneStats) {
    let (raw, stats) = native_scene(city, derive_city(city), budget);
    (raw.geometry, stats)
}

#[derive(Default)]
pub struct NativeScene {
    pub seed: u32,
    /// Reusable starting state for interactive consumers. Geometry holds frame zero.
    pub traffic: Option<std::sync::Arc<traffic::TrafficSim>>,
    pub geometry: SceneGeometry,
    pub elevations: Vec<crate::facades::cn_grammar::Elevation>,
}

/// Build against a network cut from the complete city, so that the
/// elevation of a viaduct node does not depend on camera clipping.
pub fn native_scene(
    city: &ModernCity,
    network: Network,
    budget: SceneBudget,
) -> (NativeScene, SceneStats) {
    native_scene_with_traffic(city, network, budget, None)
}

/// Geometry may be clipped. The fleet must keep the indices, routes and
/// starting transforms of the original city when a new district streams in.
pub fn native_scene_with_traffic(
    city: &ModernCity,
    network: Network,
    mut budget: SceneBudget,
    fleet: Option<std::sync::Arc<traffic::TrafficSim>>,
) -> (NativeScene, SceneStats) {
    let mut raw = NativeScene { traffic: fleet, ..Default::default() };
    budget.standard_textures = false;
    let scene = build_scene(network, city, None, budget, Some(&mut raw));
    (raw, scene.stats)
}

/// The scene of `city`'s plots, buildings and water with the streets of
/// `network`, cropped to `crop` when given.
fn build_scene(
    network: Network,
    city: &ModernCity,
    crop: Option<([f32; 2], [f32; 2])>,
    budget: SceneBudget,
    raw: Option<&mut NativeScene>,
) -> CityScene {
    let mut builder = MeshBuilder::new();
    // The river's water lies below the ground: structures in the channel (bridge
    // piers) are built to this level, so it is set before the streets.
    if city.river.is_some() || !city.tributaries.is_empty() {
        let width = if city.river.is_some() {
            city.river_width_metres
        } else {
            city.tributaries.first().map_or(40.0, |t| t.width_metres)
        };
        builder.water_y = Some(buildings::water_level(&city.river_setting, width));
    }
    // Prototypes first, so their groups exist and can be bound before anything
    // instances into them.
    let prototypes: Vec<TreePrototype> = trees::prototype_set_all();
    trees::build_prototypes(&prototypes, &mut builder);
    trees::build_shrub_prototype(&mut builder);
    trees::build_tuft_prototype(&mut builder);
    furniture::build_street_prototypes(
        &mut builder,
        (budget.vehicles > 0 || raw.is_none()).then_some(city.seed as u64),
    );
    if raw.is_some() && budget.vehicles>0 {
        crate::car::attachments::prototypes(&mut builder,city.seed as u64);
    }
    // Everything from here to the buildings is drawn from the streets, and is
    // what a tile crops to its square.
    let street_mark = builder.mark();

    let StreetOutput {
        signals,
        traffic_lights_built: _,
    } = street::build(&network, &mut builder, city.seed);
    let FurnitureOutput {
        lamps,
        poles,
        bollards,
        railings,
        signs,
        shelters,
        spans,
    } = furniture::place_distribution(&network, &mut builder, city.seed, raw.is_some());
    let shrubs = trees::plant_median_shrubs(&network, &mut builder, city.seed);
    let rail = crate::rail::build(city, &network, &mut builder);
    let tree_output = trees::plant_with_survey(
        &network,
        &city.parcels,
        &city.buildings,
        &city.fields,
        &city.shelterbelts,
        city.river.as_deref(),
        city.river_width_metres,
        city.frame,
        &prototypes,
        &mut builder,
        city.seed,
        city.style,
        &city.climate,
        &city.tree_survey,
    );
    if let Some((min, max)) = crop {
        builder.crop_since(&street_mark, min, max);
    }
    let mut buildings = city.buildings.clone();
    buildings.truncate(budget.max_buildings);
    // Nothing planted or set out in the street layer stands inside a building:
    // a lot reaching the kerb leaves no room for the bin, the lamp or the tree
    // the verge pass put there. This is the sanity audit's `overlap.tree_building`
    // and `overlap.furniture_building`.
    let dropped = drop_inside_buildings(&mut builder, &street_mark, &city.buildings, city.frame);
    let lost = |prefixes: &[&str]| -> usize {
        dropped
            .iter()
            .filter(|(key, _)| prefixes.iter().any(|p| key.starts_with(p)))
            .map(|(_, n)| *n)
            .sum()
    };
    let streets = street::footprints(&network, buildings::PLATE_UNDER_PAVING);
    let mut facade_table = buildings::build_among(
        &city.blocks,
        &city.parcels,
        &buildings,
        &city.compounds,
        &city.fields,
        city.frame,
        city.style,
        &streets,
        &mut builder,
    );

    if city.river.is_some() || !city.tributaries.is_empty() {
        // Discs along every river bridge: the quay stops short of them.
        let mut crossings: Vec<(crate::math::Vec2, f32)> = Vec::new();
        for road in network.roads.iter().filter(|road| road.bridge) {
            let length = road.carriageway.length();
            let mut station = 0.0;
            while station <= length {
                let point = road.carriageway.sample(station).0;
                crossings.push((
                    crate::math::Vec2::new(point.x, point.z),
                    road.half_width() + 9.0,
                ));
                station += 6.0;
            }
        }
        let built: Vec<crate::math::Vec2> = city
            .buildings
            .iter()
            .filter_map(|b| {
                let n = b.footprint.len().max(1) as f32;
                let (x, y) = b
                    .footprint
                    .iter()
                    .fold((0.0, 0.0), |a, p| (a.0 + p.x_km, a.1 + p.y_km));
                let local = city.frame.to_local(urban::Point {
                    x_km: x / n,
                    y_km: y / n,
                });
                (!b.footprint.is_empty()).then(|| crate::math::Vec2::new(local[0], local[1]))
            })
            .collect();
        if let Some(river) = city.river.as_deref() {
            buildings::build_water(
                river,
                city.river_width_metres,
                city.frame,
                &crossings,
                &city.river_setting,
                &built,
                &streets,
                &mut builder,
            );
        }
        for tributary in &city.tributaries {
            buildings::build_water(
                &tributary.line,
                tributary.width_metres,
                city.frame,
                &crossings,
                &city.river_setting,
                &built,
                &streets,
                &mut builder,
            );
        }
    }

    let mut geometry = builder.build();
    // Count one full-detail body per parking space before adding routed traffic.
    let parked = geometry.instances.iter()
        .filter(|g| g.key == "car/body" || g.key.starts_with("car/body~"))
        .map(|g| g.instances.len()).sum();
    if raw.is_some() {
        // Vary crown exposure across branch groups. Apply the same
        // continuous displacement to limbs, foliage and their distant proxy.
        for mesh in &mut geometry.meshes {
            if !mesh.material.starts_with("tree/") {
                continue;
            }
            for p in mesh.positions.chunks_exact_mut(3) {
                let [x, y, z] = [p[0], p[1], p[2]];
                let weight = ((y - 0.28) * 3.).clamp(0., 1.) * (x.hypot(z) * 6.).min(1.);
                let lobe = (x * 13. + y * 4.).sin() * (z * 11. - y * 6.).cos();
                let scale = 1. - weight * (0.095 + 0.093 * lobe);
                p[0] *= scale;
                p[2] *= scale;
                p[1] += weight * 0.042 * lobe;
            }
        }
        fit_trees(&mut geometry, city);
        raise_roadside_crowns(&mut geometry, &network);
    }
    let vertices = geometry
        .meshes
        .iter()
        .map(|group| group.positions.len() / 3)
        .sum();
    let triangles = geometry
        .meshes
        .iter()
        .map(|group| group.indices.len() / 3)
        .sum();
    let draw_calls = geometry.meshes.len();
    let traffic = raw.as_ref().and_then(|r| r.traffic.clone()).or_else(|| {
        (budget.vehicles > 0).then(|| traffic::simulate(&network, signals.clone(), city.seed, budget.vehicles))
            .flatten().map(std::sync::Arc::new)
    });
    let mut traffic_state = match &traffic {
        Some(sim) => traffic::initial_state(sim),
        None => TrafficState {
            aspects: signals
                .iter()
                .map(|s| traffic::aspect_at(0., s.axis))
                .collect(),
            ..Default::default()
        },
    };
    if raw.is_some() {
        // The district has a subset of the signal heads in a different order.
        traffic_state.aspects = signals.iter()
            .map(|rig| traffic::aspect_at(traffic_state.time, rig.axis)).collect();
    }
    let vehicles = traffic.as_ref().map(|sim| sim.agent_count()).unwrap_or(0);
    // The vehicles on the carriageway, where the first instant of the
    // simulation left them (queued at the lights, spaced down the lanes), as
    // cars like the parked ones: the same designs, the same two levels of
    // detail. A tile draws the ones standing on it.

    for (id, pose) in traffic_state.agents.iter().enumerate() {
        let here = crop.is_none_or(|(min, max)| {
            pose.x >= min[0] && pose.x < max[0] && pose.z >= min[1] && pose.z < max[1]
        });
        if here && raw.is_some() && let Some(fleet) = &traffic {
            crate::car::add_vehicle_to(
                &mut geometry.instances, pose, fleet.identity(id), fleet.profile().taxi_paint,
            );
        } else if here {
            crate::car::add_car_to(
                &mut geometry.instances,
                pose.x,
                pose.y,
                pose.z,
                pose.heading,
                crate::car::fleet_paint(pose.colour),
            );
        }
    }
    let encode = raw.is_none();
    let (meshes, instances) = if let Some(out) = raw {
        let mut lights = MeshBuilder::new();
        for (rig, aspect) in signals.iter().zip(&traffic_state.aspects) {
            for lamp in &rig.lamps {
                let [x, y, z] = lamp.position;
                let mat = if lamp.aspect == *aspect {
                    ["signal.red", "signal.amber", "signal.green"][lamp.aspect as usize]
                } else {
                    "signal.off"
                };
                // The lens centre in the rig sits just in front of the housing.
                // Orient a circular lens normal to the approach.
                let Some(road) = network.road(rig.road) else {
                    continue;
                };
                let path = &road.carriageway;
                let near = |s| {
                    let p = path.offset_at(s, 0., 0.);
                    (p.x - x).hypot(p.z - z)
                };
                let start = near(0.) < near(path.length());
                let d = if start {
                    path.tangent_at(0.)
                } else {
                    -path.tangent_at(path.length())
                };
                let at = crate::math::Vec3::new(x + d.x * 0.145, y, z + d.y * 0.145);
                let normal = crate::math::Vec3::new(d.x, 0., d.y);
                let ring: Vec<_> = (0..16)
                    .map(|k| {
                        let (s, c) = (std::f32::consts::TAU * k as f32 / 16.).sin_cos();
                        at + crate::math::Vec3::new(-d.y * c, s, d.x * c) * 0.127
                    })
                    .collect();
                // Keep the static material for offline renders. Interactive
                // renderers also need the lens identity and signal group.
                let lens = [lamp.aspect as f32 * 0.5, (rig.axis == "ns") as u8 as f32, 0.];
                lights.fan(mat, &ring, Some(lens), normal);
            }
        }
        geometry.meshes.extend(lights.build().meshes);
        out.seed = city.seed;
        out.traffic = traffic;
        out.geometry = geometry;
        out.elevations = std::mem::take(&mut facade_table.rows);
        (Vec::new(), Vec::new())
    } else {
        encode_geometry(geometry)
    };
    let mut texture_set = if budget.standard_textures {
        standard_textures(&city.climate, &budget)
    } else {
        Vec::new()
    };
    // The procedural facade's elevation table, which only exists once the
    // buildings have drawn their designs.
    if encode {
        texture_set.push(facade_table.bake());
    }
    let textures = encode_textures(&texture_set);

    // A tile keeps the signals of its own junctions, with their aspects, and
    // the vehicles standing on it.
    let (signals, traffic_state) = match crop {
        Some((min, max)) => {
            let inside = |x: f32, z: f32| x >= min[0] && x < max[0] && z >= min[1] && z < max[1];
            let owned: std::collections::HashSet<u32> = network
                .junctions
                .iter()
                .filter(|j| inside(j.centre.x, j.centre.y))
                .map(|j| j.node)
                .collect();
            let keep: Vec<bool> = signals
                .iter()
                .map(|rig| owned.contains(&rig.junction))
                .collect();
            let mut state = traffic_state;
            if state.aspects.len() == keep.len() {
                state.aspects = state
                    .aspects
                    .iter()
                    .zip(&keep)
                    .filter(|(_, k)| **k)
                    .map(|(a, _)| *a)
                    .collect();
            }
            state.agents.retain(|pose| inside(pose.x, pose.z));
            let signals = signals
                .into_iter()
                .zip(keep)
                .filter(|(_, k)| *k)
                .map(|(r, _)| r)
                .collect();
            (signals, state)
        }
        None => (signals, traffic_state),
    };
    let signal_count = signals.len();

    let mut warnings = network.warnings.clone();
    warnings.extend(rail.warnings.iter().cloned());
    if city.buildings.len() > budget.max_buildings {
        warnings.push(format!(
            "city has {} buildings; {} detail shells were dropped to stay inside the scene budget",
            city.buildings.len(),
            city.buildings.len() - budget.max_buildings
        ));
    }

    CityScene {
        version: 1,
        seed: city.seed,
        origin: [city.frame.origin.x_km, city.frame.origin.y_km],
        rotation_radians: city.frame.rotation_radians,
        extent_m: extent_of(&network),
        meshes,
        instances,
        textures,
        signals,
        traffic: traffic_state,
        network: network.record(),
        stats: SceneStats {
            buildings: buildings.len(),
            trees: prototypes.len(),
            tree_instances: tree_output.instances.saturating_sub(lost(&["tree/"])),
            tufts: tree_output.tufts,
            parked_cars: parked,
            vehicles,
            roads: network.roads.len(),
            lanes: network.lanes.len(),
            connectors: network.connectors.len(),
            junctions: network.junctions.len(),
            signals: signal_count,
            bollards: bollards.saturating_sub(lost(&["furniture/bollard"])),
            lamps: lamps.saturating_sub(lost(&["furniture/lamp"])),
            poles: poles.saturating_sub(lost(&["furniture/pole"])),
            railings,
            signs: signs.saturating_sub(lost(&["furniture/sign"])),
            shelters: shelters.saturating_sub(lost(&["furniture/shelter", "furniture/bin"])),
            shrubs,
            wire_spans: spans,
            rail_sleepers: rail.sleepers,
            rail_masts: rail.masts,
            rail_piers: rail.piers,
            rail_level_crossings: rail.level_crossings,
            rail_overpasses: rail.overpasses,
            rail_stations: rail.stations,
            rail_train_cars: rail.train_cars,
            draw_calls,
            vertices,
            triangles,
            warnings,
            tree_roles: tree_output.by_role,
            survey: tree_output.survey,
        },
    }
}

/// Remove the trees and street furniture added since `mark` that stand inside a
/// building's footprint; returns how many went, by instance key.
fn drop_inside_buildings(
    builder: &mut MeshBuilder,
    mark: &crate::mesh::BuilderMark,
    buildings: &[urban::ModernBuilding],
    frame: urban::CityFrameInfo,
) -> Vec<(String, usize)> {
    use crate::audit::geom::{Grid, bounds};
    use crate::math::{Vec2, point_in_ring};
    let rings: Vec<Vec<Vec2>> = buildings
        .iter()
        .map(|b| {
            b.footprint
                .iter()
                .map(|p| {
                    let [x, z] = frame.to_local(*p);
                    Vec2::new(x, z)
                })
                .collect()
        })
        .collect();
    let mut grid = Grid::new(40.0);
    for (i, ring) in rings.iter().enumerate() {
        if ring.len() >= 3 {
            let (lo, hi) = bounds(ring);
            grid.insert(i as u32, lo, hi);
        }
    }
    builder.retain_keyed_instances_since(mark, |key, instance| {
        if !(key.starts_with("tree/") || key.starts_with("furniture/")) || key.ends_with("railing")
        {
            return true;
        }
        let p = Vec2::new(instance.x, instance.z);
        !grid
            .query(p, p)
            .into_iter()
            .any(|i| point_in_ring(p, &rings[i as usize]))
    })
}

/// Trees over a carriageway are trained on a longer clear stem. Apply
/// one continuous height mapping to wood, foliage and shadow proxies, so
/// every fork stays attached. Leave park trees and low plants unchanged.
fn raise_roadside_crowns(geometry: &mut SceneGeometry, network: &Network) {
    use crate::audit::geom::{RoadIndex, at_grade};
    use crate::math::Vec2;
    use crate::mesh::InstanceGroup;
    let index = RoadIndex::new(network);
    let mut added = vec![];
    let mut variants = vec![];
    for group in &mut geometry.instances {
        if !group.key.starts_with("tree/") {
            continue;
        }
        let matches = |m: &&crate::mesh::MeshGroup| m.instance_of.as_ref() == Some(&group.key);
        let Some(leaves) = geometry
            .meshes
            .iter()
            .filter(matches)
            .find(|m| m.material.ends_with("#leaf"))
        else {
            continue;
        };
        let mut foot = 1.0_f32;
        let mut radius = 0.0_f32;
        for p in leaves.positions.chunks_exact(3) {
            foot = foot.min(p[1]);
            radius = radius.max(p[0].hypot(p[2]));
        }
        if foot >= 0.45 {
            continue;
        }
        let mut nearby = vec![];
        group.instances.retain(|tree| {
            if tree.scale_y < 5.5 || tree.scale_y * foot >= 4.5 {
                return true;
            }
            let reach = tree.scale_x.max(tree.scale_z) * radius;
            let roadside = index
                .near(Vec2::new(tree.x, tree.z), reach + 24.)
                .iter()
                .any(|hit| {
                    let road = &network.roads[hit.road];
                    at_grade(hit.y) && hit.distance <= network::kerb_half(&road.section) + reach
                });
            if roadside {
                nearby.push(*tree);
            }
            !roadside
        });
        // Prune in height classes so a young tree does not raise the
        // lower limbs on every mature specimen of the same prototype.
        let mut bands: [Vec<_>; 3] = Default::default();
        for tree in nearby {
            let band = usize::from(tree.scale_y >= 9.) + usize::from(tree.scale_y >= 12.);
            bands[band].push(tree);
        }
        for (band, nearby) in bands.into_iter().enumerate() {
            if nearby.is_empty() {
                continue;
            }
            let key = format!("{}/pruned-{band}", group.key);
            let shortest = nearby
                .iter()
                .map(|t| t.scale_y)
                .fold(f32::INFINITY, f32::min);
            let pivot = foot.clamp(0.07, 0.45);
            let target = (4.6 / shortest).clamp(pivot, 0.58);
            for m in geometry.meshes.iter().filter(matches) {
                let mut copy = m.clone();
                copy.instance_of = Some(key.clone());
                for (p, n) in copy
                    .positions
                    .chunks_exact_mut(3)
                    .zip(copy.normals.chunks_exact_mut(3))
                {
                    let factor = if p[1] < pivot {
                        target / pivot
                    } else {
                        (1. - target) / (1. - pivot)
                    };
                    p[1] = target + (p[1] - pivot) * factor;
                    n[1] /= factor;
                    let len = n[0].hypot(n[1]).hypot(n[2]).max(1e-6);
                    for x in n {
                        *x /= len
                    }
                }
                variants.push(copy);
            }
            added.push(InstanceGroup {
                key,
                instances: nearby,
            });
        }
    }
    geometry.instances.extend(added);
    geometry.meshes.extend(variants);
}

/// Fit the measured envelope of each instanced tree to the available
/// space. Retain the planting point and the pit. A narrow site gets a
/// younger tree, with a slightly narrower crown, using the same prototype.
fn fit_trees(geometry: &mut SceneGeometry, city: &ModernCity) {
    use crate::audit::geom::{Grid, bounds, distance_to_ring};
    use crate::math::Vec2;
    use std::collections::HashMap;
    let mut grid = Grid::new(32.);
    let mut rings = vec![];
    for building in &city.buildings {
        if building.footprint.len() < 3 {
            continue;
        }
        let ring: Vec<_> = building
            .footprint
            .iter()
            .map(|p| {
                let [x, z] = city.frame.to_local(*p);
                Vec2::new(x, z)
            })
            .collect();
        let (lo, hi) = bounds(&ring);
        grid.insert(rings.len() as u32, lo, hi);
        rings.push(ring);
    }
    let mut radii: HashMap<&str, f32> = HashMap::new();
    for mesh in &geometry.meshes {
        if let Some(key) = mesh
            .instance_of
            .as_deref()
            .filter(|k| k.starts_with("tree/"))
        {
            let radius = radii.entry(key).or_default();
            for xyz in mesh.positions.chunks_exact(3) {
                *radius = radius.max(xyz[0].hypot(xyz[2]));
            }
        }
    }
    for group in &mut geometry.instances {
        let Some(&radius) = radii.get(group.key.as_str()) else {
            continue;
        };
        for tree in &mut group.instances {
            let r = radius * tree.scale_x.max(tree.scale_z);
            if r <= 0. || city.tree_survey.covers([tree.x, tree.z]) {
                continue;
            }
            let p = Vec2::new(tree.x, tree.z);
            let pad = Vec2::new(r + 0.4, r + 0.4);
            let mut space = r;
            for i in grid.query(p - pad, p + pad) {
                let d = distance_to_ring(p, &rings[i as usize]);
                space = space.min((d - 0.35).max(d * 0.85));
            }
            let scale = (space / r).max(0.001);
            tree.scale_x *= scale;
            tree.scale_z *= scale;
            tree.scale_y *= scale.powf(0.72);
        }
    }
}

/// A tiny deterministic jitter source for callers that want to vary the scene
/// without regenerating the city.
pub fn scene_variant(seed: u32) -> u32 {
    let mut rng = Rng::new(seed);
    rng.next_u32()
}

// --- binary container -------------------------------------------------------
//
// The JSON form above is what tests, `dump_scene` and the audit harnesses read.
// The desktop app uses this one: a city is tens of megabytes of vertex data, and
// as JSON it costs a base64 expansion (+33 %), a multi-second `JSON.parse` of a
// string that big, and a base64 decode of every buffer — all on the webview's
// main thread. As a binary container the webview receives one `ArrayBuffer`,
// parses only a small header, and makes typed-array *views* into it: no copies.
//
// Layout (little-endian):
//
//     b"CSB1"            magic
//     u32                header length in bytes (unpadded)
//     header JSON        the scene with each buffer replaced by [offset, bytes]
//     zero padding       to a multiple of 4
//     blobs              each 4-byte aligned; offsets are from the first blob
//
// Normals are stored as signed-normalised bytes (`round(n * 127)`, three per
// vertex) instead of `f32`, cutting the second-largest buffer to a quarter; the
// mesh entry says so with `normalsSnorm: true`. Everything else is verbatim.
// `network` (lane graph for tooling) is not sent: no renderer reads it.

struct BlobWriter {
    data: Vec<u8>,
}

impl BlobWriter {
    fn push(&mut self, bytes: &[u8]) -> [usize; 2] {
        while !self.data.len().is_multiple_of(4) {
            self.data.push(0);
        }
        let offset = self.data.len();
        self.data.extend_from_slice(bytes);
        [offset, bytes.len()]
    }
}

fn decode_b64(text: &str) -> Result<Vec<u8>, String> {
    STANDARD
        .decode(text)
        .map_err(|error| format!("scene buffer is not base64: {error}"))
}

/// Serialise a scene into the binary container described above.
pub fn encode_binary(scene: &CityScene) -> Result<Vec<u8>, String> {
    encode_binary_with(scene, &[])
}

/// [`encode_binary`] with `extra` textures appended, written straight from their
/// pixels (no base64 round trip), for a tile that is the first to ask for the
/// city's shared set.
pub fn encode_binary_with(scene: &CityScene, extra: &[BakedTexture]) -> Result<Vec<u8>, String> {
    use serde_json::{Value, json};

    let mut blobs = BlobWriter { data: Vec::new() };
    let mut meshes: Vec<Value> = Vec::with_capacity(scene.meshes.len());
    for mesh in &scene.meshes {
        let positions = blobs.push(&decode_b64(&mesh.positions)?);
        let normal_bytes = decode_b64(&mesh.normals)?;
        let snorm: Vec<u8> = normal_bytes
            .chunks_exact(4)
            .map(|chunk| {
                let value = f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
                ((value.clamp(-1.0, 1.0) * 127.0).round() as i8) as u8
            })
            .collect();
        let normals = blobs.push(&snorm);
        let mut entry = json!({
            "material": mesh.material,
            "positions": positions,
            "normals": normals,
            "normalsSnorm": true,
            "vertexCount": mesh.vertex_count,
            "triangleCount": mesh.triangle_count,
            "castShadow": mesh.cast_shadow,
            "receiveShadow": mesh.receive_shadow,
            "alphaCutout": mesh.alpha_cutout,
            "dynamic": mesh.dynamic,
        });
        if let Some(colors) = &mesh.colors {
            entry["colors"] = json!(blobs.push(&decode_b64(colors)?));
        }
        if let Some(uvs) = &mesh.uvs {
            entry["uvs"] = json!(blobs.push(&decode_b64(uvs)?));
        }
        entry["indices"] = json!(blobs.push(&decode_b64(&mesh.indices)?));
        if let Some(key) = &mesh.instance_of {
            entry["instanceOf"] = json!(key);
        }
        meshes.push(entry);
    }
    let mut instances: Vec<Value> = Vec::with_capacity(scene.instances.len());
    for list in &scene.instances {
        instances.push(json!({
            "key": list.key,
            "count": list.count,
            "data": blobs.push(&decode_b64(&list.data)?),
        }));
    }
    let mut textures: Vec<Value> = Vec::with_capacity(scene.textures.len());
    for texture in &scene.textures {
        textures.push(json!({
            "name": texture.name,
            "width": texture.width,
            "height": texture.height,
            "tileWidthM": texture.tile_width_m,
            "tileHeightM": texture.tile_height_m,
            "hasNormalSource": texture.has_normal_source,
            "data": blobs.push(&decode_b64(&texture.data)?),
        }));
    }
    for texture in extra {
        textures.push(json!({
            "name": texture.name,
            "width": texture.width,
            "height": texture.height,
            "tileWidthM": texture.tile_width_m,
            "tileHeightM": texture.tile_height_m,
            "hasNormalSource": texture.has_normal_source,
            "data": blobs.push(&texture.rgba),
        }));
    }
    let to_value =
        |value: Result<Value, serde_json::Error>| value.map_err(|error| error.to_string());
    let header = json!({
        "version": scene.version,
        "seed": scene.seed,
        "origin": scene.origin,
        "rotationRadians": scene.rotation_radians,
        "extentM": scene.extent_m,
        "meshes": meshes,
        "instances": instances,
        "textures": textures,
        "signals": to_value(serde_json::to_value(&scene.signals))?,
        "traffic": to_value(serde_json::to_value(&scene.traffic))?,
        "stats": to_value(serde_json::to_value(&scene.stats))?,
    });
    let header_bytes = serde_json::to_vec(&header).map_err(|error| error.to_string())?;
    let mut out = Vec::with_capacity(12 + header_bytes.len() + blobs.data.len());
    out.extend_from_slice(b"CSB1");
    out.extend_from_slice(&(header_bytes.len() as u32).to_le_bytes());
    out.extend_from_slice(&header_bytes);
    while out.len() % 4 != 0 {
        out.push(0);
    }
    out.extend_from_slice(&blobs.data);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use urban::{ModernChinaSpec, generate_modern_chinese_city};

    fn city() -> urban::ModernCity {
        generate_modern_chinese_city(ModernChinaSpec {
            seed: 42,
            radius_km: 0.5,
            block_size_metres: 110.0,
            ..ModernChinaSpec::default()
        })
    }

    #[test]
    fn tree_clearance_preserves_the_pit_and_clears_the_wall() {
        use crate::math::Vec3;
        use crate::mesh::{Instance, InstanceGroup};
        let mut city = city();
        city.buildings.truncate(1);
        city.buildings[0].footprint = [(2., -4.), (8., -4.), (8., 4.), (2., 4.)]
            .map(|(x, z)| city.frame.to_world(x, z))
            .to_vec();
        let mut b = MeshBuilder::new();
        b.quad(
            "tree/oak/0#leaf",
            Vec3::new(-0.4, 0.5, 0.),
            Vec3::new(0.4, 0.5, 0.),
            Vec3::new(0.4, 0.7, 0.),
            Vec3::new(-0.4, 0.7, 0.),
            None,
        );
        b.bind("tree/oak/0#leaf", "tree/oak/0");
        let mut g = b.build();
        g.instances = vec![InstanceGroup {
            key: "tree/oak/0".into(),
            instances: vec![
                Instance::new(0., 0., 0., 0., 10., [1.; 3]),
                Instance::new(-20., 0., 0., 0., 10., [1.; 3]),
            ],
        }];
        fit_trees(&mut g, &city);
        let trees = &g.instances[0].instances;
        assert_eq!(trees[0].x, 0.);
        assert!((1.5..2.).contains(&(0.4 * trees[0].scale_x)));
        assert_eq!(trees[1].scale_x, 10.);
    }

    #[test]
    fn a_city_scene_carries_everything_a_renderer_needs() {
        let scene = build_city_scene(&city(), SceneBudget::default());
        assert!(!scene.meshes.is_empty());
        assert!(!scene.instances.is_empty());
        assert!(!scene.textures.is_empty());
        assert!(!scene.signals.is_empty());
        assert!(!scene.traffic.agents.is_empty());
        assert!(scene.network.junctions.iter().any(|j| j.ring.len() >= 27));
        assert!(scene.network.connectors.len() > 100);
        assert!(scene.stats.trees >= 10);
        assert!(scene.stats.tree_instances > 500);
        assert!(scene.stats.wire_spans > 5);
        assert!(scene.extent_m[2] > scene.extent_m[0]);
    }

    /**
     * The regression test for the defect that made every textured surface in the
     * city render untextured.
     *
     * `MeshBuilder::quad_uv` pushes UVs unconditionally while `MeshBuilder::quad`
     * pushes them only when asked. Any material that received both ended up with
     * fewer UVs than vertices, so the renderer attributed the UVs it *did* have to
     * the wrong vertices — the vertical-streak facade, reproduced exactly.
     *
     * It is worth being precise about why this hid for so long. Every count in
     * the payload was plausible, the base64 decoded cleanly, no index ran off the
     * end of a buffer, and nothing threw. The scene simply rendered as flat
     * colour, which looks like a *material* problem rather than a *geometry*
     * problem, so it was investigated in the texture bakes for a long time before
     * anyone compared a UV array's length to its vertex count.
     */
    #[test]
    fn a_uv_buffer_is_never_shorter_than_its_vertex_count() {
        let scene = build_city_scene(&city(), SceneBudget::default());
        let mut short: Vec<String> = Vec::new();
        for mesh in &scene.meshes {
            let Some(uvs) = mesh.uvs.as_deref() else {
                continue;
            };
            let expected = mesh.vertex_count * 2;
            if STANDARD.decode(uvs).map(|bytes| bytes.len() / 4) != Ok(expected) {
                short.push(mesh.material.clone());
            }
        }
        assert!(
            short.is_empty(),
            "these materials have a short UV buffer and render untextured: {}",
            short.join(", ")
        );
    }

    /**
     * The same invariant for vertex colours, which the building layer had the
     * same class of bug with.
     */
    #[test]
    fn a_colour_buffer_is_never_shorter_than_its_vertex_count() {
        let scene = build_city_scene(&city(), SceneBudget::default());
        for mesh in &scene.meshes {
            let Some(colors) = mesh.colors.as_deref() else {
                continue;
            };
            assert_eq!(
                STANDARD.decode(colors).map(|bytes| bytes.len()),
                Ok(mesh.vertex_count * 4),
                "{} has a short colour buffer",
                mesh.material
            );
        }
    }

    #[test]
    fn every_mesh_carries_a_decodable_buffer() {
        let scene = build_city_scene(&city(), SceneBudget::default());
        for mesh in &scene.meshes {
            let positions = STANDARD
                .decode(&mesh.positions)
                .unwrap_or_else(|_| panic!("{} positions are not base64", mesh.material));
            assert_eq!(positions.len(), mesh.vertex_count * 12);
            let indices = STANDARD
                .decode(&mesh.indices)
                .unwrap_or_else(|_| panic!("{} indices are not base64", mesh.material));
            assert_eq!(indices.len(), mesh.triangle_count * 12);
            // Every index must address a real vertex, or the renderer silently
            // drops triangles.
            let count = mesh.vertex_count as u32;
            for chunk in indices.chunks_exact(4) {
                let value = u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
                assert!(value < count, "{} indexes past its buffer", mesh.material);
            }
        }
    }

    #[test]
    fn instanced_groups_reference_a_known_instance_list() {
        let scene = build_city_scene(&city(), SceneBudget::default());
        let keys: Vec<&str> = scene
            .instances
            .iter()
            .map(|list| list.key.as_str())
            .collect();
        // A prototype this city happens not to use may legitimately have no
        // instances — a small city has no bus shelter.  What must hold is that
        // every *populated* list is consumed by some geometry, and that no
        // geometry claims an instance list which does not exist.
        for list in &scene.instances {
            if list.count == 0 {
                // A prototype this city does not use.  It must still be present
                // so the renderer's `instanceOf` lookup never misses.
                assert!(
                    scene
                        .meshes
                        .iter()
                        .any(|mesh| mesh.instance_of.as_deref() == Some(list.key.as_str())),
                    "{} has no geometry at all",
                    list.key
                );
                continue;
            }
            assert!(
                scene
                    .meshes
                    .iter()
                    .any(|mesh| mesh.instance_of.as_deref() == Some(list.key.as_str())),
                "{} has instances but nothing draws them",
                list.key
            );
            let bytes = STANDARD.decode(&list.data).unwrap();
            assert_eq!(bytes.len(), list.count * 40);
        }
        for mesh in &scene.meshes {
            if let Some(key) = &mesh.instance_of {
                assert!(keys.contains(&key.as_str()), "{key} is not a known list");
            }
        }
        // The whole point of the instancing design: trees are the bulk of the
        // city and must ride on a handful of lists.
        let tree_lists = keys.iter().filter(|key| key.starts_with("tree/")).count();
        assert!(tree_lists >= 8, "only {tree_lists} tree prototypes");
    }

    #[test]
    fn the_scene_stays_inside_a_sane_draw_call_budget() {
        let scene = build_city_scene(&city(), SceneBudget::default());
        // Plain meshes are one group per material; instanced ones are one per
        // prototype part (sixteen species, each a wood, a leaf and a far-LOD
        // group).  The two scale differently, so they are budgeted separately: a
        // city that needs hundreds of either has lost its batching somewhere.
        let plain = scene
            .meshes
            .iter()
            .filter(|m| m.instance_of.is_none())
            .count();
        let instanced = scene.meshes.len() - plain;
        assert!(plain < 70, "the city needs {plain} material draw calls");
        assert!(
            // 19 species were 109 groups; the five climate-zone trees make 115 and
            // the eleven plants (palms, bamboo, reed, bushes, cushion) make 139.
            // These are groups emitted per prototype whether or not this city
            // plants it; a list with no instances has count 0 and draws nothing.
            // Six car designs of thirteen parts each (ten of the full model,
            // three of the far one), where one design had three, made 214; a
            // car's lenses, lit lamps and rims as parts of their own (seventeen
            // parts a design) make 235.
            instanced < 240,
            "the city needs {instanced} instanced draw calls"
        );
    }

    #[test]
    fn the_building_budget_drops_detail_not_shells() {
        let budget = SceneBudget {
            max_buildings: 40,
            ..SceneBudget::default()
        };
        let scene = build_city_scene(&city(), budget);
        assert_eq!(scene.stats.buildings, 40);
        assert!(
            scene
                .stats
                .warnings
                .iter()
                .any(|warning| warning.contains("scene budget")),
            "dropping buildings must be reported, not hidden"
        );
    }

    #[test]
    fn generation_is_deterministic() {
        let city = city();
        let first = build_city_scene(&city, SceneBudget::default());
        let second = build_city_scene(&city, SceneBudget::default());
        assert_eq!(first.meshes.len(), second.meshes.len());
        for (a, b) in first.meshes.iter().zip(second.meshes.iter()) {
            assert_eq!(a.material, b.material);
            assert_eq!(a.positions, b.positions);
        }
        for (a, b) in first.instances.iter().zip(second.instances.iter()) {
            assert_eq!(a.key, b.key);
            assert_eq!(a.data, b.data);
        }
    }
}

#[cfg(test)]
mod binary_tests {
    use super::*;
    use urban::{ModernChinaSpec, generate_modern_chinese_city};

    /// The binary container must describe exactly the buffers the JSON form
    /// does: every reference in bounds, aligned, and the right size for its
    /// vertex and triangle counts.
    #[test]
    fn the_binary_container_matches_the_json_scene() {
        let city = generate_modern_chinese_city(ModernChinaSpec {
            seed: 7,
            radius_km: 0.3,
            block_size_metres: 110.0,
            ..ModernChinaSpec::default()
        });
        let scene = build_city_scene(&city, SceneBudget::default());
        let bytes = encode_binary(&scene).expect("encodes");
        assert_eq!(&bytes[0..4], b"CSB1");
        let header_len = u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]) as usize;
        let header: serde_json::Value = serde_json::from_slice(&bytes[8..8 + header_len]).unwrap();
        let base = (8 + header_len).div_ceil(4) * 4;
        let region = bytes.len() - base;
        let check = |reference: &serde_json::Value, expected_bytes: usize| {
            let offset = reference[0].as_u64().unwrap() as usize;
            let length = reference[1].as_u64().unwrap() as usize;
            assert_eq!(offset % 4, 0, "blob is 4-byte aligned");
            assert!(offset + length <= region, "blob is inside the file");
            assert_eq!(length, expected_bytes);
        };
        let meshes = header["meshes"].as_array().unwrap();
        assert_eq!(meshes.len(), scene.meshes.len());
        for (entry, mesh) in meshes.iter().zip(&scene.meshes) {
            check(&entry["positions"], mesh.vertex_count * 12);
            check(&entry["normals"], mesh.vertex_count * 3);
            check(&entry["indices"], mesh.triangle_count * 12);
            if mesh.colors.is_some() {
                check(&entry["colors"], mesh.vertex_count * 4);
            }
        }
        for (entry, texture) in header["textures"]
            .as_array()
            .unwrap()
            .iter()
            .zip(&scene.textures)
        {
            // Sized by what the JSON form carries, not by width x height.
            check(
                &entry["data"],
                STANDARD.decode(&texture.data).unwrap().len(),
            );
        }
        assert!(header.get("network").is_none());
    }
}
