//! The application's backend as plain Rust: the same code behind the desktop
//! shell's Tauri commands and the browser build's WebAssembly module.
//!
//! Nothing here knows about a window, a file dialog or an IPC channel. Progress is
//! reported through a callback and results are plain values or byte buffers, so
//! each host wraps these functions in whatever transport it has.

use base64::{Engine, engine::general_purpose::STANDARD};
use image::{ImageFormat, Rgba, RgbaImage};
use infrastructure::{CrossingKind, InfrastructureData, generate_infrastructure};
use serde::{Deserialize, Serialize};
use std::io::Cursor;
use terrain_core::{
    SimulationConfig, TerrainData, TerrainStats, downsample_height, generate, render_satellite,
};

/// Wall-clock milliseconds since `started`, or 0 where the platform has no clock
/// (the browser module, which has no `Instant`; the host times the call itself).
#[cfg(not(target_arch = "wasm32"))]
pub type Clock = std::time::Instant;
#[cfg(target_arch = "wasm32")]
#[derive(Clone, Copy)]
pub struct Clock;
#[cfg(target_arch = "wasm32")]
impl Clock {
    pub fn now() -> Self {
        Clock
    }
    pub fn elapsed(&self) -> std::time::Duration {
        std::time::Duration::ZERO
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GenerationResult {
    pub preview_data_url: String,
    pub width: u32,
    pub height: u32,
    pub world_size_km: f32,
    pub elapsed_ms: u128,
    pub stats: TerrainStats,
    pub mesh_size: usize,
    pub water_data_size: usize,
    pub height_data_base64: String,
    pub forest_data_base64: String,
    pub material_data_base64: String,
    pub vegetation_exclusion_data_base64: String,
    pub urban_data_base64: String,
    pub cultivated_data_base64: String,
    pub crop_data_base64: String,
    pub road_data_base64: String,
    pub roads: Vec<RenderRoad>,
    /// Railway lines outside the towns' own plans: alignment, design level
    /// and structure per point, in world kilometres and metres.
    pub railways: Vec<RenderRailway>,
    /// Each line's whole alignment, unbroken, for the far view.
    pub rail_lines: Vec<RenderRailLine>,
    /// The airport's layout (`urban::AirfieldPlan` fields) with its access road.
    pub airport: Option<serde_json::Value>,
    pub cities: serde_json::Value,
    /// Rich Chinese-city graph and parcel metadata. `cities` remains the
    /// legacy UrbanModel projection for older renderers.
    pub modern_cities: serde_json::Value,
    /// Where each city owns the ground. `height_data_base64` is already levelled
    /// under these and `vegetation_exclusion_data_base64` already cleared, so
    /// consumers only read them (e.g. to anchor the near-field city).
    pub city_sites: Vec<terrain_core::sites::CitySite>,
    /// Far-LOD tree prototypes (species x detail level) for the terrain's forests,
    /// generated from the same species records as the city's near trees.
    pub far_trees: Vec<city_scene::trees::FarTreePayload>,
    /// The render-ready city layer: finished vertex buffers, instanced
    /// prototype lists, baked textures, signal states and the initial traffic
    /// pose. Derived entirely in Rust so the renderer never re-derives
    /// geometry the traffic model also needs.
    /// Shared procedural assets emitted once per generation: L-System tree
    /// prototypes and weathered material textures instanced across every city.
    pub vegetation_prototypes: serde_json::Value,
    pub material_textures: serde_json::Value,
    pub water_height_data_base64: String,
    pub water_mask_base64: String,
    pub water_kind_base64: String,
    pub flow_direction_base64: String,
    pub flow_strength_base64: String,
    pub analysis_previews: AnalysisPreviews,
    infrastructure_summary: InfrastructureSummary,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RenderRoad {
    id: u32,
    class: infrastructure::RoadClass,
    profile: infrastructure::RoadProfile,
    length_km: f32,
    /// Continuous renderers consume kilometres; grid indices must never leak
    /// into a street-level width calculation.
    path_km: Vec<[f32; 2]>,
}

/// Regional roads in world kilometres, minus the stretch inside every town: a
/// town's own street plan carries the road through, so drawing the regional
/// polyline there as well put two disagreeing road networks on top of each other.
fn regional_road_pieces(
    infrastructure: &InfrastructureData,
) -> Vec<(&infrastructure::Road, Vec<[f32; 2]>)> {
    let grid = infrastructure.urban_land.grid;
    let footprints = infrastructure.footprints();
    let mut out = Vec::new();
    for road in &infrastructure.roads {
        // The line the town's own street plan carries on, not the router's raw path.
        let path_km: Vec<[f32; 2]> = infrastructure::road_centreline_km(road, grid);
        for piece in infrastructure::clip_outside_footprints(&path_km, &footprints) {
            out.push((road, piece));
        }
    }
    out
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderRailway {
    id: u32,
    kind: urban::RailKind,
    /// Track-pair spacing and formation width, metres.
    track_spacing_m: f32,
    formation_width_m: f32,
    /// One run of the line between towns (the towns' plans carry it through).
    path_km: Vec<[f32; 2]>,
    /// Chainage of each point, metres.
    s_m: Vec<f32>,
    ground_m: Vec<f32>,
    design_m: Vec<f32>,
    /// 0 at grade, 1 embankment, 2 cutting, 3 viaduct, 4 bridge, 5 tunnel.
    structure: Vec<u8>,
    stations: Vec<infrastructure::transport::rail::RailStation>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderRailLine {
    id: u32,
    path_km: Vec<[f32; 2]>,
    fill_m: Vec<f32>,
}

fn render_rail_lines(infrastructure: &InfrastructureData) -> Vec<RenderRailLine> {
    infrastructure
        .railways
        .iter()
        .map(|rw| RenderRailLine {
            id: rw.id,
            path_km: rw
                .points
                .iter()
                .step_by(4)
                .map(|p| [p.x_km, p.y_km])
                .collect(),
            fill_m: rw
                .points
                .iter()
                .step_by(4)
                .map(|p| p.design_m - p.ground_m)
                .collect(),
        })
        .collect()
}

fn render_railways(infrastructure: &InfrastructureData) -> Vec<RenderRailway> {
    let towns = infrastructure.footprints();
    let inside = |x: f32, y: f32| {
        towns.iter().any(|f| {
            (x - f.centre_km[0]).hypot(y - f.centre_km[1])
                < f.radius_km * urban::REGIONAL_ROAD_HANDOVER
        })
    };
    let mut out = Vec::new();
    for rw in &infrastructure.railways {
        let limits = rw.kind.limits();
        let mut run: Vec<usize> = Vec::new();
        let flush = |run: &mut Vec<usize>, out: &mut Vec<RenderRailway>| {
            if run.len() >= 2 {
                let first = rw.points[run[0]].s_m;
                let last = rw.points[*run.last().unwrap()].s_m;
                out.push(RenderRailway {
                    id: rw.id,
                    kind: rw.kind,
                    track_spacing_m: limits.track_spacing_m,
                    formation_width_m: limits.formation_width_m,
                    path_km: run
                        .iter()
                        .map(|i| [rw.points[*i].x_km, rw.points[*i].y_km])
                        .collect(),
                    s_m: run.iter().map(|i| rw.points[*i].s_m).collect(),
                    ground_m: run.iter().map(|i| rw.points[*i].ground_m).collect(),
                    design_m: run.iter().map(|i| rw.points[*i].design_m).collect(),
                    structure: run
                        .iter()
                        .map(|i| match rw.points[*i].ground {
                            urban::RailGround::AtGrade => 0,
                            urban::RailGround::Embankment => 1,
                            urban::RailGround::Cutting => 2,
                            urban::RailGround::Viaduct => 3,
                            urban::RailGround::Bridge => 4,
                            urban::RailGround::Tunnel => 5,
                        })
                        .collect(),
                    stations: rw
                        .stations
                        .iter()
                        .filter(|s| s.plan.s_m >= first && s.plan.s_m <= last)
                        .cloned()
                        .collect(),
                });
            }
            run.clear();
        };
        for (i, p) in rw.points.iter().enumerate() {
            if inside(p.x_km, p.y_km) {
                flush(&mut run, &mut out);
            } else {
                run.push(i);
            }
        }
        flush(&mut run, &mut out);
    }
    out
}

fn render_airport(infrastructure: &InfrastructureData) -> Option<serde_json::Value> {
    let a = infrastructure.airport.as_ref()?;
    let mut value = serde_json::to_value(&a.plan).ok()?;
    let object = value.as_object_mut()?;
    object.insert(
        "accessPathKm".into(),
        serde_json::to_value(&a.access_path_km).ok()?,
    );
    object.insert("windUsability".into(), a.wind_usability.into());
    object.insert("distanceToCityKm".into(), a.distance_to_city_km.into());
    Some(value)
}

fn render_roads(infrastructure: &InfrastructureData) -> Vec<RenderRoad> {
    regional_road_pieces(infrastructure)
        .into_iter()
        .map(|(road, path_km)| RenderRoad {
            id: road.id,
            class: road.class,
            profile: road.class.profile(),
            length_km: path_km
                .windows(2)
                .map(|w| (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]))
                .sum(),
            path_km,
        })
        .collect()
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct InfrastructureSummary {
    settlements: usize,
    roads: usize,
    bridges: usize,
    tunnels: usize,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AnalysisPreviews {
    discharge: String,
    lake: String,
    wetland: String,
    floodplain: String,
    basin: String,
    river_order: String,
    geology: String,
    soil_depth: String,
    land_cover: String,
    travel_cost: String,
    hazard: String,
    settlement_suitability: String,
    agricultural_suitability: String,
    urban_land: String,
    cultivated_land: String,
    infrastructure: String,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectDocument {
    pub schema_version: u32,
    pub name: String,
    pub config: SimulationConfig,
}

fn image_data_url(image: &RgbaImage) -> Result<String, String> {
    let mut png = Cursor::new(Vec::new());
    image
        .write_to(&mut png, ImageFormat::Png)
        .map_err(|error| error.to_string())?;
    Ok(format!(
        "data:image/png;base64,{}",
        STANDARD.encode(png.into_inner())
    ))
}

fn analysis_image<F>(terrain: &TerrainData, size: usize, color: F) -> RgbaImage
where
    F: Fn(usize) -> [u8; 3],
{
    let mut image = RgbaImage::new(size as u32, size as u32);
    for y in 0..size {
        for x in 0..size {
            let sx = x * (terrain.size - 1) / (size - 1);
            let sy = y * (terrain.size - 1) / (size - 1);
            let rgb = color(sy * terrain.size + sx);
            image.put_pixel(x as u32, y as u32, Rgba([rgb[0], rgb[1], rgb[2], 255]));
        }
    }
    image
}

fn draw_line(image: &mut RgbaImage, from: (i32, i32), to: (i32, i32), color: Rgba<u8>) {
    let (mut x, mut y) = from;
    let dx = (to.0 - x).abs();
    let sx = if x < to.0 { 1 } else { -1 };
    let dy = -(to.1 - y).abs();
    let sy = if y < to.1 { 1 } else { -1 };
    let mut error = dx + dy;
    loop {
        if x >= 0 && y >= 0 && x < image.width() as i32 && y < image.height() as i32 {
            image.put_pixel(x as u32, y as u32, color);
        }
        if (x, y) == to {
            break;
        }
        let doubled = error * 2;
        if doubled >= dy {
            error += dy;
            x += sx;
        }
        if doubled <= dx {
            error += dx;
            y += sy;
        }
    }
}

fn draw_line_alpha(
    image: &mut RgbaImage,
    from: (i32, i32),
    to: (i32, i32),
    color: [f32; 3],
    alpha: f32,
) {
    let (mut x, mut y) = from;
    let dx = (to.0 - x).abs();
    let sx = if x < to.0 { 1 } else { -1 };
    let dy = -(to.1 - y).abs();
    let sy = if y < to.1 { 1 } else { -1 };
    let mut error = dx + dy;
    loop {
        if x >= 0 && y >= 0 && x < image.width() as i32 && y < image.height() as i32 {
            blend_surface(image.get_pixel_mut(x as u32, y as u32), color, alpha);
        }
        if (x, y) == to {
            break;
        }
        let doubled = error * 2;
        if doubled >= dy {
            error += dy;
            x += sx;
        }
        if doubled <= dx {
            error += dx;
            y += sy;
        }
    }
}

fn draw_line_width(
    image: &mut RgbaImage,
    from: (i32, i32),
    to: (i32, i32),
    radius: i32,
    color: Rgba<u8>,
) {
    for offset_y in -radius..=radius {
        for offset_x in -radius..=radius {
            if offset_x * offset_x + offset_y * offset_y <= radius * radius {
                draw_line(
                    image,
                    (from.0 + offset_x, from.1 + offset_y),
                    (to.0 + offset_x, to.1 + offset_y),
                    color,
                );
            }
        }
    }
}

fn vegetation_exclusion_mask(infrastructure: &InfrastructureData, mesh_size: usize) -> Vec<u8> {
    let source_size = infrastructure.urban_land.grid.size;
    let mut mask = vec![0_u8; mesh_size * mesh_size];

    for y in 0..mesh_size {
        for x in 0..mesh_size {
            let sx = x * (source_size - 1) / (mesh_size - 1);
            let sy = y * (source_size - 1) / (mesh_size - 1);
            let source_index = sy * source_size + sx;
            let occupied = infrastructure.urban_land.values[source_index] > 0.04
                || infrastructure.cultivated_land.values[source_index] > 0.06;
            if occupied {
                mask[y * mesh_size + x] = 255;
            }
        }
    }

    rasterize_road_coverage(
        &mut mask,
        mesh_size,
        source_size,
        infrastructure.urban_land.grid.world_size_km,
        &infrastructure.roads,
        true,
    );
    mask
}

fn infrastructure_surface_masks(
    infrastructure: &InfrastructureData,
    mesh_size: usize,
) -> (Vec<u8>, Vec<u8>, Vec<u8>, Vec<u8>) {
    let source_size = infrastructure.urban_land.grid.size;
    let mut urban = vec![0_u8; mesh_size * mesh_size];
    let mut cultivated = vec![0_u8; mesh_size * mesh_size];
    // Semantic crop type, sampled by the near-field vegetation LOD. Values
    // deliberately describe a field rather than individual pixels so that a
    // wheat field cannot turn into corn from one plant row to the next.
    // 0 = not cultivated, 1 = wheat, 2 = maize, 3 = other rotation crop.
    let mut crops = vec![0_u8; mesh_size * mesh_size];
    let mut roads = vec![0_u8; mesh_size * mesh_size];
    for y in 0..mesh_size {
        for x in 0..mesh_size {
            let source_x = x * (source_size - 1) / (mesh_size - 1);
            let source_y = y * (source_size - 1) / (mesh_size - 1);
            let source = source_y * source_size + source_x;
            let target = y * mesh_size + x;
            urban[target] =
                (infrastructure.urban_land.values[source].clamp(0.0, 1.0) * 255.0) as u8;
            cultivated[target] =
                (infrastructure.cultivated_land.values[source].clamp(0.0, 1.0) * 255.0) as u8;
            if cultivated[target] > 18 {
                let world_x = x as f32 / (mesh_size - 1) as f32
                    * infrastructure.cultivated_land.grid.world_size_km;
                let world_y = y as f32 / (mesh_size - 1) as f32
                    * infrastructure.cultivated_land.grid.world_size_km;
                let (_, _, parcel_x, parcel_y) = farm_parcel(world_x, world_y);
                let selector = surface_hash(parcel_x, parcel_y, 0x51c7);
                crops[target] = if selector < 0.48 {
                    1
                } else if selector < 0.76 {
                    2
                } else {
                    3
                };
            }
        }
    }
    rasterize_road_coverage(
        &mut roads,
        mesh_size,
        source_size,
        infrastructure.urban_land.grid.world_size_km,
        &infrastructure.roads,
        false,
    );
    (urban, cultivated, crops, roads)
}

fn rasterize_road_coverage(
    target: &mut [u8],
    target_size: usize,
    source_size: usize,
    world_size_km: f32,
    roads: &[infrastructure::Road],
    right_of_way: bool,
) {
    let grid =
        infrastructure::WorldGrid::new(source_size, world_size_km).expect("a valid world grid");
    let metres_per_pixel = world_size_km * 1000.0 / (target_size - 1) as f32;
    for road in roads {
        let profile = road.class.profile();
        let width_metres = if right_of_way {
            profile.right_of_way_width_metres
        } else {
            profile.carriageway_width_metres
        };
        let width_pixels = width_metres / metres_per_pixel;
        // The same smoothed line the town plans carry on, in target pixels.
        let line = infrastructure::road_centreline_km(road, grid);
        let pixels_per_km = (target_size - 1) as f32 / world_size_km;
        for segment in line.windows(2) {
            let ax = segment[0][0] * pixels_per_km;
            let ay = segment[0][1] * pixels_per_km;
            let bx = segment[1][0] * pixels_per_km;
            let by = segment[1][1] * pixels_per_km;
            let reach = (width_pixels * 0.5 + 1.0).max(1.0);
            let min_x = (ax.min(bx) - reach).floor().max(0.0) as usize;
            let max_x = (ax.max(bx) + reach).ceil().min((target_size - 1) as f32) as usize;
            let min_y = (ay.min(by) - reach).floor().max(0.0) as usize;
            let max_y = (ay.max(by) + reach).ceil().min((target_size - 1) as f32) as usize;
            let vx = bx - ax;
            let vy = by - ay;
            let length_squared = vx * vx + vy * vy;
            for y in min_y..=max_y {
                for x in min_x..=max_x {
                    let t = if length_squared > 1.0e-6 {
                        (((x as f32 - ax) * vx + (y as f32 - ay) * vy) / length_squared)
                            .clamp(0.0, 1.0)
                    } else {
                        0.0
                    };
                    let distance = ((x as f32 - (ax + vx * t)).powi(2)
                        + (y as f32 - (ay + vy * t)).powi(2))
                    .sqrt();
                    let coverage = if width_pixels < 1.0 {
                        width_pixels * (1.0 - distance).clamp(0.0, 1.0)
                    } else {
                        (width_pixels * 0.5 + 0.5 - distance).clamp(0.0, 1.0)
                    };
                    let index = y * target_size + x;
                    target[index] = target[index].max((coverage * 255.0).round() as u8);
                }
            }
        }
    }
}

fn blend_surface(pixel: &mut Rgba<u8>, color: [f32; 3], alpha: f32) {
    let alpha = alpha.clamp(0.0, 1.0);
    for channel in 0..3 {
        pixel[channel] = (pixel[channel] as f32 * (1.0 - alpha) + color[channel] * alpha)
            .clamp(0.0, 255.0) as u8;
    }
}

fn surface_hash(x: i32, y: i32, salt: u32) -> f32 {
    let mut value = (x as u32)
        .wrapping_mul(0x9e37_79b9)
        .wrapping_add((y as u32).wrapping_mul(0x85eb_ca6b))
        .wrapping_add(salt.wrapping_mul(0xc2b2_ae35));
    value ^= value >> 16;
    value = value.wrapping_mul(0x7feb_352d);
    value ^= value >> 15;
    value = value.wrapping_mul(0x846c_a68b);
    value ^= value >> 16;
    value as f32 / u32::MAX as f32
}

fn farm_parcel_spacing_km(world_x: f32, world_y: f32) -> f32 {
    let region_x = (world_x / 8.0).floor() as i32;
    let region_y = (world_y / 8.0).floor() as i32;
    let farming_system = surface_hash(region_x, region_y, 0x6a31);
    if farming_system < 0.28 {
        0.16 // small irrigated holdings, commonly 1--4 ha
    } else if farming_system < 0.78 {
        0.34 // mixed fields, commonly 5--18 ha
    } else {
        0.68 // mechanised fields, commonly 20--80 ha
    }
}

/// Returns nearest distance, second-nearest distance and stable parcel id.
fn farm_parcel(world_x: f32, world_y: f32) -> (f32, f32, i32, i32) {
    let warped_x = world_x + (world_y * 0.23).sin() * 0.31;
    let warped_y = world_y + (world_x * 0.19).sin() * 0.27;
    let spacing = farm_parcel_spacing_km(world_x, world_y);
    let cell_x = (warped_x / spacing).floor() as i32;
    let cell_y = (warped_y / spacing).floor() as i32;
    let mut nearest = (f32::INFINITY, 0_i32, 0_i32);
    let mut second_distance = f32::INFINITY;
    for candidate_y in cell_y - 2..=cell_y + 2 {
        for candidate_x in cell_x - 2..=cell_x + 2 {
            let seed_x =
                (candidate_x as f32 + 0.12 + surface_hash(candidate_x, candidate_y, 101) * 0.76)
                    * spacing;
            let seed_y =
                (candidate_y as f32 + 0.12 + surface_hash(candidate_x, candidate_y, 137) * 0.76)
                    * spacing;
            let distance = (warped_x - seed_x).hypot(warped_y - seed_y);
            if distance < nearest.0 {
                second_distance = nearest.0;
                nearest = (distance, candidate_x, candidate_y);
            } else if distance < second_distance {
                second_distance = distance;
            }
        }
    }
    (nearest.0, second_distance, nearest.1, nearest.2)
}

fn composite_world_surface(
    image: &mut RgbaImage,
    terrain: &TerrainData,
    infrastructure: &InfrastructureData,
) {
    let width = image.width().max(2);
    let height = image.height().max(2);
    let world_km = infrastructure.cultivated_land.grid.world_size_km;
    for output_y in 0..height {
        for output_x in 0..width {
            let source_x = output_x as usize * (terrain.size - 1) / (width as usize - 1);
            let source_y = output_y as usize * (terrain.size - 1) / (height as usize - 1);
            let index = source_y * terrain.size + source_x;
            let cultivated = infrastructure.cultivated_land.values[index];
            let urban = infrastructure.urban_land.values[index];
            let pixel = image.get_pixel_mut(output_x, output_y);

            if cultivated > 0.07 {
                let world_x = output_x as f32 / (width - 1) as f32 * world_km;
                let world_y = output_y as f32 / (height - 1) as f32 * world_km;
                let (nearest_distance, second_distance, parcel_x, parcel_y) =
                    farm_parcel(world_x, world_y);
                let crop = surface_hash(parcel_x, parcel_y, 19);
                let season = surface_hash(parcel_x, parcel_y, 43);
                let field_color = if crop < 0.22 {
                    [126.0 + season * 28.0, 116.0 + season * 24.0, 62.0]
                } else if crop < 0.55 {
                    [91.0 + season * 24.0, 126.0 + season * 31.0, 63.0]
                } else if crop < 0.80 {
                    [154.0 + season * 24.0, 145.0 + season * 22.0, 76.0]
                } else {
                    [113.0 + season * 18.0, 142.0 + season * 22.0, 85.0]
                };
                let boundary = second_distance - nearest_distance;
                let field_alpha = cultivated.powf(0.72) * 0.76;
                blend_surface(pixel, field_color, field_alpha);
                if boundary < 0.055 {
                    // Hedgerows, drainage ditches and unploughed parcel margins are among the most
                    // legible agricultural signals in satellite imagery.
                    let margin_color = if crop < 0.55 {
                        [54.0, 79.0, 43.0]
                    } else {
                        [82.0, 72.0, 44.0]
                    };
                    blend_surface(pixel, margin_color, cultivated * 0.74);
                }
            }

            if urban > 0.055 {
                // Only a ground tone. The streets, blocks and buildings of a town
                // are drawn from its real plan (`city::cityMass` on the client), so
                // painting an invented block grid here would contradict them and
                // show through wherever the two meet.
                blend_surface(pixel, [104.0, 100.0, 92.0], urban.powf(0.68) * 0.7);
            }
        }
    }

    let scale_x = (width - 1) as f32 / (terrain.size - 1) as f32;
    let scale_y = (height - 1) as f32 / (terrain.size - 1) as f32;
    let metres_per_pixel = world_km * 1000.0 / width.max(height) as f32;
    let world_km_for_roads = infrastructure.urban_land.grid.world_size_km;
    for (road, piece) in regional_road_pieces(infrastructure) {
        let width_metres = road.class.profile().carriageway_width_metres;
        let road_color = match road.class {
            infrastructure::RoadClass::Motorway => [145.0, 143.0, 136.0],
            infrastructure::RoadClass::Arterial => [138.0, 136.0, 129.0],
            infrastructure::RoadClass::Collector => [129.0, 127.0, 120.0],
            infrastructure::RoadClass::Local => [124.0, 122.0, 115.0],
            infrastructure::RoadClass::Rural => [118.0, 109.0, 91.0],
        };
        let width_pixels = width_metres / metres_per_pixel;
        let mut centreline: Vec<(f32, f32)> = piece
            .iter()
            .map(|point| {
                (
                    point[0] / world_km_for_roads * (terrain.size - 1) as f32 * scale_x,
                    point[1] / world_km_for_roads * (terrain.size - 1) as f32 * scale_y,
                )
            })
            .collect();
        for _ in 0..3 {
            if centreline.len() < 3 {
                break;
            }
            let mut refined = Vec::with_capacity(centreline.len() * 2);
            refined.push(centreline[0]);
            for points in centreline.windows(2) {
                refined.push((
                    points[0].0 * 0.75 + points[1].0 * 0.25,
                    points[0].1 * 0.75 + points[1].1 * 0.25,
                ));
                refined.push((
                    points[0].0 * 0.25 + points[1].0 * 0.75,
                    points[0].1 * 0.25 + points[1].1 * 0.75,
                ));
            }
            refined.push(*centreline.last().unwrap());
            centreline = refined;
        }
        for points in centreline.windows(2) {
            let from = (points[0].0.round() as i32, points[0].1.round() as i32);
            let to = (points[1].0.round() as i32, points[1].1.round() as i32);
            if width_pixels < 1.0 {
                draw_line_alpha(image, from, to, road_color, width_pixels * 0.72);
            } else {
                let radius = (width_pixels * 0.5).floor().max(0.0) as i32;
                draw_line_width(
                    image,
                    from,
                    to,
                    radius,
                    Rgba([
                        road_color[0] as u8,
                        road_color[1] as u8,
                        road_color[2] as u8,
                        255,
                    ]),
                );
            }
        }
    }
    paint_transport(image, terrain.size, infrastructure, metres_per_pixel);
}

/// Railways and the airfield in the satellite view: the line unbroken through
/// towns, the paved areas of the airport in their real size.
fn paint_transport(
    image: &mut RgbaImage,
    terrain_size: usize,
    infrastructure: &InfrastructureData,
    metres_per_pixel: f32,
) {
    let _ = terrain_size;
    let world_km = infrastructure.urban_land.grid.world_size_km;
    let (w, h) = (image.width().max(2), image.height().max(2));
    let to_px = |x_km: f32, y_km: f32| {
        (
            x_km / world_km * (w - 1) as f32,
            y_km / world_km * (h - 1) as f32,
        )
    };
    for rw in &infrastructure.railways {
        // Ballast and formation read as a thin pale-grey line; the width is
        // physical (12 m) and the coverage alpha keeps it from vanishing.
        let width_px = rw.kind.limits().formation_width_m / metres_per_pixel;
        for pair in rw.points.windows(2) {
            let a = to_px(pair[0].x_km, pair[0].y_km);
            let b = to_px(pair[1].x_km, pair[1].y_km);
            let colour = if matches!(
                pair[0].ground,
                urban::RailGround::Viaduct | urban::RailGround::Bridge
            ) {
                [92.0, 90.0, 86.0]
            } else {
                [62.0, 58.0, 52.0]
            };
            draw_line_alpha(
                image,
                (a.0.round() as i32, a.1.round() as i32),
                (b.0.round() as i32, b.1.round() as i32),
                colour,
                (width_px * 1.2).clamp(0.8, 1.0),
            );
        }
    }
    if let Some(airport) = &infrastructure.airport {
        let plan = &airport.plan;
        let half_diag = plan
            .platform
            .x1
            .hypot(plan.platform.z1.max(-plan.platform.z0))
            / 1000.0;
        let (cx, cy) = to_px(plan.centre.x_km, plan.centre.y_km);
        let span = (half_diag / world_km * (w - 1) as f32).ceil() as i32 + 2;
        let mut paint = |rect: (f32, f32, f32, f32), colour: [f32; 3], alpha: f32, grow: f32| {
            for py in (cy as i32 - span).max(0)..=(cy as i32 + span).min(h as i32 - 1) {
                for px in (cx as i32 - span).max(0)..=(cx as i32 + span).min(w as i32 - 1) {
                    let km = urban::Point {
                        x_km: px as f32 / (w - 1) as f32 * world_km,
                        y_km: py as f32 / (h - 1) as f32 * world_km,
                    };
                    let [x, z] = plan.to_local(km);
                    if x >= rect.0 - grow
                        && x <= rect.1 + grow
                        && z >= rect.2 - grow
                        && z <= rect.3 + grow
                    {
                        blend_surface(image.get_pixel_mut(px as u32, py as u32), colour, alpha);
                    }
                }
            }
        };
        let px_m = metres_per_pixel * 0.5;
        let l = plan.runway_length_m * 0.5;
        // Graded land, apron, taxiway, runway (drawn at least one pixel wide).
        paint(
            (
                plan.platform.x0,
                plan.platform.x1,
                plan.platform.z0,
                plan.platform.z1,
            ),
            [128.0, 140.0, 96.0],
            0.55,
            0.0,
        );
        paint(
            (plan.apron.x0, plan.apron.x1, plan.apron.z0, plan.apron.z1),
            [158.0, 156.0, 150.0],
            0.95,
            px_m,
        );
        paint(
            (
                -l + 60.0,
                l - 60.0,
                plan.taxiway_z - plan.taxiway_width_m * 0.5,
                plan.taxiway_z + plan.taxiway_width_m * 0.5,
            ),
            [96.0, 96.0, 98.0],
            0.95,
            px_m,
        );
        paint(
            (-l, l, -plan.paved_width_m * 0.5, plan.paved_width_m * 0.5),
            [74.0, 74.0, 78.0],
            1.0,
            px_m,
        );
        paint(
            (-l + 30.0, l - 30.0, -0.9, 0.9),
            [236.0, 236.0, 230.0],
            0.9,
            px_m * 0.5,
        );
        for link in &plan.links {
            let steps = 12;
            for k in 0..=steps {
                let t = k as f32 / steps as f32;
                let x = link.from[0] + (link.to[0] - link.from[0]) * t;
                let z = link.from[1] + (link.to[1] - link.from[1]) * t;
                paint(
                    (x, x, z, z),
                    [96.0, 96.0, 98.0],
                    0.95,
                    plan.taxiway_width_m * 0.5,
                );
            }
        }
        paint(
            (
                plan.terminal.x0,
                plan.terminal.x1,
                plan.terminal.z0,
                plan.terminal.z1,
            ),
            [205.0, 205.0, 200.0],
            1.0,
            0.0,
        );
        paint(
            (
                plan.car_park.x0,
                plan.car_park.x1,
                plan.car_park.z0,
                plan.car_park.z1,
            ),
            [110.0, 110.0, 112.0],
            0.9,
            0.0,
        );
        let access: Vec<(f32, f32)> = airport
            .access_path_km
            .iter()
            .map(|p| to_px(p[0], p[1]))
            .collect();
        for pair in access.windows(2) {
            draw_line_alpha(
                image,
                (pair[0].0.round() as i32, pair[0].1.round() as i32),
                (pair[1].0.round() as i32, pair[1].1.round() as i32),
                [148.0, 146.0, 138.0],
                0.9,
            );
        }
    }
}

fn infrastructure_image(
    terrain: &TerrainData,
    data: &InfrastructureData,
    size: usize,
) -> RgbaImage {
    let mut image = analysis_image(terrain, size, |index| {
        let farms = data.cultivated_land.values[index];
        let hazard = data.hazard.values[index];
        let urban = data.urban_land.values[index];
        [
            (22.0 + farms * 126.0 + hazard * 72.0 + urban * 92.0) as u8,
            (28.0 + farms * 105.0 + urban * 78.0) as u8,
            (30.0 + hazard * 28.0 + urban * 72.0) as u8,
        ]
    });
    let scale = (size - 1) as f32 / (terrain.size - 1) as f32;
    for road in &data.roads {
        let color = match road.class {
            infrastructure::RoadClass::Motorway => Rgba([250, 220, 92, 255]),
            infrastructure::RoadClass::Arterial => Rgba([239, 190, 78, 255]),
            infrastructure::RoadClass::Collector => Rgba([222, 157, 70, 255]),
            infrastructure::RoadClass::Local => Rgba([205, 139, 69, 255]),
            infrastructure::RoadClass::Rural => Rgba([181, 124, 76, 255]),
        };
        for points in road.path.windows(2) {
            let from = (
                (points[0].x as f32 * scale).round() as i32,
                (points[0].y as f32 * scale).round() as i32,
            );
            let to = (
                (points[1].x as f32 * scale).round() as i32,
                (points[1].y as f32 * scale).round() as i32,
            );
            draw_line(&mut image, from, to, color);
        }
    }
    for settlement in &data.settlements {
        let cx = (settlement.location.x as f32 * scale).round() as i32;
        let cy = (settlement.location.y as f32 * scale).round() as i32;
        let radius = match settlement.class {
            infrastructure::SettlementClass::RegionalCentre => 5,
            infrastructure::SettlementClass::Town => 4,
            infrastructure::SettlementClass::Village => 3,
        };
        for y in -radius..=radius {
            for x in -radius..=radius {
                if x * x + y * y <= radius * radius {
                    let xx = cx + x;
                    let yy = cy + y;
                    if xx >= 0 && yy >= 0 && xx < size as i32 && yy < size as i32 {
                        image.put_pixel(xx as u32, yy as u32, Rgba([236, 244, 226, 255]));
                    }
                }
            }
        }
    }
    image
}

fn analysis_previews(
    terrain: &TerrainData,
    infrastructure: &InfrastructureData,
) -> Result<AnalysisPreviews, String> {
    let size = 512_usize.min(terrain.size);
    let max_flow = terrain.flow.iter().copied().fold(1.0_f32, f32::max);
    let flow_log = max_flow.ln_1p();
    let discharge = analysis_image(terrain, size, |index| {
        let value = (terrain.flow[index].ln_1p() / flow_log).clamp(0.0, 1.0);
        [
            (8.0 + value * 42.0) as u8,
            (14.0 + value * 166.0) as u8,
            (22.0 + value * 233.0) as u8,
        ]
    });
    let lake = analysis_image(terrain, size, |index| {
        let value = terrain.lake[index].clamp(0.0, 1.0);
        [
            (10.0 + value * 35.0) as u8,
            (18.0 + value * 135.0) as u8,
            (24.0 + value * 225.0) as u8,
        ]
    });
    let wetland = analysis_image(terrain, size, |index| {
        let value = terrain.wetland[index].clamp(0.0, 1.0);
        [
            (13.0 + value * 76.0) as u8,
            (18.0 + value * 183.0) as u8,
            (20.0 + value * 113.0) as u8,
        ]
    });
    let floodplain = analysis_image(terrain, size, |index| {
        let value = terrain.floodplain[index].clamp(0.0, 1.0);
        [
            (15.0 + value * 214.0) as u8,
            (18.0 + value * 169.0) as u8,
            (20.0 + value * 48.0) as u8,
        ]
    });
    let basin = analysis_image(terrain, size, |index| {
        let id = terrain.basin_id[index];
        let hash = id.wrapping_mul(0x9e37_79b9);
        [
            45 + ((hash >> 16) & 127) as u8,
            45 + ((hash >> 8) & 127) as u8,
            45 + (hash & 127) as u8,
        ]
    });
    let river_order = analysis_image(terrain, size, |index| {
        let value = terrain.river_order[index].min(8) as f32 / 8.0;
        [
            (12.0 + value * 48.0) as u8,
            (17.0 + value * 186.0) as u8,
            (22.0 + value * 229.0) as u8,
        ]
    });
    let geology = analysis_image(terrain, size, |index| {
        let base: [f32; 3] = match terrain.lithology[index] {
            terrain_core::geology::Lithology::Shale => [82.0, 77.0, 69.0],
            terrain_core::geology::Lithology::Sandstone => [174.0, 137.0, 91.0],
            terrain_core::geology::Lithology::Limestone => [190.0, 187.0, 165.0],
            terrain_core::geology::Lithology::Granite => [151.0, 142.0, 137.0],
            terrain_core::geology::Lithology::Basalt => [58.0, 66.0, 70.0],
            terrain_core::geology::Lithology::Metamorphic => [112.0, 106.0, 104.0],
        };
        let within_bed = terrain.stratigraphic_phase[index].rem_euclid(1.0);
        let contact_distance = within_bed.min(1.0 - within_bed);
        let contact = (1.0 - (contact_distance / 0.075).clamp(0.0, 1.0)) * 0.22;
        let fault = terrain.fracture_intensity[index] * 0.18;
        let tone = 1.0 - contact - fault;
        [
            (base[0] * tone) as u8,
            (base[1] * tone) as u8,
            (base[2] * tone) as u8,
        ]
    });
    let soil_depth = analysis_image(terrain, size, |index| {
        let value = terrain.soil_depth[index].clamp(0.0, 1.0);
        [
            (53.0 + value * 92.0) as u8,
            (43.0 + value * 105.0) as u8,
            (35.0 + value * 42.0) as u8,
        ]
    });
    let land_cover = analysis_image(terrain, size, |index| {
        if terrain.water[index] > 0.35 {
            return [25, 88, 125];
        }
        if terrain.snow[index] > 0.45 {
            return [220, 232, 234];
        }
        let covers = [
            (terrain.forest[index], [28, 92, 48]),
            (terrain.grassland[index], [125, 158, 66]),
            (terrain.shrubland[index], [158, 139, 69]),
            (terrain.bare_ground[index], [142, 124, 106]),
            (terrain.sediment[index], [204, 174, 105]),
        ];
        covers
            .into_iter()
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, color)| color)
            .unwrap_or([45, 48, 45])
    });
    let travel_cost = analysis_image(terrain, size, |index| {
        let value = infrastructure.travel_cost.values[index];
        [
            (24.0 + value * 218.0) as u8,
            (35.0 + (1.0 - value) * 155.0) as u8,
            (31.0 + (1.0 - value) * 72.0) as u8,
        ]
    });
    let hazard = analysis_image(terrain, size, |index| {
        let value = infrastructure.hazard.values[index];
        [
            (24.0 + value * 224.0) as u8,
            (26.0 + value * 69.0) as u8,
            (31.0 + value * 35.0) as u8,
        ]
    });
    let settlement_suitability = analysis_image(terrain, size, |index| {
        let value = infrastructure.settlement_suitability.values[index];
        [
            (20.0 + value * 112.0) as u8,
            (27.0 + value * 211.0) as u8,
            (32.0 + value * 93.0) as u8,
        ]
    });
    let agricultural_suitability = analysis_image(terrain, size, |index| {
        let value = infrastructure.agricultural_suitability.values[index];
        [
            (27.0 + value * 190.0) as u8,
            (29.0 + value * 180.0) as u8,
            (29.0 + value * 45.0) as u8,
        ]
    });
    let cultivated_land = analysis_image(terrain, size, |index| {
        let value = infrastructure.cultivated_land.values[index];
        [
            (27.0 + value * 190.0) as u8,
            (31.0 + value * 154.0) as u8,
            (29.0 + value * 58.0) as u8,
        ]
    });
    let urban_land = analysis_image(terrain, size, |index| {
        let value = infrastructure.urban_land.values[index];
        [
            (30.0 + value * 205.0) as u8,
            (32.0 + value * 188.0) as u8,
            (35.0 + value * 157.0) as u8,
        ]
    });
    let infrastructure_map = infrastructure_image(terrain, infrastructure, size);
    Ok(AnalysisPreviews {
        discharge: image_data_url(&discharge)?,
        lake: image_data_url(&lake)?,
        wetland: image_data_url(&wetland)?,
        floodplain: image_data_url(&floodplain)?,
        basin: image_data_url(&basin)?,
        river_order: image_data_url(&river_order)?,
        geology: image_data_url(&geology)?,
        soil_depth: image_data_url(&soil_depth)?,
        land_cover: image_data_url(&land_cover)?,
        travel_cost: image_data_url(&travel_cost)?,
        hazard: image_data_url(&hazard)?,
        settlement_suitability: image_data_url(&settlement_suitability)?,
        agricultural_suitability: image_data_url(&agricultural_suitability)?,
        urban_land: image_data_url(&urban_land)?,
        cultivated_land: image_data_url(&cultivated_land)?,
        infrastructure: image_data_url(&infrastructure_map)?,
    })
}

/// The cities of the most recent generation: their *plans* (all of them, cheap),
/// and the scenes built so far (only the ones something has asked to draw).
///
/// A scene is tens of megabytes of vertex buffers, textures and a traffic fleet,
/// so none is built when the world is generated. The first request for a city
/// builds it from its plan, on a worker thread, and caches it. It is a pure
/// function of the plan, so a city built later (or after the cache is dropped and
/// rebuilt) is the same city.
struct CityWorld {
    plans: Vec<(
        infrastructure::SettlementClass,
        std::sync::Arc<urban::ModernCity>,
    )>,
    scenes: std::collections::HashMap<usize, std::sync::Arc<city_scene::CityScene>>,
    /// Square tiles of a city's plan, by city index and tile column and row.
    tiles: std::collections::HashMap<(usize, i32, i32), std::sync::Arc<city_scene::CityScene>>,
    /// Each city's street network, derived once on its first tile and cut for
    /// every tile after (`city_scene::build_city_scene_tile`), so neighbouring
    /// tiles share every junction and deck exactly.
    networks: Vec<std::sync::Arc<std::sync::OnceLock<city_scene::Network>>>,
}

/// Side of one streamed tile, in city-local metres. A tile holds about a hundred
/// buildings, which is what the detail budget is sized for.
const CITY_TILE_M: f32 = 500.0;

/// Whether built scenes and tiles are kept for the next request. They are
/// rebuilt identically from the plan, so this is a time/memory trade: the desktop
/// keeps them; the browser module cannot, because a wasm32 heap never shrinks and
/// tops out at 4 GiB, while the largest city's scene alone is hundreds of MB.
const KEEP_BUILT_GEOMETRY: bool = cfg!(not(target_arch = "wasm32"));

static CITY_WORLD: std::sync::Mutex<Option<CityWorld>> = std::sync::Mutex::new(None);

fn install_city_plans(infrastructure: &InfrastructureData) {
    let plans = infrastructure
        .settlements
        .iter()
        .zip(infrastructure.modern_cities.iter())
        .map(|(settlement, city)| (settlement.class, std::sync::Arc::new(city.clone())))
        .collect::<Vec<_>>();
    *CITY_WORLD.lock().unwrap_or_else(|error| error.into_inner()) = Some(CityWorld {
        networks: (0..plans.len()).map(|_| Default::default()).collect(),
        plans,
        scenes: std::collections::HashMap::new(),
        tiles: std::collections::HashMap::new(),
    });
}

/// The budget for a whole-city scene. In the browser module the largest city's
/// full scene needs about 3.8 GB of wasm heap (the 32-bit limit is 4 GiB), so
/// there it is built at the size of a town's; tiles, which are what the streamed
/// detail is made of, keep the full budget.
fn whole_scene_budget(class: infrastructure::SettlementClass) -> city_scene::SceneBudget {
    let mut budget = infrastructure::scene_budget(class);
    if cfg!(target_arch = "wasm32") {
        budget.max_buildings = budget.max_buildings.min(1600);
        budget.max_trees = budget.max_trees.min(1400);
    }
    budget
}

/// The finished scene of one city, building it on the first request.
pub fn ensure_city_scene(index: usize) -> Result<std::sync::Arc<city_scene::CityScene>, String> {
    let (class, city) = {
        let guard = CITY_WORLD
            .lock()
            .map_err(|_| "the city cache is poisoned")?;
        let world = guard
            .as_ref()
            .ok_or_else(|| "no cities: generate the world first".to_owned())?;
        if let Some(scene) = world.scenes.get(&index) {
            return Ok(scene.clone());
        }
        let (class, city) = world
            .plans
            .get(index)
            .ok_or_else(|| format!("city {index} does not exist ({} cities)", world.plans.len()))?;
        (*class, city.clone())
    };
    let scene = city_scene::build_city_scene(&city, whole_scene_budget(class));
    // The traffic fleet runs on the same lane graph the road surface was drawn
    // from, so it is built here, with the scene it belongs to.
    let network = city_scene::network::derive(
        &city.nodes,
        &city.sd_roads,
        &city.hd_roads,
        city.frame,
        city_scene::JunctionSpec::default(),
        city.seed,
    );
    let sim = city_scene::traffic::simulate(&network, scene.signals.clone(), city.seed, 44);
    let scene = std::sync::Arc::new(scene);
    if KEEP_BUILT_GEOMETRY {
        let mut guard = CITY_WORLD
            .lock()
            .map_err(|_| "the city cache is poisoned")?;
        if let Some(world) = guard.as_mut() {
            // A concurrent request may have built it first; keep that one.
            world.scenes.entry(index).or_insert_with(|| scene.clone());
        }
    }
    if let Ok(mut slot) = TRAFFIC.lock() {
        if let Some(world) = slot.as_mut() {
            if let Some(entry) = world.get_mut(index) {
                *entry = sim;
            }
        }
    }
    Ok(scene)
}

/// One city's finished scene as the binary container
/// (`city_scene::scene::encode_binary`): vertex buffers, prototypes, textures,
/// signals and a traffic state, built on first request.
///
/// Fails with a clear message rather than an empty scene when asked before a
/// generation has run, so a caller cannot mistake "not generated yet" for "this
/// city is empty".
pub fn city_scene_bytes(index: usize) -> Result<Vec<u8>, String> {
    let scene = ensure_city_scene(index)?;
    city_scene::scene::encode_binary(&scene)
}

/// One square tile of a city's detail, built on the first request and kept after.
/// Tiles share the city's frame, so the host places every tile of a city with the
/// same transform. Traffic is not in a tile yet.
pub fn ensure_city_tile(
    index: usize,
    column: i32,
    row: i32,
) -> Result<std::sync::Arc<city_scene::CityScene>, String> {
    let (class, city, network) = {
        let guard = CITY_WORLD
            .lock()
            .map_err(|_| "the city cache is poisoned")?;
        let world = guard
            .as_ref()
            .ok_or_else(|| "no cities: generate the world first".to_owned())?;
        if let Some(tile) = world.tiles.get(&(index, column, row)) {
            return Ok(tile.clone());
        }
        let (class, city) = world
            .plans
            .get(index)
            .ok_or_else(|| format!("city {index} does not exist ({} cities)", world.plans.len()))?;
        (*class, city.clone(), world.networks[index].clone())
    };
    let min = [column as f32 * CITY_TILE_M, row as f32 * CITY_TILE_M];
    let max = [min[0] + CITY_TILE_M, min[1] + CITY_TILE_M];
    let network = network.get_or_init(|| city_scene::derive_city(&city));
    let mut budget = infrastructure::scene_budget(class);
    // The shared texture set is not part of a tile (see `city_tile_bytes`).
    budget.standard_textures = false;
    let scene = std::sync::Arc::new(city_scene::build_city_scene_tile(
        &city, network, min, max, budget,
    ));
    if KEEP_BUILT_GEOMETRY {
        let mut guard = CITY_WORLD
            .lock()
            .map_err(|_| "the city cache is poisoned")?;
        if let Some(world) = guard.as_mut() {
            // A concurrent request may have built it first; keep that one.
            world
                .tiles
                .entry((index, column, row))
                .or_insert_with(|| scene.clone());
        }
    }
    Ok(scene)
}

/// One tile of a city's detail in the binary container.
///
/// A tile carries its own textures only (the facade table); the standard set, about
/// 50 MB of pixels identical for every tile of a city, is attached when
/// `with_textures` is set, which the host does once per city and then reuses.
pub fn city_tile_bytes(
    index: usize,
    column: i32,
    row: i32,
    with_textures: bool,
) -> Result<Vec<u8>, String> {
    let scene = ensure_city_tile(index, column, row)?;
    if !with_textures {
        return city_scene::scene::encode_binary(&scene);
    }
    let (class, city) = {
        let guard = CITY_WORLD
            .lock()
            .map_err(|_| "the city cache is poisoned")?;
        let world = guard
            .as_ref()
            .ok_or_else(|| "no cities: generate the world first".to_owned())?;
        let (class, city) = world
            .plans
            .get(index)
            .ok_or_else(|| format!("city {index} does not exist"))?;
        (*class, city.clone())
    };
    let textures =
        city_scene::scene::standard_textures(&city.climate, &infrastructure::scene_budget(class));
    city_scene::scene::encode_binary_with(&scene, &textures)
}

/// Generate a world and install what the later calls read: the traffic slots and
/// the city plans. Only the plans are kept; a scene is built the first time
/// something asks for that city.
pub fn generate_world(
    config: SimulationConfig,
    progress: &dyn Fn(f32, &str),
) -> Result<GenerationResult, String> {
    let (result, infrastructure) = build_payload(config, progress)?;
    install_traffic(&infrastructure);
    install_city_plans(&infrastructure);
    Ok(result)
}

/// Pure payload assembly shared by the desktop command and headless render
/// fixtures: terrain → infrastructure → satellite composites → the JSON the
/// renderer consumes.  `progress` receives (fraction, stage) updates.
///
/// The infrastructure is returned alongside because the desktop command needs
/// the live traffic fleets that hang off it; regenerating it here would mean
/// running the whole settlement pass twice.
pub fn build_payload(
    config: SimulationConfig,
    progress: &dyn Fn(f32, &str),
) -> Result<(GenerationResult, InfrastructureData), String> {
    let started = Clock::now();
    let terrain = generate(&config, |value, stage| progress(value, stage))
        .map_err(|error| error.to_string())?;
    let stats = terrain.stats.clone();
    progress(0.90, "计算聚落、农田与道路网络");
    let infrastructure =
        generate_infrastructure(&terrain, &config).map_err(|error| error.to_string())?;
    let infrastructure_summary = InfrastructureSummary {
        settlements: infrastructure.settlements.len(),
        roads: infrastructure.roads.len(),
        bridges: infrastructure
            .crossings
            .iter()
            .filter(|crossing| crossing.kind == CrossingKind::Bridge)
            .count(),
        tunnels: infrastructure
            .crossings
            .iter()
            .filter(|crossing| crossing.kind == CrossingKind::Tunnel)
            .count(),
    };
    let analysis_previews = analysis_previews(&terrain, &infrastructure)?;
    let mesh_size = 512_usize.min(terrain.size);
    // Settlement footprints, then level the mesh under them and keep plants
    // out of them: the city is built on a flat frame, so terrain generation
    // (not the renderer) makes the ground agree with it.
    let city_sites: Vec<terrain_core::sites::CitySite> = infrastructure
        .modern_cities
        .iter()
        .filter_map(|city| {
            terrain_core::sites::site_from_points(
                city.nodes
                    .iter()
                    .map(|node| (node.point.x_km, node.point.y_km)),
            )
        })
        .collect();
    let mut mesh_heights = downsample_height(&terrain, mesh_size);
    terrain_core::sites::flatten_heights(
        &mut mesh_heights,
        mesh_size,
        config.world_size_km,
        &city_sites,
    );
    if let Some(airport) = &infrastructure.airport {
        airport.level_heights(&mut mesh_heights, mesh_size, config.world_size_km);
    }
    let height_bytes: Vec<u8> = mesh_heights
        .into_iter()
        .flat_map(f32::to_le_bytes)
        .collect();
    let mut forest_bytes = Vec::with_capacity(mesh_size * mesh_size);
    for y in 0..mesh_size {
        for x in 0..mesh_size {
            let sx = x * (terrain.size - 1) / (mesh_size - 1);
            let sy = y * (terrain.size - 1) / (mesh_size - 1);
            forest_bytes
                .push((terrain.forest[sy * terrain.size + sx].clamp(0.0, 1.0) * 255.0) as u8);
        }
    }
    let mut vegetation_exclusion_bytes = vegetation_exclusion_mask(&infrastructure, mesh_size);
    terrain_core::sites::exclude_vegetation(
        &mut vegetation_exclusion_bytes,
        mesh_size,
        config.world_size_km,
        &city_sites,
    );
    let (urban_bytes, cultivated_bytes, crop_bytes, road_bytes) =
        infrastructure_surface_masks(&infrastructure, mesh_size);
    // Ground the shader may paint procedurally: everything but built-up land,
    // fields and roads (kept as baked) and water.
    let built: Vec<u8> = (0..mesh_size * mesh_size)
        .map(|i| urban_bytes[i].max(cultivated_bytes[i]).max(road_bytes[i]))
        .collect();
    let material_bytes = terrain_core::material_control_map(&terrain, mesh_size, Some(&built));
    let max_flow = terrain.flow.iter().copied().fold(1.0_f32, f32::max);
    let max_flow_log = max_flow.ln_1p();
    let mut water_height_bytes = Vec::with_capacity(mesh_size * mesh_size * 4);
    for y in 0..mesh_size {
        for x in 0..mesh_size {
            let sx = x * (terrain.size - 1) / (mesh_size - 1);
            let sy = y * (terrain.size - 1) / (mesh_size - 1);
            let index = sy * terrain.size + sx;
            let open_ocean = terrain.height[index] < 58.0;
            let lake = terrain.lake[index] > 0.05;
            let surface_height = if open_ocean {
                58.0
            } else if lake {
                terrain.filled_height[index]
            } else {
                terrain.height[index] + 0.35
            };
            water_height_bytes.extend_from_slice(&surface_height.to_le_bytes());
        }
    }
    let water_data_size = 512_usize.min(terrain.size);
    let mut water_mask_bytes = Vec::with_capacity(water_data_size * water_data_size);
    let mut water_kind_bytes = Vec::with_capacity(water_data_size * water_data_size);
    let mut flow_direction_bytes = Vec::with_capacity(water_data_size * water_data_size * 2);
    let mut flow_strength_bytes = Vec::with_capacity(water_data_size * water_data_size);
    for y in 0..water_data_size {
        for x in 0..water_data_size {
            let sx = x * (terrain.size - 1) / (water_data_size - 1);
            let sy = y * (terrain.size - 1) / (water_data_size - 1);
            let index = sy * terrain.size + sx;
            let open_ocean = terrain.height[index] < 58.0;
            let lake = terrain.lake[index] > 0.05;
            water_mask_bytes.push((terrain.water[index].clamp(0.0, 1.0) * 255.0) as u8);
            water_kind_bytes.push(if open_ocean {
                255
            } else if lake {
                128
            } else {
                0
            });
            flow_direction_bytes
                .push(((terrain.flow_direction_x[index].clamp(-1.0, 1.0) * 127.0) as i8) as u8);
            flow_direction_bytes
                .push(((terrain.flow_direction_y[index].clamp(-1.0, 1.0) * 127.0) as i8) as u8);
            flow_strength_bytes
                .push(((terrain.flow[index].ln_1p() / max_flow_log).clamp(0.0, 1.0) * 255.0) as u8);
        }
    }
    let preview_size = 1024_usize.min(config.grid_size.max(512));
    let mut image = render_satellite(&terrain, &config, preview_size, |value, stage| {
        progress(value, stage)
    })
    .map_err(|error| error.to_string())?;
    composite_world_surface(&mut image, &terrain, &infrastructure);
    let mut png = Cursor::new(Vec::new());
    image
        .write_to(&mut png, ImageFormat::Png)
        .map_err(|error| error.to_string())?;
    progress(1.0, "卫星影像生成完成");
    let result = GenerationResult {
        preview_data_url: format!(
            "data:image/png;base64,{}",
            STANDARD.encode(png.into_inner())
        ),
        width: image.width(),
        height: image.height(),
        world_size_km: config.world_size_km,
        elapsed_ms: started.elapsed().as_millis(),
        stats,
        mesh_size,
        water_data_size,
        height_data_base64: STANDARD.encode(height_bytes),
        forest_data_base64: STANDARD.encode(forest_bytes),
        material_data_base64: STANDARD.encode(material_bytes),
        vegetation_exclusion_data_base64: STANDARD.encode(vegetation_exclusion_bytes),
        urban_data_base64: STANDARD.encode(urban_bytes),
        cultivated_data_base64: STANDARD.encode(cultivated_bytes),
        crop_data_base64: STANDARD.encode(crop_bytes),
        road_data_base64: STANDARD.encode(road_bytes),
        roads: render_roads(&infrastructure),
        railways: render_railways(&infrastructure),
        rail_lines: render_rail_lines(&infrastructure),
        airport: render_airport(&infrastructure),
        cities: serde_json::to_value(&infrastructure.cities).map_err(|error| error.to_string())?,
        city_sites,
        far_trees: city_scene::trees::far_tree_payload(),
        modern_cities: {
            let mut cities = serde_json::to_value(&infrastructure.modern_cities)
                .map_err(|error| error.to_string())?;
            // The far form of each building, read off the facade grammar the
            // detail is built from, so the merged mass and the detail agree.
            city_scene::buildings::far::attach_far_looks(
                &mut cities,
                &infrastructure.modern_cities,
            );
            cities
        },
        // The city scenes are **not** part of this payload. They are tens of
        // megabytes of base64 vertex buffers per city, and a three-city world
        // serialises to several hundred megabytes of JSON. Handing that to a
        // webview that does not read it kills the webview, so `city_scene`
        // serves one city on demand instead. See `generate_terrain`.
        vegetation_prototypes: serde_json::to_value(procedural::standard_prototype_set(2))
            .map_err(|error| error.to_string())?,
        material_textures: serde_json::Value::Array(
            procedural::standard_texture_set(256)
                .into_iter()
                .map(|texture| {
                    serde_json::json!({
                        "name": texture.name,
                        "width": texture.width,
                        "height": texture.height,
                        "data": STANDARD.encode(&texture.rgba),
                    })
                })
                .collect(),
        ),
        water_height_data_base64: STANDARD.encode(water_height_bytes),
        water_mask_base64: STANDARD.encode(water_mask_bytes),
        water_kind_base64: STANDARD.encode(water_kind_bytes),
        flow_direction_base64: STANDARD.encode(flow_direction_bytes),
        flow_strength_base64: STANDARD.encode(flow_strength_bytes),
        analysis_previews,
        infrastructure_summary,
    };
    Ok((result, infrastructure))
}

/// The payload on its own, for callers that do not need the live traffic
/// fleets (headless render fixtures, project export).
pub fn build_generation_result(
    config: SimulationConfig,
    progress: &dyn Fn(f32, &str),
) -> Result<GenerationResult, String> {
    build_payload(config, progress).map(|(result, _)| result)
}

/// A satellite orthophoto of the world for `config`, `output_size` pixels square,
/// with the roads, fields and towns composited on. `progress` runs 0..1.
pub fn render_export(
    config: &SimulationConfig,
    output_size: usize,
    progress: &dyn Fn(f32, &str),
) -> Result<RgbaImage, String> {
    let terrain = generate(config, |p, stage| progress(p * 0.82, stage))
        .map_err(|error| error.to_string())?;
    let infrastructure =
        generate_infrastructure(&terrain, config).map_err(|error| error.to_string())?;
    let mut image = render_satellite(&terrain, config, output_size, |p, stage| {
        progress(0.82 + (p - 0.90).max(0.0) * 1.8, stage)
    })
    .map_err(|error| error.to_string())?;
    composite_world_surface(&mut image, &terrain, &infrastructure);
    progress(1.0, "高分辨率影像导出完成");
    Ok(image)
}

/// The project file's contents for `project`, or why it cannot be saved.
pub fn project_to_bytes(project: &ProjectDocument) -> Result<Vec<u8>, String> {
    if project.schema_version != 1 {
        return Err("unsupported project schema version".to_owned());
    }
    serde_json::to_vec_pretty(project).map_err(|error| error.to_string())
}

/// A project read from a file's contents.
pub fn project_from_bytes(bytes: &[u8]) -> Result<ProjectDocument, String> {
    let project: ProjectDocument =
        serde_json::from_slice(bytes).map_err(|error| error.to_string())?;
    if project.schema_version != 1 {
        return Err(format!(
            "unsupported project schema version: {}",
            project.schema_version
        ));
    }
    Ok(project)
}

/// Live traffic state, kept out of the serialised payload and stepped by the
/// renderer through a command.
///
/// The simulation lives here rather than in the browser because its routes are
/// derived from the same lane and connector graph the road surface was drawn
/// from.  A renderer-side copy would have to rebuild that graph from geometry
/// and would eventually disagree with the paint on the road.
static TRAFFIC: std::sync::Mutex<Option<Vec<Option<city_scene::traffic::TrafficSim>>>> =
    std::sync::Mutex::new(None);

/// Reset the traffic fleets: one empty slot per city, filled when that city's
/// scene is built (the fleet needs the scene's signal rigs).
pub fn install_traffic(infrastructure: &InfrastructureData) {
    let world: Vec<Option<city_scene::traffic::TrafficSim>> =
        infrastructure.modern_cities.iter().map(|_| None).collect();
    if let Ok(mut slot) = TRAFFIC.lock() {
        *slot = Some(world);
    }
}

/// Advance one city's traffic by `dt` seconds and return the new poses and
/// signal aspects.
///
/// The renderer calls this a few times a second rather than every frame: a
/// round trip per frame is wasteful, and 20 Hz with client-side interpolation
/// between samples is indistinguishable at 60 fps.
pub fn traffic_step(city: usize, dt: f32) -> Result<serde_json::Value, String> {
    let mut slot = TRAFFIC
        .lock()
        .map_err(|_| "traffic state is poisoned".to_string())?;
    let Some(world) = slot.as_mut() else {
        return Err("no traffic has been generated yet".into());
    };
    let Some(Some(sim)) = world.get_mut(city) else {
        return Err(format!("city {city} has no traffic"));
    };
    let state = sim.step(dt);
    serde_json::to_value(state).map_err(|error| error.to_string())
}

/// Total vehicle count per city, for the renderer's capacity check.
pub fn traffic_capacities() -> Vec<usize> {
    TRAFFIC
        .lock()
        .ok()
        .and_then(|slot| {
            slot.as_ref().map(|world| {
                world
                    .iter()
                    .map(|sim| sim.as_ref().map(|sim| sim.agent_count()).unwrap_or(0))
                    .collect()
            })
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use terrain_core::{Landform, TerrainPreset};

    #[test]
    fn subpixel_road_mask_preserves_physical_coverage() {
        let config = SimulationConfig {
            seed: 42,
            preset: TerrainPreset::Temperate,
            landform: Landform::Coastal,
            grid_size: 128,
            world_size_km: 80.0,
            rainfall: 1200.0,
            evaporation: 600.0,
            wind_speed: 8.0,
            wind_direction: 220.0,
            sun_azimuth: 235.0,
            sun_elevation: 42.0,
            haze: 2.5,
            cloud_coverage: 35.0,
            cloud_speed: 24.0,
            city_profile: Default::default(),
        };
        let terrain = generate(&config, |_, _| {}).unwrap();
        let infrastructure = generate_infrastructure(&terrain, &config).unwrap();
        let size = 512;
        let mut mask = vec![0_u8; size * size];
        rasterize_road_coverage(
            &mut mask,
            size,
            terrain.size,
            config.world_size_km,
            &infrastructure.roads,
            false,
        );
        let metres_per_pixel = config.world_size_km * 1000.0 / (size - 1) as f32;
        let raster_area =
            mask.iter().map(|value| *value as f32 / 255.0).sum::<f32>() * metres_per_pixel.powi(2);
        let physical_area = infrastructure
            .roads
            .iter()
            .map(|road| road.length_km * 1000.0 * road.class.profile().carriageway_width_metres)
            .sum::<f32>();
        let ratio = raster_area / physical_area;
        assert!(
            (0.55..=1.65).contains(&ratio),
            "raster/physical road area ratio {ratio}"
        );
        assert!(
            mask.iter().copied().max().unwrap_or(0) < 128,
            "a sub-pixel road must not become a full terrain pixel"
        );
    }
}
