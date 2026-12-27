use serde::{Deserialize, Serialize};

use super::buildings::TreeInstance;
use super::buildings::{Compound, ModernBuilding, Parcel};
use super::core::{CityStyle, Point, UrbanBlock};
use super::roads::{HdRoad, SdNode, SdRoad};

/// City-local metric frame.  `urban` generates in kilometres with a rotation,
/// but every downstream consumer (street geometry, traffic, the renderer) wants
/// metres around the city centre.  The frame travels with the payload so the
/// inverse transform is exact instead of re-derived from the specification.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CityFrameInfo {
    /// City centre in world kilometres.
    pub origin: Point,
    pub rotation_radians: f32,
}

impl CityFrameInfo {
    /// World kilometre point → city-local metres, `(x, z)`, y up.
    pub fn to_local(self, point: Point) -> [f32; 2] {
        let (sin, cos) = self.rotation_radians.sin_cos();
        let dx = (point.x_km - self.origin.x_km) * 1000.0;
        let dy = (point.y_km - self.origin.y_km) * 1000.0;
        [dx * cos + dy * sin, -dx * sin + dy * cos]
    }

    /// City-local metres → world kilometre point.
    pub fn to_world(self, x_m: f32, z_m: f32) -> Point {
        let (sin, cos) = self.rotation_radians.sin_cos();
        Point {
            x_km: self.origin.x_km + (x_m * cos - z_m * sin) / 1000.0,
            y_km: self.origin.y_km + (x_m * sin + z_m * cos) / 1000.0,
        }
    }
}

/// What the terrain simulation says about the river where it crosses the town.
/// Everything the water and its banks look like follows from these: the
/// valley's depth and slopes, bed material, bank vegetation, water colour.
/// The default is a temperate lowland river, for plans made without terrain.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RiverSetting {
    /// Climate wetness 0 (arid) to 1 (humid), from the terrain moisture field.
    pub moisture: f32,
    /// Mean annual temperature, degrees Celsius.
    pub temperature_c: f32,
    /// Discharge relative to the largest river of the world, 0 to 1
    /// (log scale of the flow accumulation).
    pub discharge: f32,
    /// Channel slope along the river, metres of fall per metre.
    pub slope: f32,
    /// Relief of the surrounding ground, metres: how deep a valley the river
    /// has had to cut.
    pub relief_m: f32,
    /// Sediment load on the river's cells, 0 to 1: sets turbidity and bars.
    pub sediment: f32,
}

impl Default for RiverSetting {
    fn default() -> Self {
        Self {
            moisture: 0.6,
            temperature_c: 16.0,
            discharge: 0.5,
            slope: 0.0006,
            relief_m: 25.0,
            sediment: 0.3,
        }
    }
}

/// A waterway besides the main river.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Tributary {
    pub line: Vec<Point>,
    pub width_metres: f32,
}

/// `hd` contains physical road cross-sections and centre lines, while blocks,
/// parcels and buildings retain stable ids for incremental rendering and
/// inspection.  All fields are deterministic for the same specification.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModernCity {
    pub version: u32,
    pub jurisdiction: String,
    pub style: CityStyle,
    pub seed: u32,
    pub frame: CityFrameInfo,
    pub nodes: Vec<SdNode>,
    pub sd_roads: Vec<SdRoad>,
    pub hd_roads: Vec<HdRoad>,
    pub blocks: Vec<UrbanBlock>,
    pub parcels: Vec<Parcel>,
    pub buildings: Vec<ModernBuilding>,
    pub compounds: Vec<Compound>,
    pub trees: Vec<TreeInstance>,
    /// A local survey may replace the generated trees in selected polygons.
    #[serde(default, skip_serializing_if = "super::TreeSurvey::is_empty")]
    pub tree_survey: super::TreeSurvey,
    /// Farmland around the town.
    #[serde(default)]
    pub fields: Vec<super::buildings::Field>,
    /// Rows of trees along fields and country roads that the terrain favours.
    #[serde(default)]
    pub shelterbelts: Vec<super::buildings::TreeInstance>,
    pub river: Option<Vec<Point>>,
    pub river_width_metres: f32,
    /// The terrain's account of the river here (valley, climate, flow).
    #[serde(default)]
    pub river_setting: RiverSetting,
    /// Other waterways through the town, each with its own width: a plan made on a
    /// real landscape has more than one.
    #[serde(default)]
    pub tributaries: Vec<Tributary>,
    /// Squared deviation of the SD graph from the realistic Chinese morphology
    /// prior (`MorphologyPrior::default`).  Exposed so callers and tests can
    /// assert a generated plan actually reads like a Chinese street network.
    pub morphology_score: f64,
    /// Climate and landform at the town centre, from the terrain simulation.
    #[serde(default)]
    pub climate: super::SiteClimate,
    /// The kerb-tree species mix `(key, share)` the town's planting zone uses,
    /// so the far form's crowns can be the same species as the detail's.
    #[serde(default)]
    pub street_mix: Vec<(String, u32)>,
    /// Railway lines through the plan's window (world planner output). The plan
    /// has cleared their protection zone; the scene builds track, structures,
    /// stations and crossings from them.
    #[serde(default)]
    pub rail: Vec<super::transport::RailCorridor>,
}

/// The mean of a ring's corners: where a block, parcel or field is for clipping.
fn ring_centre(ring: &[Point]) -> Option<Point> {
    if ring.is_empty() {
        return None;
    }
    let n = ring.len() as f32;
    Some(Point {
        x_km: ring.iter().map(|p| p.x_km).sum::<f32>() / n,
        y_km: ring.iter().map(|p| p.y_km).sum::<f32>() / n,
    })
}

impl ModernCity {
    /// The part of the city within `radius_m` of a local point `(x, z)`: for looking at
    /// one neighbourhood of a large plan without building the whole of it. Roads are
    /// kept if any of their centreline is in range (nodes are all kept; unused ones
    /// are harmless). Include intersecting parcels and their complete groups
    /// of buildings, even for deep lots with the entrance inside the disc
    /// and the centroid outside. Rectangular tiles still have a single owner.
    pub fn clipped(&self, centre: [f32; 2], radius_m: f32) -> ModernCity {
        let local = |p: &Point| self.frame.to_local(*p);
        let near = |p: &Point, extra: f32| {
            let [x, z] = local(p);
            (x - centre[0]).hypot(z - centre[1]) <= radius_m + extra
        };
        let mut path = Vec::new();
        let mut touches = |points: &[Point], extra: f32, closed: bool| {
            path.clear();
            path.extend(points.iter().map(|p| {
                let [x, z] = local(p);
                (x, z)
            }));
            crate::modern::intersects_disc(&path, centre.into(), radius_m + extra, closed)
        };
        let mut out = self.clone();
        out.hd_roads
            .retain(|road| touches(&road.centreline, 60.0, false));
        let kept: std::collections::HashSet<u32> =
            out.hd_roads.iter().map(|road| road.sd_road).collect();
        out.sd_roads.retain(|road| kept.contains(&road.id));
        out.blocks.retain(|b| touches(&b.boundary, 0., true));
        out.parcels.retain(|b| touches(&b.ring, 0., true));
        let parcels: std::collections::HashSet<u32> = out.parcels.iter().map(|p| p.id).collect();
        out.buildings.retain(|b| parcels.contains(&b.parcel_id));
        out.compounds.retain(|c| parcels.contains(&c.parcel_id));
        out.trees.retain(|t| near(&t.point, 0.0));
        out.tree_survey.trees.retain(|t|
            (t.position[0] - centre[0]).hypot(t.position[1] - centre[1]) <= radius_m);
        out.tree_survey.retain_window(centre.map(|x| x - radius_m), centre.map(|x| x + radius_m));
        out.shelterbelts.retain(|t| near(&t.point, 0.0));
        out.fields.retain(|f| touches(&f.ring, 0., true));
        // Waterways are cut to the neighbourhood too, or the water alone would be the
        // whole size of the plan.
        let cut = |line: &[Point]| -> Vec<Point> {
            line.iter().copied().filter(|p| near(p, 250.0)).collect()
        };
        out.river = out
            .river
            .as_ref()
            .map(|line| cut(line))
            .filter(|line| line.len() >= 2);
        for tributary in &mut out.tributaries {
            tributary.line = cut(&tributary.line);
        }
        out.tributaries.retain(|t| t.line.len() >= 2);
        out
    }

    /// The part of the city inside the square `[min, max]` (local metres).
    ///
    /// Every element is kept by where its centre lies: a block, parcel or field by
    /// its centroid, a building through its parcel, a road by its midpoint. The
    /// squares of a grid therefore partition the plan, and nothing is drawn in two
    /// tiles. Rivers are cut to the square, so each tile holds its own stretch.
    pub fn clipped_rect(&self, min: [f32; 2], max: [f32; 2]) -> ModernCity {
        let local = |p: &Point| self.frame.to_local(*p);
        let inside = |p: &Point| {
            let [x, z] = local(p);
            x >= min[0] && x < max[0] && z >= min[1] && z < max[1]
        };
        let mut out = self.clone();
        out.hd_roads.retain(|road| {
            road.centreline
                .get(road.centreline.len() / 2)
                .is_some_and(&inside)
        });
        let kept: std::collections::HashSet<u32> =
            out.hd_roads.iter().map(|road| road.sd_road).collect();
        out.sd_roads.retain(|road| kept.contains(&road.id));
        out.blocks
            .retain(|b| ring_centre(&b.boundary).is_some_and(|c| inside(&c)));
        out.parcels
            .retain(|b| ring_centre(&b.ring).is_some_and(|c| inside(&c)));
        let parcels: std::collections::HashSet<u32> = out.parcels.iter().map(|p| p.id).collect();
        out.buildings.retain(|b| parcels.contains(&b.parcel_id));
        out.compounds.retain(|c| parcels.contains(&c.parcel_id));
        out.trees.retain(|t| inside(&t.point));
        out.tree_survey.trees.retain(|t| (0..2).all(|i|
            t.position[i] >= min[i] && t.position[i] < max[i]));
        out.tree_survey.retain_window(min, max);
        out.shelterbelts.retain(|t| inside(&t.point));
        out.fields
            .retain(|f| ring_centre(&f.ring).is_some_and(|c| inside(&c)));
        let cut =
            |line: &[Point]| -> Vec<Point> { line.iter().copied().filter(|p| inside(p)).collect() };
        out.river = out
            .river
            .as_ref()
            .map(|line| cut(line))
            .filter(|line| line.len() >= 2);
        for tributary in &mut out.tributaries {
            tributary.line = cut(&tributary.line);
        }
        out.tributaries.retain(|t| t.line.len() >= 2);
        out
    }
}

#[cfg(test)]
mod tests {
    use crate::{ModernChinaSpec, generate_modern_chinese_city};

    #[test]
    fn long_frontages_keep_their_parcel_and_buildings() {
        let mut city = generate_modern_chinese_city(ModernChinaSpec {
            radius_km: 0.6,
            ..ModernChinaSpec::default()
        });
        let b = &city.buildings[0];
        let lot = city
            .parcels
            .iter_mut()
            .find(|p| p.id == b.parcel_id)
            .unwrap();
        // The nearest edge is 20 m away, the centroid is 200 m away.
        lot.ring = [(20., -150.), (380., -150.), (380., 150.), (20., 150.)]
            .map(|(x, z)| city.frame.to_world(x, z))
            .into();
        for (focus, keep) in [([0., 0.], true), ([120., 0.], true), ([-70., 0.], false)] {
            let local = city.clipped(focus, 60.);
            assert_eq!(local.parcels.iter().any(|p| p.id == b.parcel_id), keep);
            assert_eq!(local.buildings.iter().any(|v| v.id == b.id), keep);
        }
    }

    #[test]
    fn a_grid_of_squares_partitions_the_plan() {
        let city = generate_modern_chinese_city(ModernChinaSpec {
            radius_km: 0.6,
            ..ModernChinaSpec::default()
        });
        let (mut buildings, mut roads, mut blocks) = (0, 0, 0);
        // A 4 by 4 grid of 500 m squares covers the whole 0.6 km plan.
        for i in -2..2 {
            for j in -2..2 {
                let min = [i as f32 * 500.0, j as f32 * 500.0];
                let max = [min[0] + 500.0, min[1] + 500.0];
                let tile = city.clipped_rect(min, max);
                buildings += tile.buildings.len();
                roads += tile.hd_roads.len();
                blocks += tile.blocks.len();
            }
        }
        assert_eq!(
            buildings,
            city.buildings.len(),
            "a building is missing or doubled"
        );
        assert_eq!(roads, city.hd_roads.len(), "a road is missing or doubled");
        assert_eq!(blocks, city.blocks.len(), "a block is missing or doubled");
    }
}
