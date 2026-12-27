use serde::{Deserialize, Serialize};

use super::core::{ModernRoadClass, Point};

/// Physical cross-section of a modern Chinese street, per CJJ 37 / GB 50647.
///
/// This lives in the model, not in a generator, because it is a *contract*:
/// the plan generator uses it to lay out lanes and the street-scene layer uses
/// it to lay out the carriageway, kerbs, markings and sidewalks.  Two
/// definitions would let the drawn road and the simulated road disagree about
/// where the median ends.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all="camelCase", deny_unknown_fields)]
pub struct RoadCrossSection {
    /// Total ribbon width, including footways.
    pub width_metres: f32,
    #[serde(default)]
    pub single_carriageway: bool,
    /// Physical central median (中央隔离带); zero when undivided.
    pub median_metres: f32,
    pub motor_lanes_per_direction: u8,
    pub motor_lane_width: f32,
    /// Hard shoulder inside the carriageway (expressways only).
    pub shoulder_width: f32,
    /// Non-motorized lane outside the motor carriageway.
    pub bike_lane_width: f32,
    /// Inner buffer between the median/centreline and the first motor lane.
    pub inner_shoulder: f32,
    /// Sidewalk width outside the carriageway.  Kerbs and the pedestrian realm
    /// are sized from this, so it belongs with the cross-section.
    pub sidewalk_metres: f32,
}

impl RoadCrossSection {
    /// Outer edge of the motor carriageway, measured from the geometric centre.
    pub fn half_carriageway(&self) -> f32 {
        if self.single_carriageway {
            return self.motor_lanes_per_direction as f32 * self.motor_lane_width * 0.5;
        }
        self.median_metres * 0.5
            + self.inner_shoulder
            + self.motor_lanes_per_direction as f32 * self.motor_lane_width
    }

    /// The ribbon width the components actually occupy, kerb face to kerb face:
    /// twice the half, counting median half, inner buffer, motor lanes,
    /// shoulder, cycle lane and sidewalk on each side.
    ///
    /// This is the single source of truth for `width_metres` — a declared
    /// total that disagrees with its own component sum lets the drawn road and
    /// the furniture drift apart metre by metre, which is exactly the class of
    /// silent inconsistency this module exists to prevent.
    pub fn derived_width(&self) -> f32 {
        2.0 * (self.half_carriageway()
            + self.shoulder_width
            + self.bike_lane_width
            + self.sidewalk_metres)
    }

    /// Distance from the geometric centre to the kerb face.
    pub fn half_width(&self) -> f32 {
        self.width_metres * 0.5
    }

    /// Offset of motor lane `index` (0 = kerb side) for a carriageway
    /// travelling in `direction` (`+1` means the carriageway lies on the left
    /// normal, which is right-hand traffic).
    pub fn lane_offset(&self, direction: i8, index: u8) -> f32 {
        if self.single_carriageway {
            return (0.5 * (self.motor_lanes_per_direction as f32 - 1.) - index as f32)
                * self.motor_lane_width;
        }
        let distance = self.median_metres * 0.5
            + self.inner_shoulder
            + (self.motor_lanes_per_direction.saturating_sub(index).max(1)) as f32
                * self.motor_lane_width
            - self.motor_lane_width * 0.5;
        direction as f32 * distance
    }

    /// Offset of the curb-side non-motorized lane, if the class has one.
    pub fn bike_offset(&self, direction: i8) -> Option<f32> {
        if self.bike_lane_width <= 0.0 {
            return None;
        }
        Some(direction as f32 * (self.half_carriageway() + self.bike_lane_width * 0.5))
    }

    pub fn has_median(&self) -> bool {
        self.median_metres > 0.3
    }
}

/// Cross-sections for the four Chinese road classes, in the planner's `f32` view.
///
/// The numbers are `worldgen_contracts::cross_section(.., Setting::Urban)`, the
/// single table; the planner, the street scene and the regional network all read
/// it. The values follow CJJ 37 practice: 主干路 双向六车道 3.5 m + 独立非机动车道
/// 3.5 m + 人行道 3.0 m, and so on down the hierarchy.
pub fn cross_section(class: ModernRoadClass) -> RoadCrossSection {
    let c = worldgen_contracts::cross_section(class.contract(), worldgen_contracts::Setting::Urban);
    RoadCrossSection {
        single_carriageway: false,
        width_metres: c.width() as f32,
        median_metres: c.median as f32,
        motor_lanes_per_direction: c.lanes_per_direction,
        motor_lane_width: c.lane_width as f32,
        shoulder_width: c.shoulder as f32,
        bike_lane_width: c.bike_lane as f32,
        inner_shoulder: c.inner_shoulder as f32,
        sidewalk_metres: c.sidewalk as f32,
    }
}

/// A one-lane ramp (单车道匝道), one way: a 3.5 m lane with a 0.75 m strip each
/// side inside the barriers, which is the deck the reference photographs of
/// Shenzhen and Shanghai show (CJJ 129). The lane is centred on the deck; a
/// ramp carries no footway and no cycle lane.
pub fn ramp_cross_section() -> RoadCrossSection {
    RoadCrossSection {
        single_carriageway: false,
        width_metres: 8.5,
        median_metres: 0.0,
        motor_lanes_per_direction: 1,
        motor_lane_width: 3.5,
        shoulder_width: 0.75,
        bike_lane_width: 0.0,
        inner_shoulder: 0.0,
        sidewalk_metres: 0.0,
    }
}

/// The ramp's declared width is its component sum, like every class's.
#[test]
fn ramp_width_matches_components() {
    let section = ramp_cross_section();
    assert!((section.width_metres - section.derived_width()).abs() < 1.0e-3);
}

/// The declared ribbon width must equal the component sum for every class.
#[test]
fn cross_section_widths_match_components() {
    for class in [
        ModernRoadClass::Expressway,
        ModernRoadClass::Arterial,
        ModernRoadClass::Collector,
        ModernRoadClass::Local,
    ] {
        let section = cross_section(class);
        assert!(
            (section.width_metres - section.derived_width()).abs() < 1.0e-3,
            "{class:?} declares {} m but its components occupy {} m",
            section.width_metres,
            section.derived_width(),
        );
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SdNode {
    pub id: u32,
    pub point: Point,
    /// Stable semantic role used by editors and renderers.  Keeping this on
    /// the SD graph means gateways, district centres and local junctions do
    /// not get flattened into anonymous grid vertices.
    pub role: String,
    /// Surveyed radius to the middle of a roundabout's circulating lanes.
    #[serde(default,skip_serializing_if="Option::is_none")]
    pub roundabout_radius_m: Option<f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SdRoad {
    pub id: u32,
    pub from: u32,
    pub to: u32,
    pub class: ModernRoadClass,
    pub bridge: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HdRoad {
    pub id: u32,
    pub sd_road: u32,
    #[serde(default,skip_serializing_if="Option::is_none")]
    pub survey: Option<RoadCrossSection>,
    pub class: ModernRoadClass,
    pub width_metres: f32,
    /// Physical central median (中央隔离带) width in metres; zero when the
    /// street is undivided.  Arterials and expressways in a Chinese city are
    /// always divided, locals never are.
    pub median_metres: f32,
    pub centreline: Vec<Point>,
    pub bridge: bool,
    pub layer: i8,
    /// A one-way road: an expressway ramp (匝道), driven from `from` to `to`.
    #[serde(default)]
    pub oneway: bool,
    pub lanes: Vec<HdLane>,
    pub connectors: Vec<RoadConnector>,
}

impl HdRoad {
    pub fn cross_section(&self) -> RoadCrossSection {
        if let Some(section) = self.survey {
            section
        } else if self.oneway {
            ramp_cross_section()
        } else {
            let mut section = cross_section(self.class);
            // Legacy metric plans only carried width and median. Recover
            // the lane width when the measured ribbon permits it.
            let delta = self.width_metres - section.width_metres
                - (self.median_metres - section.median_metres);
            let width = section.motor_lane_width + delta / (2. * section.motor_lanes_per_direction as f32);
            if (2.5..=4.25).contains(&width) && self.median_metres >= 0. {
                section.width_metres = self.width_metres;
                section.median_metres = self.median_metres;
                section.motor_lane_width = width;
            }
            section
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LaneUse {
    General,
    LeftTurn,
    Through,
    RightTurn,
    UTurn,
    Bus,
    Bike,
    Shoulder,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Movement {
    Left,
    Through,
    Right,
    UTurn,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TurnArrow {
    Straight,
    Left,
    Right,
    StraightLeft,
    StraightRight,
    UTurn,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MarkingKind {
    StopLine,
    Crosswalk,
    SolidEdge,
    DashedDivider,
    Arrow,
    YieldTriangle,
    GuideLine,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LaneMarking {
    pub kind: MarkingKind,
    pub arrow: Option<TurnArrow>,
    pub offset_metres: f32,
    pub length_metres: f32,
    pub dash_gap_metres: Option<f32>,
}

/// A lane is a semantic render primitive, not just a width count.  The
/// renderer can place exact lane lines and Chinese GB arrows from this data at
/// any zoom level without guessing from a broad road ribbon.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HdLane {
    pub id: String,
    pub direction: i8,
    pub index_from_curb: u8,
    pub use_type: LaneUse,
    pub width_metres: f32,
    pub offset_metres: f32,
    pub allowed_movements: Vec<Movement>,
    pub markings: Vec<LaneMarking>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoadConnector {
    pub id: String,
    pub from_road: u32,
    pub to_road: u32,
    pub node: u32,
    pub from_lane: Option<String>,
    pub to_lane: Option<String>,
    pub movement: Movement,
    pub centreline: Vec<Point>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum JunctionKind {
    Signalized,
    Channelized,
    Roundabout,
    GradeSeparated,
    /// Unsignalised: the major street runs through, the minor arms give way
    /// (让行). Collector against local, local against local.
    Priority,
    /// A local street on an arterial: the arterial's median runs straight
    /// across, so the side street turns right in and right out only (右进右出),
    /// and nobody crosses the arterial on foot here.
    RightInRightOut,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JunctionPhase {
    pub id: String,
    pub duration_s: f32,
    pub movements: Vec<String>,
    pub pedestrian: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SignalHead {
    pub id: String,
    pub road_id: u32,
    pub position: Point,
    pub height_metres: f32,
    pub aspects: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CityJunction {
    pub id: u32,
    pub node: u32,
    pub road_ids: Vec<u32>,
    pub kind: JunctionKind,
    pub phases: Vec<JunctionPhase>,
    pub signal_heads: Vec<SignalHead>,
    pub markings: Vec<LaneMarking>,
    pub crosswalks: Vec<Vec<Point>>,
    pub connectors: Vec<RoadConnector>,
    /// Movement pairs that would conflict if released simultaneously, ported
    /// from the source kernel's safety model.
    pub conflict_pairs: Vec<(String, String)>,
}
