use city_scene::{CityScene, SceneBudget, build_city_scene};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::{cmp::Ordering, collections::BinaryHeap};
use terrain_core::{CityProfile, SimulationConfig, TerrainData};
use thiserror::Error;
use urban::{
    CityOptions, ModernChinaSpec, ModernCity, ModernRoadClass, Point as UrbanPoint,
    RegionalApproach, UrbanModel, generate_modern_chinese_city_with_options,
};
pub use world_core::WorldGrid;
use world_core::{GridPoint, ScalarLayer, WorldError};
use worldgen_core::hash::mix32;
use worldgen_core::{clamp01, smoothstep};

mod climate;
pub mod fabric;
pub mod rivers;
pub mod transport;

#[derive(Debug, Error)]
pub enum InfrastructureError {
    #[error(transparent)]
    World(#[from] WorldError),
    #[error("terrain fields do not match the configured grid")]
    InvalidTerrain,
    #[error("the road layer could not be built: {0}")]
    Fabric(String),
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum SettlementClass {
    RegionalCentre,
    Town,
    Village,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SettlementSite {
    pub id: u32,
    pub location: GridPoint,
    pub score: f32,
    pub class: SettlementClass,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum RoadClass {
    Motorway,
    Arterial,
    Collector,
    Local,
    Rural,
}

/// Physical cross-section used by renderers and land-cover accounting.  These
/// are metres in the world, never pixels.  A renderer may make a sub-pixel road
/// more legible, but must not feed that exaggeration back into occupancy masks.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RoadProfile {
    pub carriageway_width_metres: f32,
    pub right_of_way_width_metres: f32,
    pub lanes: u8,
    pub paved: bool,
}

impl RoadClass {
    /// This class in the shared road vocabulary. Regional roads run through open
    /// country, so their cross-sections are the *rural* ones; the planner widens
    /// them into the urban section where they enter a town.
    pub const fn contract(self) -> worldgen_contracts::RoadClass {
        use worldgen_contracts::RoadClass as C;
        match self {
            Self::Motorway => C::Motorway,
            Self::Arterial => C::Arterial,
            Self::Collector => C::Collector,
            Self::Local => C::Local,
            Self::Rural => C::Track,
        }
    }

    pub fn profile(self) -> RoadProfile {
        let section =
            worldgen_contracts::cross_section(self.contract(), worldgen_contracts::Setting::Rural);
        RoadProfile {
            carriageway_width_metres: section.width() as f32,
            right_of_way_width_metres: section.right_of_way() as f32,
            lanes: section.lanes(),
            paved: section.paved,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Road {
    pub id: u32,
    pub from_settlement: u32,
    pub to_settlement: u32,
    pub class: RoadClass,
    pub length_km: f32,
    pub path: Vec<GridPoint>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum CrossingKind {
    Bridge,
    Tunnel,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CrossingCandidate {
    pub road_id: u32,
    pub location: GridPoint,
    pub kind: CrossingKind,
    pub importance: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InfrastructureData {
    pub travel_cost: ScalarLayer,
    pub hazard: ScalarLayer,
    pub settlement_suitability: ScalarLayer,
    pub agricultural_suitability: ScalarLayer,
    pub urban_land: ScalarLayer,
    pub cultivated_land: ScalarLayer,
    pub settlements: Vec<SettlementSite>,
    pub roads: Vec<Road>,
    pub crossings: Vec<CrossingCandidate>,
    /// Railway lines: alignment, design profile, structures, stations.
    #[serde(default)]
    pub railways: Vec<transport::rail::Railway>,
    /// The regional airport, when the terrain has a site for one.
    #[serde(default)]
    pub airport: Option<transport::airport::Airport>,
    /// Rich modern Chinese city payload.  `cities` below remains as a
    /// compatibility projection for the existing renderer, while this field
    /// preserves SD/HD roads, parcels, stable building ids and river geometry.
    pub modern_cities: Vec<ModernCity>,
    pub cities: Vec<UrbanModel>,
}

#[derive(Clone, Copy)]
struct QueueNode {
    estimate: f32,
    index: usize,
}

impl PartialEq for QueueNode {
    fn eq(&self, other: &Self) -> bool {
        self.index == other.index && self.estimate.to_bits() == other.estimate.to_bits()
    }
}
impl Eq for QueueNode {}
impl PartialOrd for QueueNode {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for QueueNode {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .estimate
            .total_cmp(&self.estimate)
            .then_with(|| other.index.cmp(&self.index))
    }
}

/// Which planner lays out a town's streets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CityPlanner {
    /// The original generator: a plan of its own for each town, made at once.
    Legacy,
    /// The roads layer: one network for the whole world, of which a town is a window.
    Fabric,
}

pub fn generate_infrastructure(
    terrain: &TerrainData,
    config: &SimulationConfig,
) -> Result<InfrastructureData, InfrastructureError> {
    generate_infrastructure_with(terrain, config, CityPlanner::Fabric)
}

pub fn generate_infrastructure_with(
    terrain: &TerrainData,
    config: &SimulationConfig,
    planner: CityPlanner,
) -> Result<InfrastructureData, InfrastructureError> {
    let grid = WorldGrid::new(terrain.size, config.world_size_km)?;
    if terrain.height.len() != grid.len() || terrain.water.len() != grid.len() {
        return Err(InfrastructureError::InvalidTerrain);
    }
    let cell_metres = grid.cell_metres();
    let max_flow = terrain.flow.par_iter().copied().reduce(|| 1.0, f32::max);
    let water_distance = distance_to_water(terrain, grid, max_flow);
    let mut travel_cost = vec![0.0_f32; grid.len()];
    let mut hazard = vec![0.0_f32; grid.len()];
    let mut suitability = vec![0.0_f32; grid.len()];
    let mut agricultural_suitability = vec![0.0_f32; grid.len()];

    travel_cost
        .par_iter_mut()
        .zip(hazard.par_iter_mut())
        .zip(suitability.par_iter_mut())
        .zip(agricultural_suitability.par_iter_mut())
        .enumerate()
        .for_each(|(index, (((cost, risk), score), farm_score))| {
            let point = grid.point(index).unwrap();
            let slope = slope_ratio(terrain, grid, point);
            let ocean = terrain.height[index] < 58.0;
            let standing_water = terrain.water[index] > 0.52;
            let flood = terrain.floodplain[index];
            let wetland = terrain.wetland[index];
            let steep_hazard = smoothstep(0.28, 0.72, slope);
            let coastal_hazard = if (58.0..=76.0).contains(&terrain.height[index]) {
                0.35
            } else {
                0.0
            };
            *risk = clamp01(flood * 0.56 + wetland * 0.44 + steep_hazard * 0.72 + coastal_hazard);
            *cost = if ocean {
                1.0
            } else {
                clamp01(
                    slope * 2.7
                        + terrain.forest[index] * 0.18
                        + wetland * 0.48
                        + terrain.snow[index] * 0.38
                        + f32::from(standing_water) * 0.62,
                )
            };

            let distance_km = water_distance[index] * cell_metres / 1000.0;
            let water_access = (-distance_km / 4.5).exp() * smoothstep(0.18, 0.65, distance_km);
            let flat_land = (-slope * 9.0).exp();
            let temperature = smoothstep(-8.0, 12.0, terrain.temperature[index])
                * (1.0 - smoothstep(29.0, 40.0, terrain.temperature[index]));
            let productive_land = terrain.soil_depth[index] * 0.55
                + terrain.grassland[index] * 0.24
                + terrain.forest[index] * 0.12
                + terrain.sediment[index] * 0.18;
            *score = if ocean || standing_water {
                0.0
            } else {
                clamp01(
                    flat_land.powf(0.72)
                        * (0.34 + productive_land)
                        * (0.45 + water_access * 0.75)
                        * (0.55 + temperature * 0.45)
                        * (1.0 - *risk * 0.78),
                )
            };
            *farm_score = if ocean || standing_water {
                0.0
            } else {
                clamp01(
                    flat_land.powf(0.88)
                        * (0.34 + terrain.soil_depth[index] * 0.76)
                        * (0.62 + terrain.sediment[index] * 0.30)
                        * (0.50 + water_access * 0.68)
                        * (0.58 + temperature * 0.42)
                        * (1.0 - *risk * 0.82)
                        * (1.0 - terrain.bare_ground[index] * 0.52),
                )
            };
        });

    let settlements = select_settlements(terrain, grid, &suitability, config.city_profile);
    let roads = route_network(terrain, grid, &travel_cost, &settlements);
    let urban_land = realize_urban_land(grid, &suitability, &settlements, &roads);
    let cultivated_land =
        realize_cultivated_land(grid, &agricultural_suitability, &urban_land, &settlements);
    let crossings = find_crossings(terrain, grid, &roads);
    let (railways, airport) =
        plan_transport(terrain, config, grid, &settlements, &roads, &urban_land);
    let density = |score: f32| match config.city_profile {
        CityProfile::Auto => (0.58 + score * 0.32).clamp(0.35, 0.92),
        CityProfile::Beijing => 0.8,
        CityProfile::Shanghai => 0.98,
        CityProfile::Chongqing => 0.91,
        CityProfile::Kuitun => 0.43,
    };
    let legacy_city = |settlement: &SettlementSite| {
        let radius_km = settlement_radius_km(settlement.class);
        let centre = settlement_centre_km(grid, settlement);
        let approaches = road_approaches(&roads, grid, centre, radius_km);
        generate_modern_chinese_city_with_options(
            ModernChinaSpec {
                style: urban::CityStyle::ChineseModern,
                centre,
                radius_km,
                rotation_radians: (config.seed ^ settlement.id.wrapping_mul(7919)) as f32
                    * 0.000_013,
                seed: config.seed ^ settlement.id.wrapping_mul(0x9e37_79b9),
                density: density(settlement.score),
                block_size_metres: 120.0,
                organic: 0.68,
                river_width_metres: 64.0,
            },
            &approaches,
            CityOptions {
                organic_footprint: true,
            },
        )
    };
    let modern_cities: Vec<ModernCity> = match planner {
        CityPlanner::Legacy => settlements.iter().map(legacy_city).collect(),
        CityPlanner::Fabric => {
            let fabric = fabric::WorldFabric::with_profile(
                terrain,
                grid,
                &settlements,
                &roads,
                u64::from(config.seed),
                config.city_profile,
            )
            .map_err(|e| InfrastructureError::Fabric(e.to_string()))?;
            let country = country_sampler(terrain, grid);
            settlements
                .iter()
                .enumerate()
                .map(|(index, settlement)| match fabric.town_streets(index) {
                    Ok(town) => {
                        let radius_km =
                            settlement_radius_km(settlement.class) * 1.35 + WINDOW_TAIL_KM;
                        urban::generate_modern_chinese_city_from_streets_with_country(
                            ModernChinaSpec {
                                style: urban::CityStyle::ChineseModern,
                                centre: settlement_centre_km(grid, settlement),
                                radius_km,
                                rotation_radians: 0.0,
                                seed: config.seed ^ settlement.id.wrapping_mul(0x9e37_79b9),
                                density: density(settlement.score),
                                block_size_metres: 120.0,
                                organic: 0.68,
                                river_width_metres: if town.river_width_m > 0.0 {
                                    town.river_width_m
                                } else {
                                    64.0
                                },
                            },
                            town.streets,
                            town.fields,
                            Some(country.clone()),
                        )
                    }
                    Err(_) => legacy_city(settlement),
                })
                .collect()
        }
    };
    let modern_cities: Vec<ModernCity> = modern_cities
        .into_iter()
        .zip(&settlements)
        .map(|(mut city, settlement)| {
            apply_transport(
                terrain,
                grid,
                &mut city,
                settlement,
                &railways,
                airport.as_ref(),
            );
            city
        })
        .collect();
    let modern_cities: Vec<ModernCity> = modern_cities
        .into_iter()
        .map(|mut city| {
            city.river_setting = river_setting(terrain, grid, &city);
            city.climate = climate::site_climate(terrain, grid, &city);
            city.street_mix = city_scene::trees::street_mix(&city.climate);
            city
        })
        .collect();
    let cities = modern_cities.iter().map(ModernCity::urban_model).collect();
    Ok(InfrastructureData {
        travel_cost: ScalarLayer::new("travelCost", grid, travel_cost)?,
        hazard: ScalarLayer::new("hazard", grid, hazard)?,
        settlement_suitability: ScalarLayer::new("settlementSuitability", grid, suitability)?,
        agricultural_suitability: ScalarLayer::new(
            "agriculturalSuitability",
            grid,
            agricultural_suitability,
        )?,
        urban_land: ScalarLayer::new("urbanLand", grid, urban_land)?,
        cultivated_land: ScalarLayer::new("cultivatedLand", grid, cultivated_land)?,
        settlements,
        roads,
        crossings,
        railways,
        airport,
        modern_cities,
        cities,
    })
}

/// Railways and the airport, from the same terrain, settlements and roads.
fn plan_transport(
    terrain: &TerrainData,
    config: &SimulationConfig,
    grid: WorldGrid,
    settlements: &[SettlementSite],
    roads: &[Road],
    urban_land: &[f32],
) -> (
    Vec<transport::rail::Railway>,
    Option<transport::airport::Airport>,
) {
    let world = transport::World::new(terrain, config.world_size_km);
    let lines: Vec<transport::rail::RoadLine> = roads
        .iter()
        .map(|road| transport::rail::RoadLine {
            id: road.id,
            class: road.class,
            line_m: road_centreline_km(road, grid)
                .iter()
                .map(|p| [p[0] * 1000.0, p[1] * 1000.0])
                .collect(),
        })
        .collect();
    let railways = transport::rail::plan_railways(&world, grid, settlements, &lines, urban_land);
    let rose = transport::wind::WindRose::from_config(config.wind_direction, config.wind_speed);
    let airport = transport::airport::plan_airport(
        &world,
        grid,
        settlements,
        urban_land,
        rose,
        config.seed ^ 0xa17_0001,
    );
    (railways, airport)
}

/// A town accepts the lines through it and the height limits of a nearby airfield.
fn apply_transport(
    terrain: &TerrainData,
    grid: WorldGrid,
    city: &mut ModernCity,
    settlement: &SettlementSite,
    railways: &[transport::rail::Railway],
    airport: Option<&transport::airport::Airport>,
) {
    let centre = settlement_centre_km(grid, settlement);
    let reach = settlement_radius_km(settlement.class) * 1.35 + WINDOW_TAIL_KM;
    let corridors: Vec<urban::RailCorridor> = railways
        .iter()
        .flat_map(|r| r.corridors_near([centre.x_km, centre.y_km], reach))
        .collect();
    if !corridors.is_empty() {
        city.set_rail(corridors);
    }
    if let Some(airport) = airport {
        let size_m = grid.world_size_km * 1000.0;
        let world = transport::World::new(terrain, grid.world_size_km);
        city.cap_heights_for_airfield(&airport.plan, |p| {
            world.height(p.x_km * 1000.0, p.y_km * 1000.0)
        });
        let _ = size_m;
    }
}

/// A sampler of the terrain for the planner's countryside: slope and fall line
/// from the height, wetness and warmth from the climate fields, soil depth,
/// bare ground and flood plain. Farmland, terraces and shelterbelts follow it.
fn country_sampler(terrain: &TerrainData, grid: WorldGrid) -> urban::CountryFn {
    struct Layers {
        n: usize,
        km_per_cell: f32,
        cell_m: f32,
        height: Vec<f32>,
        moisture: Vec<f32>,
        temperature: Vec<f32>,
        soil: Vec<f32>,
        bare: Vec<f32>,
        flood: Vec<f32>,
    }
    let layers = Layers {
        n: grid.size,
        km_per_cell: grid.cell_metres() / 1000.0,
        cell_m: grid.cell_metres(),
        height: terrain.height.clone(),
        moisture: terrain.moisture.clone(),
        temperature: terrain.temperature.clone(),
        soil: terrain.soil_depth.clone(),
        bare: terrain.bare_ground.clone(),
        flood: terrain.floodplain.clone(),
    };
    std::sync::Arc::new(move |p: urban::Point| {
        let n = layers.n;
        let x = ((p.x_km / layers.km_per_cell).round().max(0.0) as usize).min(n - 1);
        let y = ((p.y_km / layers.km_per_cell).round().max(0.0) as usize).min(n - 1);
        let h = |x: usize, y: usize| layers.height[y * n + x];
        let dx = (h((x + 1).min(n - 1), y) - h(x.saturating_sub(1), y)) / (2.0 * layers.cell_m);
        let dy = (h(x, (y + 1).min(n - 1)) - h(x, y.saturating_sub(1))) / (2.0 * layers.cell_m);
        let i = y * n + x;
        urban::CountrySample {
            slope: dx.hypot(dy),
            downhill: (-dy).atan2(-dx),
            moisture: layers.moisture[i].clamp(0.0, 1.0),
            temperature_c: layers.temperature[i],
            soil: layers.soil[i].clamp(0.0, 1.0),
            bare: layers.bare[i].clamp(0.0, 1.0),
            floodplain: layers.flood[i].clamp(0.0, 1.0),
        }
    })
}

/// The terrain's account of a town's river: climate, discharge, channel slope,
/// valley relief and sediment, read from the fields along the river's centre
/// line, so the scene's water and banks follow the simulation.
fn river_setting(terrain: &TerrainData, grid: WorldGrid, city: &ModernCity) -> urban::RiverSetting {
    let default = urban::RiverSetting::default();
    let Some(river) = city.river.as_deref().filter(|r| r.len() >= 2) else {
        return default;
    };
    let n = grid.size;
    let km_per_cell = grid.cell_metres() / 1000.0;
    let cell = |p: &urban::Point| {
        let x = (p.x_km / km_per_cell).round().clamp(0.0, (n - 1) as f32) as usize;
        let y = (p.y_km / km_per_cell).round().clamp(0.0, (n - 1) as f32) as usize;
        y * n + x
    };
    let max_flow = terrain.flow.iter().copied().fold(1.0_f32, f32::max);
    let count = river.len() as f32;
    let mean = |field: &[f32]| river.iter().map(|p| field[cell(p)]).sum::<f32>() / count;
    let flow = river
        .iter()
        .map(|p| terrain.flow[cell(p)])
        .fold(0.0_f32, f32::max);
    let discharge = (flow.ln_1p() / max_flow.ln_1p()).clamp(0.0, 1.0);
    let (first, last) = (&river[0], &river[river.len() - 1]);
    let length_m: f32 = river
        .windows(2)
        .map(|w| (w[1].x_km - w[0].x_km).hypot(w[1].y_km - w[0].y_km) * 1000.0)
        .sum();
    let fall = terrain.filled_height[cell(first)] - terrain.filled_height[cell(last)];
    let slope = if length_m > 50.0 {
        (fall / length_m).abs().clamp(0.000_1, 0.02)
    } else {
        default.slope
    };
    // Relief: spread of the ground within 1.5 km of the town's middle.
    let mid = &river[river.len() / 2];
    let reach = (1.5 / km_per_cell).ceil() as i64;
    let (cx, cy) = (cell(mid) % n, cell(mid) / n);
    let (mut lo, mut hi) = (f32::MAX, f32::MIN);
    for dy in -reach..=reach {
        for dx in -reach..=reach {
            let (x, y) = (cx as i64 + dx, cy as i64 + dy);
            if x >= 0 && y >= 0 && (x as usize) < n && (y as usize) < n {
                let h = terrain.height[y as usize * n + x as usize];
                lo = lo.min(h);
                hi = hi.max(h);
            }
        }
    }
    urban::RiverSetting {
        moisture: mean(&terrain.moisture).clamp(0.0, 1.0),
        temperature_c: mean(&terrain.temperature),
        discharge,
        slope,
        relief_m: if hi > lo {
            (hi - lo).clamp(2.0, 400.0)
        } else {
            default.relief_m
        },
        sediment: mean(&terrain.sediment).clamp(0.0, 1.0),
    }
}

/// What a settlement's finished scene may cost. A village does not need four
/// thousand building shells.
pub fn scene_budget(class: SettlementClass) -> SceneBudget {
    let mut budget = SceneBudget::default();
    match class {
        SettlementClass::RegionalCentre => {}
        SettlementClass::Town => {
            budget.max_buildings = 1600;
            budget.max_trees = 1400;
            budget.vehicles = 28;
        }
        SettlementClass::Village => {
            budget.max_buildings = 500;
            budget.max_trees = 500;
            budget.vehicles = 12;
            budget.facade_texture_size = 128;
            budget.ground_texture_size = 128;
        }
    }
    budget
}

impl InfrastructureData {
    /// The finished scene of one city, built now from its plan.
    ///
    /// A city is *planned* when the world is generated (where it is, how big, which
    /// roads reach it, its streets and buildings as data) but its scene (tens of
    /// megabytes of vertex buffers, textures and a traffic fleet) is built only
    /// when something asks to draw it. The scene is a pure function of the plan, so
    /// building it later, or twice, gives the same city.
    pub fn build_city_scene(&self, index: usize) -> Option<CityScene> {
        let settlement = self.settlements.get(index)?;
        let city = self.modern_cities.get(index)?;
        Some(build_city_scene(city, scene_budget(settlement.class)))
    }

    /// Like [`Self::build_city_scene`], but only the part of the plan within `radius_m`
    /// of a local point: a look at one neighbourhood of a big town.
    pub fn build_city_scene_clipped(
        &self,
        index: usize,
        centre: [f32; 2],
        radius_m: f32,
    ) -> Option<CityScene> {
        let settlement = self.settlements.get(index)?;
        let city = self.modern_cities.get(index)?.clipped(centre, radius_m);
        Some(build_city_scene(&city, scene_budget(settlement.class)))
    }
}

/// How far past the planned area the town's plan reaches, so the suburb and the
/// farms beyond it have ground to stand on.
pub(crate) const WINDOW_TAIL_KM: f32 = 0.3;

/// Chinese settlement hierarchy on an 80 km map: the regional centre is a
/// county-level city (县城, ~10 km² built-up area), towns (镇区) span roughly
/// 2 km², villages stay compact.  The earlier 0.9 km cap made every city a
/// neighbourhood dot that vanished at regional zoom.
pub(crate) fn settlement_radius_km(class: SettlementClass) -> f32 {
    match class {
        // The radius bounds the planned area; the built-up area inside it is
        // irregular and averages about two thirds of it, running out further
        // along the roads, so these are larger than the discs they replace.
        SettlementClass::RegionalCentre => 2.5,
        SettlementClass::Town => 1.1,
        SettlementClass::Village => 0.42,
    }
}

fn settlement_centre_km(grid: WorldGrid, settlement: &SettlementSite) -> UrbanPoint {
    UrbanPoint {
        x_km: settlement.location.x as f32 / (grid.size - 1) as f32 * grid.world_size_km,
        y_km: settlement.location.y as f32 / (grid.size - 1) as f32 * grid.world_size_km,
    }
}

/// A regional road's centreline in world kilometres: the router's grid path with
/// its corners rounded to the curvature the class is built to. The regional
/// renderer and the town's street plan both draw this one line.
fn road_path_km(road: &Road, grid: WorldGrid) -> Vec<UrbanPoint> {
    road_centreline_km(road, grid)
        .iter()
        .map(|p| UrbanPoint {
            x_km: p[0],
            y_km: p[1],
        })
        .collect()
}

/// The same line as plain `[x, y]` kilometres, for renderers.
pub fn road_centreline_km(road: &Road, grid: WorldGrid) -> Vec<[f32; 2]> {
    fabric::road_centreline_m(road, grid)
        .0
        .iter()
        .map(|p| [(p.x / 1000.0) as f32, (p.y / 1000.0) as f32])
        .collect()
}

fn modern_class(class: RoadClass) -> ModernRoadClass {
    fabric::modern_road_class(class.contract())
}

/// Every regional road that reaches a settlement, handed to its city so the
/// road is planned once, as one street, instead of being drawn twice.
fn road_approaches(
    roads: &[Road],
    grid: WorldGrid,
    centre: UrbanPoint,
    radius_km: f32,
) -> Vec<RegionalApproach> {
    roads
        .iter()
        .filter_map(|road| {
            let path_km = road_path_km(road, grid);
            let reaches = path_km.windows(2).any(|w| {
                segment_distance_km(
                    [centre.x_km, centre.y_km],
                    [w[0].x_km, w[0].y_km],
                    [w[1].x_km, w[1].y_km],
                ) < radius_km * 1.05
            });
            reaches.then(|| RegionalApproach {
                class: modern_class(road.class),
                path_km,
            })
        })
        .collect()
}

fn segment_distance_km(p: [f32; 2], a: [f32; 2], b: [f32; 2]) -> f32 {
    let (vx, vy) = (b[0] - a[0], b[1] - a[1]);
    let len2 = vx * vx + vy * vy;
    let t = if len2 > 1.0e-12 {
        (((p[0] - a[0]) * vx + (p[1] - a[1]) * vy) / len2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (p[0] - (a[0] + vx * t)).hypot(p[1] - (a[1] + vy * t))
}

/// A built-up area, in world kilometres: the circle inside which the city's own
/// street plan owns every road.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Footprint {
    pub centre_km: [f32; 2],
    pub radius_km: f32,
}

impl InfrastructureData {
    pub fn footprints(&self) -> Vec<Footprint> {
        let grid = self.urban_land.grid;
        self.settlements
            .iter()
            .map(|s| {
                let c = settlement_centre_km(grid, s);
                Footprint {
                    centre_km: [c.x_km, c.y_km],
                    radius_km: settlement_radius_km(s.class),
                }
            })
            .collect()
    }
}

/// Fraction of a city's radius inside which a regional road is not drawn: the
/// city plans that stretch itself, from its outer ring in to a little deeper
/// than this, so the two overlap on the same line instead of leaving a gap.
const FOOTPRINT_OWNERSHIP: f32 = urban::REGIONAL_ROAD_HANDOVER;

/// The pieces of a regional road (world kilometres) that lie outside every
/// built-up area.  A road that crosses a town comes back as two pieces that end
/// at its edge; the town's own street plan carries it through.
pub fn clip_outside_footprints(
    path_km: &[[f32; 2]],
    footprints: &[Footprint],
) -> Vec<Vec<[f32; 2]>> {
    let mut pieces: Vec<Vec<[f32; 2]>> = Vec::new();
    let mut current: Vec<[f32; 2]> = Vec::new();
    let inside = |p: [f32; 2]| {
        footprints.iter().any(|f| {
            (p[0] - f.centre_km[0]).hypot(p[1] - f.centre_km[1]) < f.radius_km * FOOTPRINT_OWNERSHIP
        })
    };
    // Subdivide so a coarse segment cannot hop over a small village.
    let mut samples: Vec<[f32; 2]> = Vec::new();
    for w in path_km.windows(2) {
        let len = (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]);
        let n = ((len / 0.01).ceil() as usize).max(1);
        for k in 0..n {
            let t = k as f32 / n as f32;
            samples.push([
                w[0][0] + (w[1][0] - w[0][0]) * t,
                w[0][1] + (w[1][1] - w[0][1]) * t,
            ]);
        }
    }
    if let Some(last) = path_km.last() {
        samples.push(*last);
    }
    for p in samples {
        if inside(p) {
            if current.len() >= 2 {
                pieces.push(std::mem::take(&mut current));
            } else {
                current.clear();
            }
        } else {
            current.push(p);
        }
    }
    if current.len() >= 2 {
        pieces.push(current);
    }
    pieces
}

fn realize_urban_land(
    grid: WorldGrid,
    suitability: &[f32],
    settlements: &[SettlementSite],
    roads: &[Road],
) -> Vec<f32> {
    let road_distance = distance_to_roads(grid, roads);
    let mut urban = vec![0.0_f32; grid.len()];
    urban.par_iter_mut().enumerate().for_each(|(index, value)| {
        let point = grid.point(index).unwrap();
        *value = settlements
            .iter()
            .map(|settlement| {
                let radius = match settlement.class {
                    SettlementClass::RegionalCentre => 6.4,
                    SettlementClass::Town => 3.8,
                    SettlementClass::Village => 1.65,
                };
                let dx =
                    (point.x as f32 - settlement.location.x as f32) * grid.cell_metres() / 1000.0;
                let dy =
                    (point.y as f32 - settlement.location.y as f32) * grid.cell_metres() / 1000.0;
                let distance = grid.distance_km(point, settlement.location);
                let angle = dy.atan2(dx);
                let phase = settlement.id as f32 * 1.731;
                let road_km = road_distance[index] * grid.cell_metres() / 1000.0;
                let corridor = 1.0 - smoothstep(0.18, 1.35, road_km);
                let rotation = phase * 0.37;
                let rotated_x = dx * rotation.cos() - dy * rotation.sin();
                let rotated_y = dx * rotation.sin() + dy * rotation.cos();
                // District-sized cells are deliberately larger than individual city blocks. The
                // world layer can be sampled at a few hundred metres per cell, so encoding streets
                // here produced a blurred circular mask. Instead this layer records discontinuous
                // developed districts; the satellite compositor adds the sub-cell street fabric.
                let district_width = match settlement.class {
                    SettlementClass::RegionalCentre => 1.18,
                    SettlementClass::Town => 0.94,
                    SettlementClass::Village => 0.72,
                };
                let district_height = district_width * (0.64 + hash01(settlement.id, 17, 3) * 0.28);
                let warped_x = rotated_x + (rotated_y * 0.73 + phase).sin() * 0.19;
                let warped_y = rotated_y + (rotated_x * 0.61 - phase).sin() * 0.16;
                let block_x = (warped_x / district_width).floor() as i32;
                let block_y = (warped_y / district_height).floor() as i32;
                let parcel = hash01(
                    block_x as u32,
                    block_y as u32,
                    settlement.id.wrapping_mul(97),
                );
                let directional_radius = radius
                    * (0.70
                        + (angle * 3.0 + phase).sin() * 0.15
                        + (angle * 5.0 - phase * 0.63).sin() * 0.09);
                let envelope =
                    1.0 - smoothstep(directional_radius * 0.38, directional_radius, distance);
                let land_quality = smoothstep(0.18, 0.58, suitability[index]);
                let development = envelope * land_quality * (0.58 + corridor * 0.64);

                // A district is either developed or left as a park, field, industrial buffer or
                // future growth land. Road-adjacent districts get priority and form linear arms,
                // while the deterministic parcel threshold prevents a single filled radial blob.
                let vacancy = 0.28 + parcel * 0.43 - corridor * 0.18;
                let occupied = smoothstep(vacancy, vacancy + 0.16, development);
                let district_centre_x = (warped_x / district_width).rem_euclid(1.0) - 0.5;
                let district_centre_y = (warped_y / district_height).rem_euclid(1.0) - 0.5;
                let edge = (0.5 - district_centre_x.abs()).min(0.5 - district_centre_y.abs());
                let district_edge = smoothstep(0.025, 0.115, edge);
                occupied * district_edge * (0.48 + development * 0.52)
            })
            .fold(0.0_f32, f32::max);
        *value = value.clamp(0.0, 1.0);
    });
    urban
}

fn distance_to_roads(grid: WorldGrid, roads: &[Road]) -> Vec<f32> {
    let mut distance = vec![f32::INFINITY; grid.len()];
    for road in roads {
        for segment in road.path.windows(2) {
            let mut x = segment[0].x as isize;
            let mut y = segment[0].y as isize;
            let target_x = segment[1].x as isize;
            let target_y = segment[1].y as isize;
            let dx = (target_x - x).abs();
            let sx = if x < target_x { 1 } else { -1 };
            let dy = -(target_y - y).abs();
            let sy = if y < target_y { 1 } else { -1 };
            let mut error = dx + dy;
            loop {
                if x >= 0 && y >= 0 && x < grid.size as isize && y < grid.size as isize {
                    distance[y as usize * grid.size + x as usize] = 0.0;
                }
                if x == target_x && y == target_y {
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
    }
    distance_transform(grid, &mut distance);
    distance
}

fn distance_transform(grid: WorldGrid, distance: &mut [f32]) {
    for y in 0..grid.size {
        for x in 0..grid.size {
            let index = y * grid.size + x;
            if x > 0 {
                distance[index] = distance[index].min(distance[index - 1] + 1.0);
            }
            if y > 0 {
                distance[index] = distance[index].min(distance[index - grid.size] + 1.0);
            }
            if x > 0 && y > 0 {
                distance[index] = distance[index].min(distance[index - grid.size - 1] + 1.414);
            }
        }
    }
    for y in (0..grid.size).rev() {
        for x in (0..grid.size).rev() {
            let index = y * grid.size + x;
            if x + 1 < grid.size {
                distance[index] = distance[index].min(distance[index + 1] + 1.0);
            }
            if y + 1 < grid.size {
                distance[index] = distance[index].min(distance[index + grid.size] + 1.0);
            }
            if x + 1 < grid.size && y + 1 < grid.size {
                distance[index] = distance[index].min(distance[index + grid.size + 1] + 1.414);
            }
        }
    }
}

fn hash01(x: u32, y: u32, salt: u32) -> f32 {
    let value = mix32(
        x.wrapping_mul(0x9e37_79b9)
            .wrapping_add(y.wrapping_mul(0x85eb_ca6b))
            .wrapping_add(salt.wrapping_mul(0xc2b2_ae35)),
    );
    value as f32 / u32::MAX as f32
}

fn realize_cultivated_land(
    grid: WorldGrid,
    agricultural_suitability: &[f32],
    urban_land: &[f32],
    settlements: &[SettlementSite],
) -> Vec<f32> {
    let mut cultivated = vec![0.0_f32; grid.len()];
    cultivated
        .par_iter_mut()
        .enumerate()
        .for_each(|(index, value)| {
            let point = grid.point(index).unwrap();
            let influence = settlements
                .iter()
                .map(|settlement| {
                    let radius: f32 = match settlement.class {
                        SettlementClass::RegionalCentre => 18.0,
                        SettlementClass::Town => 14.0,
                        SettlementClass::Village => 9.5,
                    };
                    (-grid.distance_km(point, settlement.location).powi(2) / radius.powi(2)).exp()
                })
                .fold(0.0_f32, f32::max);
            *value = smoothstep(
                0.16,
                0.55,
                agricultural_suitability[index] * (0.35 + influence * 0.85),
            ) * (1.0 - urban_land[index]);
        });
    cultivated
}

fn distance_to_water(terrain: &TerrainData, grid: WorldGrid, max_flow: f32) -> Vec<f32> {
    let mut distance = vec![f32::INFINITY; grid.len()];
    for (index, value) in distance.iter_mut().enumerate() {
        let river = terrain.flow[index] / max_flow > 0.006;
        if terrain.water[index] > 0.38 || river {
            *value = 0.0;
        }
    }
    for y in 0..grid.size {
        for x in 0..grid.size {
            let i = y * grid.size + x;
            if x > 0 {
                distance[i] = distance[i].min(distance[i - 1] + 1.0);
            }
            if y > 0 {
                distance[i] = distance[i].min(distance[i - grid.size] + 1.0);
            }
            if x > 0 && y > 0 {
                distance[i] = distance[i].min(distance[i - grid.size - 1] + 1.414);
            }
        }
    }
    for y in (0..grid.size).rev() {
        for x in (0..grid.size).rev() {
            let i = y * grid.size + x;
            if x + 1 < grid.size {
                distance[i] = distance[i].min(distance[i + 1] + 1.0);
            }
            if y + 1 < grid.size {
                distance[i] = distance[i].min(distance[i + grid.size] + 1.0);
            }
            if x + 1 < grid.size && y + 1 < grid.size {
                distance[i] = distance[i].min(distance[i + grid.size + 1] + 1.414);
            }
        }
    }
    distance
}

fn select_settlements(
    terrain: &TerrainData,
    grid: WorldGrid,
    suitability: &[f32],
    profile: CityProfile,
) -> Vec<SettlementSite> {
    let step = (grid.size / 128).max(2);
    let margin = ((3.0 * 1000.0 / grid.cell_metres()).ceil() as usize)
        .max(2)
        .min(grid.size / 3);
    let mut candidates = Vec::new();
    // A maximum one cell off the coarse sampling grid used to disappear.
    // In explicit profiles inspect each tile's best dry cell, then use
    // the same separation and suitability constraints as automatic towns.
    for y in (margin..grid.size - margin).step_by(step) {
        for x in (margin..grid.size - margin).step_by(step) {
            let (x, y) = if profile == CityProfile::Auto {
                (x, y)
            } else {
                let mut best = (x, y);
                let mut peak = -1.0;
                for yy in y..(y + step).min(grid.size - margin) {
                    for xx in x..(x + step).min(grid.size - margin) {
                        let i = yy * grid.size + xx;
                        if terrain.water[i] <= 0.25 && suitability[i] > peak {
                            best = (xx, yy);
                            peak = suitability[i];
                        }
                    }
                }
                best
            };
            let index = y * grid.size + x;
            let score = suitability[index];
            if score < 0.32 || terrain.water[index] > 0.25 {
                continue;
            }
            let radius = step * 2;
            let local_maximum = profile != CityProfile::Auto
                || (y.saturating_sub(radius)..=(y + radius).min(grid.size - 1)).all(|yy| {
                    (x.saturating_sub(radius)..=(x + radius).min(grid.size - 1))
                        .all(|xx| suitability[yy * grid.size + xx] <= score)
                });
            if local_maximum {
                candidates.push((score, GridPoint { x, y }));
            }
        }
    }
    candidates.sort_unstable_by(|a, b| b.0.total_cmp(&a.0));
    // A river city needs a buildable bank. Prefer a broad channel within
    // walking distance of the centre without altering the drainage model.
    if matches!(profile, CityProfile::Shanghai | CityProfile::Chongqing) {
        let search = (1100.0 / grid.cell_metres()).ceil() as usize;
        let max_flow = terrain.flow.iter().copied().fold(1.0_f32, f32::max);
        let mut winner = 0;
        let mut best = 0.0;
        for (i, (score, point)) in candidates.iter().take(512).enumerate() {
            let mut flow = 0.0_f32;
            for y in point.y.saturating_sub(search)..=(point.y + search).min(grid.size - 1) {
                for x in point.x.saturating_sub(search)..=(point.x + search).min(grid.size - 1) {
                    let j = y * grid.size + x;
                    if terrain.height[j] > 58.0 && terrain.lake[j] < 0.35 {
                        flow = flow.max(terrain.flow[j]);
                    }
                }
            }
            let rank = *score + 0.60 * (flow / max_flow).sqrt();
            if rank > best {
                best = rank;
                winner = i;
            }
        }
        if winner > 0 {
            candidates[..=winner].rotate_right(1);
        }
    }
    let mut selected: Vec<(f32, GridPoint)> = Vec::new();
    for candidate in candidates {
        if selected
            .iter()
            .all(|(_, point)| grid.distance_km(*point, candidate.1) >= 5.0)
        {
            selected.push(candidate);
            if selected.len() == 20 {
                break;
            }
        }
    }
    selected
        .into_iter()
        .enumerate()
        .map(|(index, (score, location))| SettlementSite {
            id: index as u32 + 1,
            location,
            score,
            class: if index == 0 {
                SettlementClass::RegionalCentre
            } else if index < 4 {
                SettlementClass::Town
            } else {
                SettlementClass::Village
            },
        })
        .collect()
}

fn route_network(
    terrain: &TerrainData,
    grid: WorldGrid,
    travel_cost: &[f32],
    settlements: &[SettlementSite],
) -> Vec<Road> {
    if settlements.len() < 2 {
        return Vec::new();
    }
    // The regional grid selects a corridor; retaining up to 512 cells avoids
    // kilometre-scale stair steps before continuous centreline refinement.
    let route_size = grid.size.min(512);
    let route_grid = WorldGrid::new(route_size, grid.world_size_km).unwrap();
    let mut route_cost = vec![0.0; route_grid.len()];
    for (index, value) in route_cost.iter_mut().enumerate() {
        let point = route_grid.point(index).unwrap();
        let source = map_point(point, route_grid, grid);
        let source_index = grid.index(source).unwrap();
        *value = if terrain.height[source_index] < 58.0 {
            10_000.0
        } else {
            1.0 + travel_cost[source_index] * 32.0
        };
    }
    let mut connected = vec![false; settlements.len()];
    connected[0] = true;
    let mut connections = Vec::new();
    while connected.iter().any(|value| !*value) {
        let mut best: Option<(usize, usize, f32)> = None;
        for (from, is_connected) in connected.iter().enumerate() {
            if !*is_connected {
                continue;
            }
            for (to, target_connected) in connected.iter().enumerate() {
                if *target_connected {
                    continue;
                }
                let distance =
                    grid.distance_km(settlements[from].location, settlements[to].location);
                if best.is_none_or(|(_, _, current)| distance < current) {
                    best = Some((from, to, distance));
                }
            }
        }
        let Some((from, to, _)) = best else { break };
        connected[to] = true;
        connections.push((from, to));
    }

    let mut extra_candidates: Vec<(f32, usize, usize)> = Vec::new();
    for from in 0..settlements.len() {
        let mut neighbours: Vec<(f32, usize)> = (0..settlements.len())
            .filter(|to| *to != from)
            .map(|to| {
                (
                    grid.distance_km(settlements[from].location, settlements[to].location),
                    to,
                )
            })
            .collect();
        neighbours.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        for (distance, to) in neighbours.into_iter().take(3) {
            let edge = (from.min(to), from.max(to));
            let duplicate = connections
                .iter()
                .any(|(a, b)| ((*a).min(*b), (*a).max(*b)) == edge)
                || extra_candidates
                    .iter()
                    .any(|(_, a, b)| ((*a).min(*b), (*a).max(*b)) == edge);
            let important = !matches!(settlements[from].class, SettlementClass::Village)
                || !matches!(settlements[to].class, SettlementClass::Village);
            if !duplicate && important && distance < 24.0 {
                extra_candidates.push((distance, from, to));
            }
        }
    }
    extra_candidates.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
    for (_, from, to) in extra_candidates
        .into_iter()
        .take((settlements.len() / 5).clamp(2, 5))
    {
        connections.push((from, to));
    }

    connections.sort_by_key(|(from, to)| {
        road_class_for(settlements[*from].class, settlements[*to].class) as u8
    });
    let mut roads = Vec::new();
    for (from, to) in connections {
        let start = map_point(settlements[from].location, grid, route_grid);
        let end = map_point(settlements[to].location, grid, route_grid);
        if let Some(route_path) = shortest_path(route_grid, &route_cost, start, end) {
            let mapped: Vec<GridPoint> = route_path
                .iter()
                .copied()
                .map(|point| map_point(point, route_grid, grid))
                .collect();
            let path = smooth_road_path(terrain, grid, travel_cost, mapped);
            let length_km = path
                .windows(2)
                .map(|points| grid.distance_km(points[0], points[1]))
                .sum();
            roads.push(Road {
                id: roads.len() as u32 + 1,
                from_settlement: settlements[from].id,
                to_settlement: settlements[to].id,
                class: road_class_for(settlements[from].class, settlements[to].class),
                length_km,
                path,
            });
            reinforce_corridor(route_grid, &mut route_cost, &route_path);
        }
    }
    roads
}

fn road_class_for(from: SettlementClass, to: SettlementClass) -> RoadClass {
    use SettlementClass::{RegionalCentre, Town, Village};
    match (from, to) {
        (RegionalCentre, RegionalCentre) => RoadClass::Motorway,
        (RegionalCentre, Town) | (Town, RegionalCentre) | (Town, Town) => RoadClass::Arterial,
        (RegionalCentre, Village)
        | (Village, RegionalCentre)
        | (Town, Village)
        | (Village, Town) => RoadClass::Collector,
        (Village, Village) => RoadClass::Rural,
    }
}

fn reinforce_corridor(route_grid: WorldGrid, route_cost: &mut [f32], path: &[GridPoint]) {
    for point in path {
        for oy in -1_isize..=1 {
            for ox in -1_isize..=1 {
                let x = point.x as isize + ox;
                let y = point.y as isize + oy;
                if x < 0 || y < 0 || x >= route_grid.size as isize || y >= route_grid.size as isize
                {
                    continue;
                }
                let index = y as usize * route_grid.size + x as usize;
                if route_cost[index] < 1000.0 {
                    route_cost[index] *= if ox == 0 && oy == 0 { 0.38 } else { 0.68 };
                }
            }
        }
    }
}

fn smooth_road_path(
    terrain: &TerrainData,
    grid: WorldGrid,
    travel_cost: &[f32],
    mut path: Vec<GridPoint>,
) -> Vec<GridPoint> {
    for _ in 0..2 {
        let original = path.clone();
        for index in 1..path.len().saturating_sub(1) {
            let candidate = GridPoint {
                x: (original[index - 1].x + original[index].x * 2 + original[index + 1].x) / 4,
                y: (original[index - 1].y + original[index].y * 2 + original[index + 1].y) / 4,
            };
            let cell = grid.index(candidate).unwrap();
            if terrain.height[cell] >= 58.0 && travel_cost[cell] < 0.82 {
                path[index] = candidate;
            }
        }
    }
    path.dedup();
    path
}

fn shortest_path(
    grid: WorldGrid,
    cost: &[f32],
    start: GridPoint,
    end: GridPoint,
) -> Option<Vec<GridPoint>> {
    let start_index = grid.index(start)?;
    let end_index = grid.index(end)?;
    let states_per_cell = 9;
    let start_state = start_index * states_per_cell + 8;
    let mut distance = vec![f32::INFINITY; grid.len() * states_per_cell];
    let mut previous = vec![usize::MAX; grid.len() * states_per_cell];
    let mut queue = BinaryHeap::new();
    distance[start_state] = 0.0;
    queue.push(QueueNode {
        estimate: 0.0,
        index: start_state,
    });
    let directions = [
        (1_isize, 0_isize),
        (1, 1),
        (0, 1),
        (-1, 1),
        (-1, 0),
        (-1, -1),
        (0, -1),
        (1, -1),
    ];
    let mut end_state = usize::MAX;
    while let Some(node) = queue.pop() {
        let cell = node.index / states_per_cell;
        let incoming_direction = node.index % states_per_cell;
        if cell == end_index {
            end_state = node.index;
            break;
        }
        let point = grid.point(cell)?;
        for (direction, (ox, oy)) in directions.into_iter().enumerate() {
            let x = point.x as isize + ox;
            let y = point.y as isize + oy;
            if x < 0 || y < 0 || x >= grid.size as isize || y >= grid.size as isize {
                continue;
            }
            let next_cell = y as usize * grid.size + x as usize;
            let next_state = next_cell * states_per_cell + direction;
            let step = if ox != 0 && oy != 0 { 1.414 } else { 1.0 };
            let turn = if incoming_direction == 8 {
                0.0
            } else {
                let difference = incoming_direction.abs_diff(direction);
                difference.min(8 - difference) as f32
            };
            let turn_cost = turn * turn * 0.72;
            let tentative =
                distance[node.index] + (cost[cell] + cost[next_cell]) * 0.5 * step + turn_cost;
            if tentative < distance[next_state] {
                distance[next_state] = tentative;
                previous[next_state] = node.index;
                let dx = x as f32 - end.x as f32;
                let dy = y as f32 - end.y as f32;
                queue.push(QueueNode {
                    estimate: tentative + (dx * dx + dy * dy).sqrt(),
                    index: next_state,
                });
            }
        }
    }
    if end_state == usize::MAX {
        return None;
    }
    let mut path = vec![end_state / states_per_cell];
    let mut current = end_state;
    while current != start_state {
        current = previous[current];
        if current == usize::MAX {
            return None;
        }
        path.push(current / states_per_cell);
    }
    path.reverse();
    Some(
        path.into_iter()
            .filter_map(|index| grid.point(index))
            .collect(),
    )
}

fn find_crossings(
    terrain: &TerrainData,
    grid: WorldGrid,
    roads: &[Road],
) -> Vec<CrossingCandidate> {
    let mut candidates: Vec<CrossingCandidate> = Vec::new();
    for road in roads {
        for point in &road.path {
            let index = grid.index(*point).unwrap();
            let bridge = terrain.height[index] >= 58.0
                && (terrain.river_order[index] >= 2 || terrain.water[index] > 0.35);
            let tunnel = slope_ratio(terrain, grid, *point) > 0.38;
            let (kind, importance) = if bridge {
                (
                    CrossingKind::Bridge,
                    terrain.river_order[index] as f32 / 6.0,
                )
            } else if tunnel {
                (CrossingKind::Tunnel, slope_ratio(terrain, grid, *point))
            } else {
                continue;
            };
            if candidates.iter().all(|candidate| {
                candidate.road_id != road.id || grid.distance_km(candidate.location, *point) > 1.5
            }) {
                candidates.push(CrossingCandidate {
                    road_id: road.id,
                    location: *point,
                    kind,
                    importance: clamp01(importance),
                });
            }
        }
    }
    candidates
}

fn map_point(point: GridPoint, from: WorldGrid, to: WorldGrid) -> GridPoint {
    GridPoint {
        x: (point.x * (to.size - 1) + (from.size - 1) / 2) / (from.size - 1),
        y: (point.y * (to.size - 1) + (from.size - 1) / 2) / (from.size - 1),
    }
}

fn slope_ratio(terrain: &TerrainData, grid: WorldGrid, point: GridPoint) -> f32 {
    let left = terrain.height[point.y * grid.size + point.x.saturating_sub(1)];
    let right = terrain.height[point.y * grid.size + (point.x + 1).min(grid.size - 1)];
    let up = terrain.height[point.y.saturating_sub(1) * grid.size + point.x];
    let down = terrain.height[(point.y + 1).min(grid.size - 1) * grid.size + point.x];
    let dx = (right - left) / (2.0 * grid.cell_metres());
    let dy = (down - up) / (2.0 * grid.cell_metres());
    (dx * dx + dy * dy).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;
    use terrain_core::{Landform, TerrainPreset, generate};

    fn config() -> SimulationConfig {
        SimulationConfig {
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
        }
    }

    #[test]
    fn farmland_follows_the_terrain() {
        let mut terraced = 0;
        let mut fields = 0;
        for landform in [Landform::Plains, Landform::Plateau, Landform::Coastal] {
            let config = SimulationConfig {
                landform,
                ..config()
            };
            let terrain = generate(&config, |_, _| {}).unwrap();
            let grid = WorldGrid::new(terrain.size, config.world_size_km).unwrap();
            let sample = country_sampler(&terrain, grid);
            let data = generate_infrastructure(&terrain, &config).unwrap();
            for city in &data.modern_cities {
                for field in &city.fields {
                    let n = field.ring.len() as f32;
                    let c = urban::Point {
                        x_km: field.ring.iter().map(|p| p.x_km).sum::<f32>() / n,
                        y_km: field.ring.iter().map(|p| p.y_km).sum::<f32>() / n,
                    };
                    let s = sample(c);
                    fields += 1;
                    if field.terraced {
                        terraced += 1;
                        assert!(s.slope > 0.05, "terrace on flat ground: {}", s.slope);
                    }
                    assert!(s.slope < 0.6, "field on a cliff: {}", s.slope);
                }
            }
        }
        assert!(fields > 0);
        eprintln!("fields {fields}, terraced {terraced}");
    }

    #[test]
    fn infrastructure_generation_is_deterministic_and_bounded() {
        let config = config();
        let terrain = generate(&config, |_, _| {}).unwrap();
        let first = generate_infrastructure(&terrain, &config).unwrap();
        let second = generate_infrastructure(&terrain, &config).unwrap();
        assert_eq!(first.settlements.len(), second.settlements.len());
        assert_eq!(first.roads.len(), second.roads.len());
        assert_eq!(first.modern_cities.len(), first.settlements.len());
        assert_eq!(
            first
                .modern_cities
                .iter()
                .map(|city| city.sd_roads.len())
                .collect::<Vec<_>>(),
            second
                .modern_cities
                .iter()
                .map(|city| city.sd_roads.len())
                .collect::<Vec<_>>()
        );
        assert!(first.modern_cities.iter().all(|city| {
            city.style == urban::CityStyle::ChineseModern
                && !city.parcels.is_empty()
                && !city.hd_roads.is_empty()
        }));
        assert!(first.settlements.len() >= 3);
        assert!(first.roads.len() >= first.settlements.len() - 1);
        assert!(first.roads.len() <= first.settlements.len() + 4);
        assert!(
            first
                .settlement_suitability
                .values
                .iter()
                .all(|value| (0.0..=1.0).contains(value))
        );
        assert!(first.settlements.iter().all(|site| {
            terrain.water[site.location.y * terrain.size + site.location.x] < 0.25
        }));
        assert!(
            first
                .agricultural_suitability
                .values
                .iter()
                .all(|value| (0.0..=1.0).contains(value))
        );
        assert!(
            first
                .cultivated_land
                .values
                .iter()
                .any(|value| *value > 0.25)
        );
    }

    #[test]
    fn road_network_connects_selected_sites() {
        let config = config();
        let terrain = generate(&config, |_, _| {}).unwrap();
        let infrastructure = generate_infrastructure(&terrain, &config).unwrap();
        if infrastructure.settlements.len() >= 2 {
            assert!(!infrastructure.roads.is_empty());
            assert!(
                infrastructure
                    .roads
                    .iter()
                    .all(|road| road.path.len() >= 2 && road.length_km > 0.0)
            );
        }
    }

    #[test]
    fn road_hierarchy_uses_realistic_cross_sections() {
        let ordered = [
            RoadClass::Motorway,
            RoadClass::Arterial,
            RoadClass::Collector,
            RoadClass::Local,
            RoadClass::Rural,
        ];
        for pair in ordered.windows(2) {
            assert!(
                pair[0].profile().carriageway_width_metres
                    > pair[1].profile().carriageway_width_metres
            );
        }
        assert_eq!(RoadClass::Motorway.profile().lanes, 4);
        assert_eq!(RoadClass::Rural.profile().lanes, 1);
        assert!(RoadClass::Motorway.profile().carriageway_width_metres < 30.0);
        assert!(RoadClass::Rural.profile().carriageway_width_metres >= 3.0);
        assert_eq!(
            road_class_for(SettlementClass::RegionalCentre, SettlementClass::Village),
            RoadClass::Collector
        );
        assert_eq!(
            road_class_for(SettlementClass::Village, SettlementClass::Village),
            RoadClass::Rural
        );
    }

    #[test]
    fn regional_backbone_density_and_paved_coverage_are_bounded() {
        let config = config();
        let terrain = generate(&config, |_, _| {}).unwrap();
        let infrastructure = generate_infrastructure(&terrain, &config).unwrap();
        let world_area_km2 = config.world_size_km * config.world_size_km;
        let length_density = infrastructure
            .roads
            .iter()
            .map(|road| road.length_km)
            .sum::<f32>()
            / world_area_km2;
        let carriageway_coverage = infrastructure
            .roads
            .iter()
            .map(|road| road.length_km * road.class.profile().carriageway_width_metres / 1000.0)
            .sum::<f32>()
            / world_area_km2;
        assert!(
            (0.01..=0.15).contains(&length_density),
            "regional backbone density {length_density} km/km² is implausible"
        );
        assert!(
            (0.000_02..=0.003).contains(&carriageway_coverage),
            "carriageway coverage {carriageway_coverage} is implausible"
        );
    }

    #[test]
    fn urban_footprint_contains_distinct_districts_and_open_land() {
        let grid = WorldGrid::new(128, 80.0).unwrap();
        let centre = GridPoint { x: 64, y: 64 };
        let settlements = vec![SettlementSite {
            id: 1,
            location: centre,
            score: 1.0,
            class: SettlementClass::RegionalCentre,
        }];
        let roads = vec![Road {
            id: 1,
            from_settlement: 1,
            to_settlement: 2,
            class: RoadClass::Arterial,
            length_km: 20.0,
            path: vec![GridPoint { x: 40, y: 64 }, GridPoint { x: 88, y: 64 }],
        }];
        let urban = realize_urban_land(grid, &vec![0.82; grid.len()], &settlements, &roads);
        let mut developed = 0_usize;
        let mut vacant = 0_usize;
        for (index, value) in urban.iter().enumerate() {
            let point = grid.point(index).unwrap();
            if grid.distance_km(point, centre) < 4.8 {
                if *value > 0.22 {
                    developed += 1;
                } else if *value < 0.04 {
                    vacant += 1;
                }
            }
        }
        assert!(
            developed > 18,
            "city should contain several developed districts"
        );
        assert!(
            vacant > developed / 8,
            "city must retain internal gaps instead of a filled blob"
        );
    }

    #[test]
    fn regional_roads_meet_the_street_plan_of_every_town_they_reach() {
        let config = config();
        let terrain = generate(&config, |_, _| {}).unwrap();
        let data = generate_infrastructure(&terrain, &config).unwrap();
        let grid = data.urban_land.grid;
        let footprints = data.footprints();
        let mut checked = 0;
        for road in &data.roads {
            let path: Vec<[f32; 2]> = road_path_km(road, grid)
                .iter()
                .map(|p| [p.x_km, p.y_km])
                .collect();
            for piece in clip_outside_footprints(&path, &footprints) {
                for end in [piece[0], *piece.last().unwrap()] {
                    // A piece ends either at a town's handover circle or at the end of the road.
                    let Some((_, city)) =
                        footprints.iter().zip(&data.modern_cities).find(|(f, _)| {
                            let d = (end[0] - f.centre_km[0]).hypot(end[1] - f.centre_km[1]);
                            (d - f.radius_km * FOOTPRINT_OWNERSHIP).abs() < 0.012
                        })
                    else {
                        continue;
                    };
                    // The road carries on as a street of its class or better: some
                    // street of the town's plan passes through this point. Within
                    // 45 m, not on it: the planner merges nodes closer than 16 m and
                    // straightens near-straight chains, so the street can sit a
                    // few tens of metres off the regional road's own polyline.
                    // Measured to the street as drawn, its HD centreline: an SD road is
                    // only the chord between two junctions, and once junctions are a
                    // block apart a chord cuts well inside a curving regional road.
                    let class = modern_class(road.class) as i32;
                    let ok = city.hd_roads.iter().any(|r| {
                        (r.class as i32) <= class
                            && r.centreline.windows(2).any(|w| {
                                segment_distance_km(
                                    end,
                                    [w[0].x_km, w[0].y_km],
                                    [w[1].x_km, w[1].y_km],
                                ) * 1000.0
                                    < 45.0
                            })
                    });
                    assert!(
                        ok,
                        "road {} ({:?}) is handed to a town at {:?} but no street of its class carries it on",
                        road.id, road.class, end
                    );
                    checked += 1;
                }
            }
        }
        assert!(
            checked > 0,
            "the fixture should have at least one road entering a town"
        );
    }

    #[test]
    fn a_road_through_a_town_is_clipped_to_two_pieces_at_its_edge() {
        let town = Footprint {
            centre_km: [10.0, 10.0],
            radius_km: 1.0,
        };
        let road: Vec<[f32; 2]> = vec![[5.0, 10.0], [8.0, 10.0], [12.0, 10.0], [15.0, 10.0]];
        let pieces = clip_outside_footprints(&road, &[town]);
        assert_eq!(pieces.len(), 2);
        let west_end = pieces[0].last().unwrap();
        let east_start = pieces[1][0];
        let edge = town.radius_km * FOOTPRINT_OWNERSHIP;
        // Pieces stop within one sample step (10 m) of the town's edge, never inside it.
        assert!((10.0 - west_end[0] - edge).abs() < 0.011 && 10.0 - west_end[0] >= edge);
        assert!((east_start[0] - 10.0 - edge).abs() < 0.011 && east_start[0] - 10.0 >= edge);
        // A road that never touches the town is returned whole.
        let far = clip_outside_footprints(&[[0.0, 0.0], [3.0, 0.0]], &[town]);
        assert_eq!(far.len(), 1);
        assert!((far[0].last().unwrap()[0] - 3.0).abs() < 1.0e-5);
    }

    /// The principle behind building scenes lazily: a city's scene is a pure
    /// function of its plan, so drawing it later, or again, gives the same city,
    /// down to the byte. And generating the world must not have built it.
    #[test]
    fn a_city_scene_is_built_on_demand_and_is_a_pure_function_of_its_plan() {
        let config = config();
        let terrain = generate(&config, |_, _| {}).unwrap();
        let started = std::time::Instant::now();
        let data = generate_infrastructure(&terrain, &config).unwrap();
        let plan_time = started.elapsed();
        assert!(!data.modern_cities.is_empty());
        // Smallest city: keeps the test cheap.
        let index = (0..data.settlements.len())
            .min_by_key(|i| (data.modern_cities[*i].buildings.len(), *i))
            .unwrap();
        let started = std::time::Instant::now();
        let first = data.build_city_scene(index).expect("the city has a plan");
        let build_time = started.elapsed();
        let second = data.build_city_scene(index).unwrap();
        let a = city_scene::scene::encode_binary(&first).unwrap();
        let b = city_scene::scene::encode_binary(&second).unwrap();
        assert_eq!(a.len(), b.len());
        assert!(a == b, "the same plan produced two different scenes");
        assert!(data.build_city_scene(data.settlements.len()).is_none());
        eprintln!("planning every city {plan_time:?}; building the smallest scene {build_time:?}");
    }
}
