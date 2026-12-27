//! The lane graph: trim radii, directed lanes, and the connectors that join
//! lanes on *different* roads through a junction.
//!
//! This is the module the previous port was missing.  Before it, a junction was
//! three points on a stub 12 m from the node and the renderer drew a 30 %-opacity
//! ghost ribbon; nothing connected a lane to any other lane, so there was no
//! through movement, no turn, and nothing for traffic to follow.  Everything
//! here is ported from the source kernel's `hd-map.js` so the derived topology
//! — and the geometry that expresses it — match the reference.

use std::collections::HashMap;

use urban::{
    CityFrameInfo, HdRoad, JunctionKind, ModernRoadClass, RoadCrossSection, SdNode, SdRoad,
};

use crate::math::{Path, Vec2, Vec3, cubic_points};
use crate::spec::{JunctionSpec, Movement, classify_movement, lane_movement_sets};
use worldgen_core::smootherstep;

/// Roadbed elevation of the carriageway surface, above the block datum.  Every
/// other surface in the crate is offset from this so kerbs, sidewalks and
/// parcels line up instead of floating.
pub const ROADBED_Y: f32 = 0.0;
/// Elevation of the junction box, identical to the roadbed: the box is
/// carriageway, not sidewalk.
pub const JUNCTION_Y: f32 = 0.0;
/// Structural deck thickness for a bridge or elevated road.
pub const BRIDGE_DECK: f32 = 1.25;
/// Pavement thickness for an at-grade road, drawn as the ribbon's skirt.
pub const ROAD_PAVEMENT: f32 = 0.25;
/// Vertical clearance an elevated road keeps above the road it crosses.  Only a
/// grade-separated crossing needs it; a bridge over water does not.
pub const STRUCTURE_HEIGHT: f32 = 6.4;
/// Deck surface of an expressway viaduct above the street it runs over: 5 m
/// of clearance for a bus and the signal heads under it (CJJ 37 gives 5.0 m
/// for motor traffic), a 2 m box girder and its surfacing. The reference
/// photographs of Shenzhen and Shanghai put the soffit at 7 - 8 m.
pub const VIADUCT_Y: f32 = 9.0;
/// The second deck level, where one expressway flies over another at a system
/// interchange: nine metres above the first, which leaves its soffit the same
/// 7 m above the lower deck that the lower deck's has above a street.
pub const VIADUCT2_Y: f32 = 18.0;
/// Grade a ramp falls at between its vertical curves (CJJ 129 allows 5 - 6 %
/// on a 40 km/h ramp; 4.5 % leaves a margin under the limit).
const RAMP_GRADE: f32 = 0.045;
/// Length of each vertical curve at the top and foot of a ramp.
const VERTICAL_CURVE_M: f32 = 40.0;
/// A ramp is level with the deck for this long past the end of its taper, so
/// the nose where it parts from the deck is flat.
const RAMP_HOLD_M: f32 = 30.0;
/// The box left where two streets meet end to end at grade.
const AIR_GAP_M: f32 = 0.5;
/// A ramp reaches the ground this far before the junction it lands at.
const RAMP_LANDING_M: f32 = 15.0;
/// Steepest longitudinal grade an elevated road may reach: 5 %, the design limit
/// this crate assumes for urban elevated roads.  A ramp steeper than this is
/// reported as a warning.
const MAX_GRADE: f32 = 0.05;
/// A deck lower than this is a causeway at quay level, not a bridge: 0.3 m.
/// A span too short to rise even this far within the grade limit rises less.
pub const MIN_DECK: f32 = 0.3;
/// Below this height a structure is a girder bridge with no towers or cables.
pub const LOW_DECK: f32 = 3.0;
/// Clearance a deck keeps above a road it passes over.
const CROSSING_CLEARANCE: f32 = 4.5;
/// Peak slope of `smootherstep`, relative to its average slope.  A ramp that
/// rises `h` over a run `r` has a steepest point of `SMOOTHSTEP_PEAK * h / r`.
const SMOOTHSTEP_PEAK: f32 = 1.875;

/// One directed motor lane, in travel direction, addressed by arc length.
#[derive(Debug, Clone)]
pub struct Lane {
    pub id: String,
    pub road: u32,
    /// Lane index counted from the median outward.
    pub index: u8,
    /// `+1` when the carriageway lies on the centreline's left normal.
    pub direction: i8,
    pub width: f32,
    pub offset: f32,
    pub use_kind: LaneUse,
    pub path: Path,
    pub from_node: u32,
    pub to_node: u32,
    pub allowed: Vec<Movement>,
    pub successors: Vec<String>,
    pub predecessors: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LaneUse {
    Through,
    LeftTurn,
    RightTurn,
    Bike,
    Shoulder,
}

/// A turn or through movement between two lanes on different roads.
#[derive(Debug, Clone)]
pub struct Connector {
    pub id: String,
    pub node: u32,
    pub from_lane: String,
    pub to_lane: String,
    pub movement: Movement,
    pub turn_degrees: f32,
    pub path: Path,
    pub width: f32,
}

/// One road end as it meets a junction.
#[derive(Debug, Clone, Copy)]
pub struct Port {
    pub road: u32,
    /// `true` when the node is the road's `from` end.
    pub at_start: bool,
    /// Direction out of the road into the junction: toward the node.
    pub dir: Vec2,
    /// Station of the kerb face on the untrimmed road.
    pub station: f32,
    pub left: Vec2,
    pub right: Vec2,
    pub outer_left: Vec2,
    pub outer_right: Vec2,
    pub angle: f32,
}

/// Everything geometric about one junction.
#[derive(Debug, Clone)]
pub struct Junction {
    pub node: u32,
    pub kind: JunctionKind,
    pub roundabout: bool,
    pub centre: Vec2,
    pub y: f32,
    pub radius: f32,
    /// A roundabout's circle and its central island, metres from `centre`
    /// (zero elsewhere).
    pub circle: f32,
    pub island: f32,
    pub ports: Vec<Port>,
    /// Kerb face of the junction box: each port's two kerb corners, then the
    /// kerb return to the next port.
    pub ring: Vec<Vec2>,
    /// The back of the footway all the way round: each port's two footway
    /// corners, then the footway's return to the next port.
    pub walk_ring: Vec<Vec2>,
    /// The corner after each port, in port order.
    pub corners: Vec<Corner>,
    pub warnings: Vec<String>,
}

/// One corner of a junction, between a port and the next one round.
#[derive(Debug, Clone)]
pub struct Corner {
    /// The kerb return, from this port's right kerb corner to the next port's
    /// left one, both included.
    pub kerb: Vec<Vec2>,
    /// The back of the footway round the corner, from this port's right
    /// footway corner to the next port's left one.
    pub walk: Vec<Vec2>,
    /// The corner turns toward the block behind it (a kerb return, or a
    /// roundabout's circle), so that block's corner is rounded off along
    /// `walk`.  An open corner (streets in line, or the outside of a bend)
    /// leaves the block as it is.
    pub rounds_block: bool,
}

/// A road with its cross-section resolved and both ends trimmed back to the
/// junction edge.
#[derive(Debug, Clone)]
pub struct Road {
    pub id: u32,
    pub class: ModernRoadClass,
    pub section: RoadCrossSection,
    pub from_node: u32,
    pub to_node: u32,
    pub layer: i8,
    pub bridge: bool,
    /// One way, from `from_node` to `to_node`: an expressway ramp.
    pub oneway: bool,
    /// Full centreline, kerb face to kerb face, including the junction boxes.
    pub centreline: Path,
    /// `centreline.trim(trim_start, length - trim_end)`.
    pub carriageway: Path,
    pub trim_start: f32,
    pub trim_end: f32,
    pub deck_thickness: f32,
    /// Height of the deck above roadbed at its highest point, in metres.  Zero for
    /// an at-grade road.  The deck is sized to the ramp the span can carry, so a
    /// short bridge is a low one.
    pub deck_height: f32,
    pub max_grade: f32,
    /// `true` when either end is a real crossing (degree ≥ 3), not a bend.
    pub crossing_start: bool,
    pub crossing_end: bool,
    /// Pedestrians cross the road at this end: a crosswalk and dropped kerbs at
    /// every at-grade junction of streets with footways, whether or not traffic
    /// stops there (`crossing_*` says that). A local street meeting a local
    /// street has its zebra too, as it does in town.
    pub walk_start: bool,
    pub walk_end: bool,
    /// Set-back from the junction edge at which longitudinal paint begins, in
    /// metres, on the **trimmed** `carriageway`.  The crossing, the stop line and
    /// the approach taper own the ground between the edge and this station, so
    /// this is where the road's own markings start.
    pub marking_start: f32,
    /// The same at the far end, as a set-back from that end's edge.
    pub marking_end: f32,
    pub lane_ids: Vec<String>,
    /// The approach widening (进口道展宽) at the start and at the end: an extra
    /// queue lane on the side whose traffic arrives at that end.
    pub widen: [Widening; 2],
}

/// One end of a road widened by a queue lane before its junction (CJJ 152
/// §4.2.13): full width for `hold` metres back from the junction edge, then
/// narrowing to nothing over `taper` metres. Everything outside the motor lanes
/// on that side (cycle lane, kerb, footway) moves out by the width.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Widening {
    pub width: f32,
    pub hold: f32,
    pub taper: f32,
}

impl Widening {
    /// The extra width `distance` metres back from the junction edge.
    pub fn at(&self, distance: f32) -> f32 {
        if self.width <= 0.0 {
            return 0.0;
        }
        if distance <= self.hold {
            return self.width;
        }
        let t = (1.0 - (distance - self.hold) / self.taper.max(1.0)).clamp(0.0, 1.0);
        self.width * t * t * (3.0 - 2.0 * t)
    }

    pub fn is_some(&self) -> bool {
        self.width > 0.0
    }
}

impl Road {
    /// A lateral offset at carriageway `station` moved out with the approach
    /// widening, if it lies at or beyond the motor lanes: where a roadside
    /// object at `lateral` really stands.
    pub fn kerbside(&self, station: f32, lateral: f32) -> f32 {
        if lateral.abs() < self.section.half_carriageway() - 0.45 {
            return lateral;
        }
        lateral + lateral.signum() * self.widening(station, lateral)
    }

    /// The extra width at carriageway `station` on the side `side` (the sign of a
    /// lateral offset): the start's inbound side is negative, the end's positive.
    pub fn widening(&self, station: f32, side: f32) -> f32 {
        if side < 0.0 {
            self.widen[0].at(station)
        } else {
            self.widen[1].at(self.carriageway.length() - station)
        }
    }

    /// Does this road get sidewalks, kerbs and street trees?  Elevated
    /// structures and motorways do not.
    pub fn has_sidewalk(&self) -> bool {
        self.layer == 0 && self.section.sidewalk_metres >= 1.0
    }

    pub fn is_motorway(&self) -> bool {
        self.class == ModernRoadClass::Expressway
    }

    /// Centreline to kerb face: the carriageway's half.
    pub fn half_width(&self) -> f32 {
        kerb_half(&self.section)
    }
}

/// The whole derived street network for one city.
#[derive(Debug, Default, Clone)]
pub struct Network {
    /// SD node count, so the router can size its distance table.
    pub node_count: usize,
    pub roads: Vec<Road>,
    pub lanes: Vec<Lane>,
    pub connectors: Vec<Connector>,
    pub junctions: Vec<Junction>,
    pub spec: JunctionSpec,
    /// Engineering problems found while deriving — an impossible ramp, a
    /// degenerate trim.  Reported, never hidden.
    pub warnings: Vec<String>,
    /// Nodes in the air, by node index: where decks meet with no junction box.
    pub air: Vec<bool>,
    road_by_id: HashMap<u32, usize>,
    lane_by_id: HashMap<String, usize>,
}

impl Network {
    pub fn road(&self, id: u32) -> Option<&Road> {
        self.road_by_id.get(&id).map(|index| &self.roads[*index])
    }

    pub fn lane(&self, id: &str) -> Option<&Lane> {
        self.lane_by_id.get(id).map(|index| &self.lanes[*index])
    }

    /// Is `node` in the air, where decks meet with no junction box?
    pub fn is_air(&self, node: u32) -> bool {
        self.air.get(node as usize).copied().unwrap_or(false)
    }

    /// The part of the network near the plan square `[min, max]`: every road
    /// any of whose carriageway comes within `margin` of it, every junction
    /// whose box does, and their lanes and movements. Each element is the
    /// whole network's own, derived once for the whole town, so two tiles cut
    /// from one network agree exactly where they meet. Derived from a tile's
    /// own neighbourhood, a viaduct's deck heights (set along the whole chain
    /// of decks) came out different on either side of a tile's edge.
    pub fn near(&self, min: [f32; 2], max: [f32; 2], margin: f32) -> Network {
        let close = |p: Vec2, reach: f32| {
            p.x >= min[0] - margin - reach
                && p.x <= max[0] + margin + reach
                && p.y >= min[1] - margin - reach
                && p.y <= max[1] + margin + reach
        };
        let mut out = Network {
            node_count: self.node_count,
            spec: self.spec,
            warnings: self.warnings.clone(),
            air: self.air.clone(),
            ..Network::default()
        };
        for road in &self.roads {
            let length = road.centreline.length();
            let steps = ((length / 10.0).ceil() as usize).max(1);
            let reach = road.section.half_width() + 30.0;
            if (0..=steps).any(|k| {
                close(
                    road.centreline.plan_at(length * k as f32 / steps as f32),
                    reach,
                )
            }) {
                out.road_by_id.insert(road.id, out.roads.len());
                out.roads.push(road.clone());
            }
        }
        out.junctions = self
            .junctions
            .iter()
            .filter(|j| close(j.centre, j.radius + 30.0))
            .cloned()
            .collect();
        for lane in self
            .lanes
            .iter()
            .filter(|lane| out.road_by_id.contains_key(&lane.road))
        {
            out.lane_by_id.insert(lane.id.clone(), out.lanes.len());
            out.lanes.push(lane.clone());
        }
        out.connectors = self
            .connectors
            .iter()
            .filter(|c| {
                out.lane_by_id.contains_key(&c.from_lane) && out.lane_by_id.contains_key(&c.to_lane)
            })
            .cloned()
            .collect();
        out
    }

    pub fn junction(&self, node: u32) -> Option<&Junction> {
        self.junctions.iter().find(|junction| junction.node == node)
    }

    /// Lanes arriving at `node`.
    pub fn incoming(&self, node: u32) -> impl Iterator<Item = &Lane> {
        self.lanes.iter().filter(move |lane| lane.to_node == node)
    }

    /// Lanes leaving `node`.
    pub fn outgoing(&self, node: u32) -> impl Iterator<Item = &Lane> {
        self.lanes.iter().filter(move |lane| lane.from_node == node)
    }

    /// Roads incident to `node`.
    pub fn incident_roads(&self, node: u32) -> Vec<u32> {
        let mut result = Vec::new();
        for road in &self.roads {
            if road.from_node == node || road.to_node == node {
                result.push(road.id);
            }
        }
        result
    }

    /// Every lane that is a legal successor of `lane`, resolved through the
    /// connector graph.  Traffic follows this and nothing else.
    pub fn successors_of(&self, lane: &Lane) -> Vec<&Lane> {
        lane.successors
            .iter()
            .filter_map(|id| self.lane(id))
            .collect()
    }

    /// Largest legibility threshold: a junction narrower than this is really a
    /// bend, and drawing a box there is what shreds a street into fragments.
    pub fn max_trim(&self) -> f32 {
        self.junctions.iter().map(|j| j.radius).fold(0.0, f32::max)
    }
}

/// How a road's lanes map onto the movements they can make.
///
/// `index` is counted **from the median outward**, which is the order the
/// source kernel uses (`s = -(medW/2 + (k + 0.5) * laneW)`, k from 0) and the
/// order the `Lane::index` contract states.  Getting it backwards is not a
/// cosmetic bug: the innermost lane is the one that may turn left across oncoming
/// traffic and the curb lane is the one that carries the non-motorized lane and
/// the kerbside stop, so a swap paints a left-turn arrow in the kerb lane and
/// draws the waiting box in the wrong place.
fn lane_use_for(count: u8, index: u8) -> (LaneUse, Vec<Movement>) {
    let outermost = count.saturating_sub(1);
    match (count, index) {
        // Three lanes or more: the median lane is the protected left.
        (c, 0) if c >= 3 => (LaneUse::LeftTurn, vec![Movement::Left, Movement::Straight]),
        // The curb lane is the through-and-right lane on every undivided road.
        (_, i) if i == outermost && count >= 2 => (
            LaneUse::RightTurn,
            vec![Movement::Straight, Movement::Right],
        ),
        // A two-lane approach has no protected left, so its median lane is
        // shared: left and straight together, as Chinese practice has it.
        (2, 0) => (LaneUse::Through, vec![Movement::Left, Movement::Straight]),
        _ => (LaneUse::Through, vec![Movement::Straight]),
    }
}

/// Derive the whole network from the SD/HD plan.
pub fn derive(
    nodes: &[SdNode],
    sd_roads: &[SdRoad],
    hd_roads: &[HdRoad],
    frame: CityFrameInfo,
    spec: JunctionSpec,
    // Nothing in the network is random any more: roundabouts are chosen by
    // where they stand. Kept so callers stay as they are.
    _seed: u32,
) -> Network {
    // A street the plan drew as a chain of short pieces, one per bend, is one
    // street: built piece by piece it was trimmed at every bend, so its median,
    // markings and kerbs broke every 80 - 100 m.
    let (sd_merged, hd_merged) = merge_continuations(nodes.len(), sd_roads, hd_roads);
    let (sd_roads, hd_roads) = (sd_merged.as_slice(), hd_merged.as_slice());
    let mut network = Network {
        node_count: nodes.len(),
        spec,
        ..Network::default()
    };
    let local: Vec<Vec2> = nodes
        .iter()
        .map(|node| {
            let [x, z] = frame.to_local(node.point);
            Vec2::new(x, z)
        })
        .collect();

    // --- incidence -----------------------------------------------------------
    let mut incidence: Vec<Vec<u32>> = vec![Vec::new(); nodes.len()];
    let sd_by_id: HashMap<u32, &SdRoad> = sd_roads.iter().map(|road| (road.id, road)).collect();
    for road in sd_roads {
        if let Some(list) = incidence.get_mut(road.from as usize) {
            list.push(road.id);
        }
        if let Some(list) = incidence.get_mut(road.to as usize) {
            list.push(road.id);
        }
    }

    // --- elevation of each node ---------------------------------------------
    // A node every road of which is on a structure is in the air: where an
    // expressway's ramps leave and join it, or where two pieces of a viaduct
    // meet. It has no junction box; the decks meet there at viaduct height.
    let layer_of_road: HashMap<u32, i8> =
        hd_roads.iter().map(|road| (road.id, road.layer)).collect();
    let air: Vec<bool> = incidence
        .iter()
        .map(|list| {
            list.len() >= 2
                && list
                    .iter()
                    .all(|id| layer_of_road.get(id).copied().unwrap_or(0) != 0)
                && list
                    .iter()
                    .all(|id| sd_by_id.get(id).is_some_and(|road| !road.bridge))
        })
        .collect();
    // A deck node stands at the level of the main line through it (a ramp
    // runs level into whichever deck it joins); one with ramps only, at the
    // highest of them.
    let oneway_of: HashMap<u32, bool> = hd_roads.iter().map(|r| (r.id, r.oneway)).collect();
    let level_y = |layer: i8| match layer {
        0 => ROADBED_Y,
        1 => VIADUCT_Y,
        _ => VIADUCT2_Y,
    };
    let air_y: Vec<f32> = incidence
        .iter()
        .enumerate()
        .map(|(index, list)| {
            if !air[index] {
                return ROADBED_Y;
            }
            let layer_of = |id: &u32| layer_of_road.get(id).copied().unwrap_or(0);
            let mains = list
                .iter()
                .filter(|id| !oneway_of.get(id).copied().unwrap_or(false));
            let layer = mains
                .map(layer_of)
                .max()
                .unwrap_or_else(|| list.iter().map(layer_of).max().unwrap_or(0));
            level_y(layer)
        })
        .collect();
    let node_y = |node: usize| air_y[node];
    network.air = air.clone();

    // --- junction control -----------------------------------------------------
    // Decided from the streets meeting at a node, before anything is drawn, so a
    // street end knows whether it stops, gives way or runs straight through.
    let layer_of: HashMap<u32, i8> = hd_roads.iter().map(|road| (road.id, road.layer)).collect();
    let ramp_ids: std::collections::HashSet<u32> = hd_roads
        .iter()
        .filter(|road| road.oneway && road.class == ModernRoadClass::Expressway)
        .map(|road| road.id)
        .collect();
    let control: Vec<Control> = incidence
        .iter()
        .map(|list| {
            let classes: Vec<ModernRoadClass> = list
                .iter()
                .filter_map(|id| sd_by_id.get(id))
                .filter(|road| layer_of.get(&road.id).copied().unwrap_or(0) == 0)
                .map(|road| road.class)
                .collect();
            // Where ramps come down to a street, the terminal is signalised (a
            // diamond's two terminals run as one coordinated pair) and the
            // street is the major road through it.
            if list.iter().any(|id| ramp_ids.contains(id)) {
                return Control {
                    kind: JunctionKind::Signalized,
                    major: classes
                        .iter()
                        .map(|class| class_rank(*class))
                        .min()
                        .unwrap_or(1),
                    terminal: true,
                };
            }
            control_for(&classes)
        })
        .collect();
    let mut control = space_median_openings(control, &incidence, &sd_by_id, hd_roads, frame);
    let roundabouts = plan_roundabouts(nodes, &incidence, &air, hd_roads);
    for node in roundabouts.keys() {
        control[*node].kind = JunctionKind::Roundabout;
    }
    let control = control;

    let sections: HashMap<u32, RoadCrossSection> = hd_roads
        .iter()
        .map(|road| (road.id, road.cross_section()))
        .collect();

    // --- trims ----------------------------------------------------------------
    // Each street end stops where its own corners need it (`corner::trims`):
    // well back at an acute corner, close in at an obtuse one, so every kerb
    // return is a true arc tangent to both kerbs and no two footways overlap.
    // A node in the air keeps a hair of a gap, so the lane joining two decks
    // has a length.
    //
    // Twice: an approach widening needs the length the street has left
    // between its trims, and a widened kerb in turn asks its corners for a
    // little more trim.
    let hd_by_id: HashMap<u32, &HdRoad> = hd_roads.iter().map(|road| (road.id, road)).collect();
    let trim_all = |widen: &HashMap<(u32, bool), Widening>| {
        let mut radius = vec![0.0_f32; nodes.len()];
        let mut trims: HashMap<(u32, bool), f32> = HashMap::new();
        for (index, list) in incidence.iter().enumerate() {
            if air[index] {
                // Decks that meet in the air run on into each other: a gap
                // between them is a slot through the viaduct to the ground.
                radius[index] = 0.0;
                continue;
            }
            if list.len() == 1 {
                // A dead end that the plan left running into another street (a
                // street cut short, its end not moved off the road it was cut
                // from) stops behind that street's footway instead.
                if let Some(trim) = dead_end_clearance(
                    index, list[0], &local, &incidence, &sd_by_id, &hd_by_id, frame,
                ) {
                    trims.insert(
                        (
                            list[0],
                            sd_by_id
                                .get(&list[0])
                                .is_some_and(|r| r.from as usize == index),
                        ),
                        trim,
                    );
                    radius[index] = trim;
                }
                continue;
            }
            if list.len() < 2 {
                continue;
            }
            // (road, at_start, arm, length, where a roundabout arm stops)
            let mut arms: Vec<(u32, bool, crate::corner::Arm, f32, f32)> = Vec::new();
            for id in list {
                let (Some(sd), Some(hd), Some(section)) =
                    (sd_by_id.get(id), hd_by_id.get(id), sections.get(id))
                else {
                    continue;
                };
                if !is_port(hd) || sd.from == sd.to {
                    continue;
                }
                let at_start = sd.from as usize == index;
                let mut line: Vec<Vec2> = hd
                    .centreline
                    .iter()
                    .map(|point| {
                        let [x, z] = frame.to_local(*point);
                        Vec2::new(x, z)
                    })
                    .collect();
                if line.len() < 2 {
                    continue;
                }
                if !at_start {
                    line.reverse();
                }
                let path = Path::flat(line);
                let length = path.length();
                let probe = path.plan_at((length * 0.3).min(12.0));
                let dir = (probe - local[index]).normalize();
                if !dir.is_finite() || dir.length_squared() < 0.5 {
                    continue;
                }
                let half = kerb_half(section);
                let fit = roundabouts
                    .get(&index)
                    .map_or(0.0, |r| r.fit(&path, local[index], half, length * 0.45));
                arms.push((
                    *id,
                    at_start,
                    crate::corner::Arm {
                        dir,
                        kerb: half,
                        walk: half + section.sidewalk_metres,
                        radius: kerb_return_radius(hd.class, hd.oneway),
                        widen: widen.get(&(*id, at_start)).map_or(0.0, |w| w.width),
                    },
                    length,
                    fit,
                ));
            }
            arms.sort_by(|a, b| a.2.dir.angle().total_cmp(&b.2.dir.angle()));
            let geometry: Vec<crate::corner::Arm> = arms.iter().map(|arm| arm.2).collect();
            // A roundabout's arms stop where their kerbs leave the entry
            // curve that joins them to its circle.
            let wanted = match roundabouts.get(&index) {
                Some(_) => arms.iter().map(|arm| arm.4).collect(),
                None => crate::corner::trims(&geometry),
            };
            // A crossing keeps at least a metre of box; two streets meeting end to
            // end, half a metre, as two decks do.
            let floor = if arms.len() >= 3 { 1.0 } else { AIR_GAP_M };
            for (k, (id, at_start, _, length, _)) in arms.iter().enumerate() {
                let value = wanted[k].max(floor).min(length * 0.45);
                trims.insert((*id, *at_start), value);
                radius[index] = radius[index].max(value);
            }
        }
        (radius, trims)
    };
    let (_, unwidened) = trim_all(&HashMap::new());
    let widen = plan_widening(
        &incidence, &air, &control, &sd_by_id, hd_roads, frame, &unwidened,
    );
    let (radius, trims) = trim_all(&widen);

    // The main line's decks, for laying ramps flush against them.
    // Each with its level: a ramp lies against the deck it joins, not against
    // the other expressway that crosses over or under it at a system interchange.
    let decks: Vec<(_, Vec<Vec2>)> = hd_roads
        .iter()
        .filter(|road| road.class == ModernRoadClass::Expressway && !road.oneway && road.layer != 0)
        .map(|road| {
            (
                road.layer,
                road.centreline
                    .iter()
                    .map(|point| {
                        let [x, z] = frame.to_local(*point);
                        Vec2::new(x, z)
                    })
                    .collect(),
            )
        })
        .collect();

    // A merged road can turn many corners. Keep each ground segment in
    // metres so a bridge meets the street where the mesh actually lies.
    let mut ground_segments = Vec::new();
    for road in hd_roads.iter().filter(|r| r.layer == 0) {
        let mut points = road.centreline.iter().map(|p| {
            let [x, z] = frame.to_local(*p);
            Vec2::new(x, z)
        });
        if let Some(mut a) = points.next() {
            for b in points {
                ground_segments.push((a, b, sections[&road.id].width_metres));
                a = b;
            }
        }
    }

    // --- roads ---------------------------------------------------------------
    for hd in hd_roads {
        let Some(sd) = sd_by_id.get(&hd.id) else {
            continue;
        };
        let from_index = sd.from as usize;
        let to_index = sd.to as usize;
        if from_index >= local.len() || to_index >= local.len() || from_index == to_index {
            continue;
        }
        let section = hd.cross_section();
        let path_points: Vec<Vec2> = hd
            .centreline
            .iter()
            .map(|point| {
                let [x, z] = frame.to_local(*point);
                Vec2::new(x, z)
            })
            .collect();
        if path_points.len() < 2 {
            continue;
        }
        // An elevated road gets its height per vertex, and a plan centreline can
        // be as sparse as its two ends and a midpoint. Interpolating a ramp
        // between such vertices is a straight ramp from the junction to the crown,
        // which leaves the carriageway hanging metres off the ground at the
        // junction. A vertex every three metres lets the ramp ease in properly and
        // meet the junction at road level.
        let path_points: Vec<Vec2> = if hd.layer != 0 {
            let mut dense = vec![path_points[0]];
            for pair in path_points.windows(2) {
                let steps = ((pair[0].distance(pair[1]) / 3.0).ceil() as usize).max(1);
                for step in 1..=steps {
                    let t = step as f32 / steps as f32;
                    dense.push(pair[0] * (1.0 - t) + pair[1] * t);
                }
            }
            dense
        } else {
            path_points
        };
        // A ramp leaving or joining the deck in the air starts flush against
        // the deck it serves and peels away from it, whatever line the planner
        // drew for it against the main line before that was smoothed.
        let path_points = if hd.oneway {
            let mut line = path_points;
            for (node, at_start) in [(from_index, true), (to_index, false)] {
                if !air[node] {
                    continue;
                }
                let start = if at_start {
                    line[0]
                } else {
                    line[line.len() - 1]
                };
                let beside = incidence[node]
                    .iter()
                    .filter(|id| **id != hd.id)
                    .filter_map(|id| hd_by_id.get(id))
                    .filter(|road| !road.oneway)
                    .map(|road| {
                        let plan: Vec<Vec2> = road
                            .centreline
                            .iter()
                            .map(|point| {
                                let [x, z] = frame.to_local(*point);
                                Vec2::new(x, z)
                            })
                            .collect();
                        let half = kerb_half(&road.cross_section());
                        (
                            crate::math::distance_to_polyline(start, &plan),
                            plan,
                            half,
                            road.layer,
                        )
                    })
                    .min_by(|a, b| a.0.total_cmp(&b.0));
                if let Some((_, _, half_main, level)) = beside {
                    let same_level: Vec<Vec<Vec2>> = decks
                        .iter()
                        .filter(|(layer, _)| *layer == level)
                        .map(|(_, deck)| deck.clone())
                        .collect();
                    if !at_start {
                        line.reverse();
                    }
                    merge_ramp(&mut line, &same_level, half_main, kerb_half(&section));
                    if !at_start {
                        line.reverse();
                    }
                }
            }
            line
        } else {
            path_points
        };
        let full_length = Path::flat(path_points.clone()).length();
        if full_length < 6.0 {
            continue;
        }
        let trim_start = trims
            .get(&(hd.id, true))
            .copied()
            .unwrap_or(radius[from_index]);
        let trim_end = trims
            .get(&(hd.id, false))
            .copied()
            .unwrap_or(radius[to_index]);
        // A street too short for both its trims keeps six metres between the
        // boxes rather than vanishing and leaving a hole between them.
        let room = full_length - 6.0;
        let (trim_start, trim_end) = if trim_start + trim_end > room {
            let k = room / (trim_start + trim_end).max(1.0e-3);
            (trim_start * k, trim_end * k)
        } else {
            (trim_start, trim_end)
        };

        // Elevated roads ramp up away from the junction and hold a plateau
        // across whatever they cross, so a bridge never dips into traffic.
        let elevated = hd.layer != 0;
        let mut rise_end = full_length * 0.4;
        let mut fall_start = full_length * 0.6;
        let mut crosses_road = false;
        if elevated {
            let crossings = crossing_stations(&path_points, full_length, &ground_segments);
            crosses_road = !crossings.is_empty();
            if crossings.is_empty() {
                // A pure river crossing has nothing to attach to, so the plateau
                // sits at mid-span.  That is the best place for it, but it cannot
                // rescue a span too short for its deck: no plateau position does,
                // see the bound in the grade warning below.
                rise_end = full_length * 0.5 - 5.0;
                fall_start = full_length * 0.5 + 5.0;
            } else {
                rise_end = crossings
                    .iter()
                    .map(|(station, width)| station - width * 0.5 - 10.0)
                    .fold(f32::INFINITY, f32::min);
                fall_start = crossings
                    .iter()
                    .map(|(station, width)| station + width * 0.5 + 10.0)
                    .fold(f32::NEG_INFINITY, f32::max);
            }
        }
        let start_y = ROADBED_Y;
        let end_y = ROADBED_Y;
        let rise_len = (rise_end - trim_start - 10.0).max(1.0);
        let fall_len = (full_length - trim_end - 10.0 - fall_start).max(1.0);
        // The tallest deck whose ramps stay within the grade limit.  A ramp that
        // rises `h` over `r` peaks at `SMOOTHSTEP_PEAK * h / r`, so the limit gives
        // `h <= MAX_GRADE * r / SMOOTHSTEP_PEAK` on the shorter of the two ramps.
        // A span too short for a ramp takes the causeway floor and reports below.
        // An expressway flies over at viaduct height; any other structure at the
        // height its clearance needs.
        let ceiling = if hd.class == ModernRoadClass::Expressway {
            VIADUCT_Y
        } else {
            STRUCTURE_HEIGHT
        };
        let (y_from, y_to) = (node_y(from_index), node_y(to_index));
        // A deck that meets another in the air: level between two air nodes, or
        // a ramp from the deck to the ground (`RampProfile`).
        let ramp = (elevated && (y_from > 0.0 || y_to > 0.0))
            .then(|| RampProfile::new(full_length, trim_start, trim_end, y_from, y_to));
        let deck = if let Some(ramp) = &ramp {
            ramp.top
        } else if elevated {
            let carried = MAX_GRADE * rise_len.min(fall_len) / SMOOTHSTEP_PEAK;
            if carried < MIN_DECK {
                carried.max(0.0)
            } else {
                carried.min(ceiling)
            }
        } else {
            0.0
        };
        // Elevate along each centreline vertex's own station so a bridge ramps
        // up away from the junction, holds a plateau across whatever it
        // crosses, and comes back down before the next one.
        let mut vertices: Vec<Vec3> = Vec::with_capacity(path_points.len());
        let mut station = 0.0_f32;
        for index in 0..path_points.len() {
            if index > 0 {
                station += path_points[index - 1].distance(path_points[index]);
            }
            let elevation = if let Some(ramp) = &ramp {
                ramp.height(station)
            } else if elevated {
                let rise = smootherstep((station - trim_start - 10.0) / rise_len);
                let fall = smootherstep((full_length - trim_end - 10.0 - station) / fall_len);
                let t = station / full_length.max(1.0);
                start_y + (end_y - start_y) * t + deck * rise.min(fall)
            } else {
                ROADBED_Y
            };
            vertices.push(Vec3::from_plan(path_points[index], elevation));
        }

        let centreline = Path::new(vertices);
        let carriageway = centreline.trim(trim_start, full_length - trim_end);
        // An end is a controlled approach (a crosswalk and a stop or give-way
        // line) at a signal, and at an unsignalised junction only when it is a
        // minor arm: the major street runs through without stopping.
        // Decks meeting in the air are a merge or a diverge: no one stops there.
        let controlled = |node: usize| {
            !air[node] && incidence[node].len() > 2 && {
                let c = control[node];
                // A roundabout's entries give way at the circle, not at a stop line.
                c.kind != JunctionKind::Roundabout
                    && (c.kind == JunctionKind::Signalized || class_rank(hd.class) > c.major)
            }
        };
        let crossing_start = controlled(from_index);
        let crossing_end = controlled(to_index);
        // A crossing for people at every junction of streets with footways,
        // except across a major street whose median runs unbroken past a
        // right-in, right-out side street: no one is meant to cross there.
        let footways = hd.layer == 0 && section.sidewalk_metres >= 1.0;
        let walked = |node: usize| {
            footways && !air[node] && incidence[node].len() > 2 && {
                let c = control[node];
                c.kind != JunctionKind::RightInRightOut || class_rank(hd.class) > c.major
            }
        };
        let (mut walk_start, mut walk_end) = (walked(from_index), walked(to_index));
        // A link too short for two crossings has one, at its controlled end
        // if only one is, else at its start: two zebras back to back, their
        // kerbs dropped into each other, is not a street anyone builds.
        let room =
            2.0 * (spec.crosswalk_centre(hd.class) + spec.crosswalk_depth(hd.class) * 0.5) + 4.0;
        if walk_start && walk_end && carriageway.length() < room {
            if crossing_end && !crossing_start {
                walk_start = false;
            } else {
                walk_end = false;
            }
        }
        // A bridge over another road must clear it.  A deck the span cannot lift
        // to that height would drive through the road below, so say so.
        if crosses_road && deck < CROSSING_CLEARANCE {
            network.warn(format!(
                "road {} crosses a road on a {:.1} m deck, below the {:.1} m clearance it needs; the planner should lengthen the span",
                hd.id, deck, CROSSING_CLEARANCE
            ));
        }
        let max_grade = centreline.max_grade();
        if max_grade > MAX_GRADE {
            // Reported rather than silently accepted.  A span this short cannot
            // carry even a causeway at the grade limit: the planner should lengthen
            // the span or not cross the water here.
            network.warn(format!(
                "road {} reaches {:.1}% grade on a {:.1} m deck; its {:.0} m span is too short for a ramp at {:.1}%",
                hd.id,
                max_grade * 100.0,
                deck,
                carriageway.length(),
                MAX_GRADE * 100.0
            ));
        }
        // Longitudinal paint ends behind the stop bar. A deeper crossing
        // pushes that bar back, including on an off-ramp terminal.
        let setback = |controlled: bool, walked: bool| {
            if controlled {
                spec.stop_line_at(hd.class) + spec.stop_line_width * 0.5
            } else if walked {
                spec.crosswalk_centre(hd.class) + spec.crosswalk_depth(hd.class) * 0.5 + 0.4
            } else {
                0.5
            }
        };
        let id = hd.id;
        network.roads.push(Road {
            id,
            class: hd.class,
            section,
            from_node: sd.from,
            to_node: sd.to,
            layer: hd.layer,
            bridge: hd.bridge,
            oneway: hd.oneway,
            centreline,
            carriageway,
            trim_start,
            trim_end,
            deck_thickness: if elevated { BRIDGE_DECK } else { ROAD_PAVEMENT },
            deck_height: deck,
            max_grade,
            crossing_start,
            crossing_end,
            walk_start,
            walk_end,
            marking_start: setback(crossing_start, walk_start),
            marking_end: setback(crossing_end, walk_end),
            lane_ids: Vec::new(),
            widen: [
                widen.get(&(id, true)).copied().unwrap_or_default(),
                widen.get(&(id, false)).copied().unwrap_or_default(),
            ],
        });
        network.road_by_id.insert(id, network.roads.len() - 1);
    }

    // --- lanes ---------------------------------------------------------------
    // A lane path starts and ends exactly at the kerb face of the junction box,
    // so its arc length is the distance a vehicle actually travels between two
    // decision points.
    for road_index in 0..network.roads.len() {
        let (road_id, section, from_node, to_node) = {
            let road = &network.roads[road_index];
            (road.id, road.section, road.from_node, road.to_node)
        };
        let surface = crate::street::Carriageway::for_road(&network.roads[road_index], &spec);
        let length = surface.length;
        let stations = surface.stations(0.0, length, 10.0);
        let count = section.motor_lanes_per_direction;
        let oneway = network.roads[road_index].oneway;
        let mut ids = Vec::with_capacity((count as usize + 1) * 2);
        // A one-way ramp has lanes in its own direction only, centred on its deck.
        let directions: &[i8] = if oneway { &[1] } else { &[1, -1] };
        for &direction in directions {
            for index in 0..count {
                // `RoadCrossSection::lane_offset` counts from the *kerb* inward,
                // which is the opposite of this crate's `Lane::index` contract
                // and of the source kernel's lane order.  Converting here, once,
                // is what keeps `index == 0` meaning "the median lane" for the
                // arrow stencils, the waiting box, the guide lanes and the
                // exported payload alike.
                let offset = if oneway {
                    // Index 0 on the driver's left, as on a carriageway with a
                    // median: the kerb side is the centreline's left normal.
                    (index as f32 - (count as f32 - 1.0) * 0.5) * section.motor_lane_width
                } else {
                    section.lane_offset(direction, count - 1 - index)
                };
                // Sample the same mitred bends, deck grades and crown as the
                // asphalt. Vehicle poses are measured at the tyre contact plane.
                let mut points: Vec<_> = stations
                    .iter()
                    .map(|&station| surface.point(station, offset, 0.0))
                    .collect();
                if direction < 0 {
                    // Right-hand traffic: the `+1` carriageway runs forward along
                    // the centreline, the `-1` one runs back.
                    points.reverse();
                }
                let path = Path::new(points);
                let (use_kind, _) = lane_use_for(count, index);
                let id = format!(
                    "road/{road_id}/lane/{}/{index}",
                    if direction > 0 { "f" } else { "b" }
                );
                ids.push(id.clone());
                network.lanes.push(Lane {
                    id,
                    road: road_id,
                    index,
                    direction,
                    width: section.motor_lane_width,
                    offset,
                    use_kind,
                    path,
                    from_node: if direction > 0 { from_node } else { to_node },
                    to_node: if direction > 0 { to_node } else { from_node },
                    allowed: Vec::new(),
                    successors: Vec::new(),
                    predecessors: Vec::new(),
                });
            }
            // An approach widening: a queue lane outside the curb lane over the
            // last stretch before the junction this direction arrives at. It is
            // a lane of the whole road, running in the curb lane until the taper
            // and then drawing out to its own place, so the route graph reaches
            // it the way a driver does, by keeping right.
            let widen = network.roads[road_index].widen;
            let arriving = widen[usize::from(direction > 0)];
            if arriving.is_some() && !oneway {
                let curb = section.lane_offset(direction, 0).abs();
                let full = section.half_carriageway() + arriving.width * 0.5;
                let road = &network.roads[road_index];
                let mut points: Vec<Vec3> = Vec::with_capacity(stations.len());
                for &station in &stations {
                    let share = road.widening(station, f32::from(direction)) / arriving.width;
                    let offset = f32::from(direction) * (curb + (full - curb) * share);
                    points.push(surface.point_at_lateral(station, offset, 0.0));
                }
                if direction < 0 {
                    points.reverse();
                }
                let index = count;
                let id = format!(
                    "road/{road_id}/lane/{}/{index}",
                    if direction > 0 { "f" } else { "b" }
                );
                ids.push(id.clone());
                network.lanes.push(Lane {
                    id,
                    road: road_id,
                    index,
                    direction,
                    width: arriving.width,
                    offset: f32::from(direction) * full,
                    use_kind: LaneUse::RightTurn,
                    path: Path::new(points),
                    from_node: if direction > 0 { from_node } else { to_node },
                    to_node: if direction > 0 { to_node } else { from_node },
                    allowed: Vec::new(),
                    successors: Vec::new(),
                    predecessors: Vec::new(),
                });
            }
            if let Some(offset) = section.bike_offset(direction) {
                // Out with the kerb where an approach widening moves it.
                let mut points: Vec<_> = stations
                    .iter()
                    .map(|&station| surface.point(station, offset, 0.0))
                    .collect();
                if direction < 0 {
                    points.reverse();
                }
                let id = format!(
                    "road/{road_id}/lane/{}/bike",
                    if direction > 0 { "f" } else { "b" }
                );
                ids.push(id.clone());
                network.lanes.push(Lane {
                    id,
                    road: road_id,
                    index: 0,
                    direction,
                    width: section.bike_lane_width,
                    offset,
                    use_kind: LaneUse::Bike,
                    path: Path::new(points),
                    from_node: if direction > 0 { from_node } else { to_node },
                    to_node: if direction > 0 { to_node } else { from_node },
                    allowed: vec![Movement::Straight],
                    successors: Vec::new(),
                    predecessors: Vec::new(),
                });
            }
        }
        network.roads[road_index].lane_ids = ids;
    }

    // --- connectors ----------------------------------------------------------
    for node_index in 0..local.len() {
        let node = node_index as u32;
        if air[node_index] {
            free_flow_connectors(&mut network, node);
            continue;
        }
        if incidence[node_index].len() == 1 {
            if !network.road(incidence[node_index][0]).is_some_and(Road::is_motorway) {
                dead_end_turns(&mut network,node);
            }
            continue;
        }
        let incoming: Vec<usize> = network
            .lanes
            .iter()
            .enumerate()
            .filter(|(_, lane)| {
                lane.to_node == node && !matches!(lane.use_kind, LaneUse::Bike | LaneUse::Shoulder)
            })
            .map(|(index, _)| index)
            .collect();
        if incoming.is_empty() {
            continue;
        }
        let outgoing: Vec<usize> = network
            .lanes
            .iter()
            .enumerate()
            .filter(|(_, lane)| lane.from_node == node)
            .map(|(index, _)| index)
            .collect();
        if outgoing.is_empty() {
            continue;
        }
        for &lane_index in &incoming {
            let lane = network.lanes[lane_index].clone();
            let dir = lane.path.tangent_at(lane.path.length() - 0.01);
            if dir.length_squared() < 0.5 {
                continue;
            }
            // Every candidate is a lane on a *different* road, so a U-turn back
            // down the same carriageway is never generated.
            let mut candidates: Vec<(usize, Movement, f32, Vec2)> = Vec::new();
            let here = control[node_index];
            let rank_of = |road: u32| network.road(road).map(|r| class_rank(r.class)).unwrap_or(3);
            for &target_index in &outgoing {
                let target = &network.lanes[target_index];
                // Across an unbroken median only right turns are made: out of the
                // side street, and into it.
                if here.kind == JunctionKind::RightInRightOut && local.len() > node_index {
                    let into_minor = rank_of(target.road) > here.major;
                    let from_minor = rank_of(lane.road) > here.major;
                    if into_minor || from_minor {
                        let out = target.path.tangent_at(0.01);
                        if classify_movement(dir, out).0 != Movement::Right {
                            continue;
                        }
                    }
                }
                if target.road == lane.road
                    || target.use_kind != LaneUse::Through
                        && target.use_kind != LaneUse::LeftTurn
                        && target.use_kind != LaneUse::RightTurn
                {
                    continue;
                }
                let out = target.path.tangent_at(0.01);
                if out.length_squared() < 0.5 {
                    continue;
                }
                let (movement, degrees) = classify_movement(dir, out);
                if movement == Movement::UTurn {
                    continue;
                }
                candidates.push((target_index, movement, degrees, out));
            }
            if candidates.is_empty() {
                continue;
            }
            let available: Vec<Movement> = {
                let mut list: Vec<Movement> = candidates.iter().map(|c| c.1).collect();
                list.sort();
                list.dedup();
                list
            };
            let inbound_on_road = network
                .lanes
                .iter()
                // Motor lanes only: the cycle lane has no movements of its own,
                // and counted in it would push the right turn onto a lane index
                // no lane has.
                .filter(|other| {
                    other.road == lane.road
                        && other.to_node == node
                        && other.use_kind != LaneUse::Bike
                })
                .count();
            // Reserved turn bays, decided **per approach** and not per lane.
            //
            // `armLaneMovementSets` in the source kernel hands the whole arm one
            // pair of counts, and `laneMovementSets` then distributes them.  The
            // port first derived them from whichever lane happened to be
            // iterating, so a three-lane approach produced three different
            // distributions and the curb lane came out right-turn-only — a lane
            // that cannot go straight, on a road whose curb lane is the through
            // lane for most of its length.
            //
            // A protected left bay needs three lanes or more. The kerb
            // lane shares through traffic unless there is a widened bay.
            let dedicated_left = if available.contains(&Movement::Left) && inbound_on_road >= 3 {
                1_usize
            } else {
                0
            };
            // A widened approach's queue lane is the right-turn bay.
            let dedicated_right = usize::from(network.road(lane.road).is_some_and(|road| {
                road.widen[usize::from(road.to_node == node && road.from_node != node)].is_some()
            }));
            let allowed =
                lane_movement_sets(inbound_on_road, &available, dedicated_left, dedicated_right);
            let Some(allowed_set) = allowed.get(lane.index as usize) else {
                continue;
            };

            // Group candidates by target road so each exit road produces one
            // connector, exactly as the source kernel does.
            let mut target_roads: Vec<u32> =
                candidates.iter().map(|c| network.lanes[c.0].road).collect();
            target_roads.sort_unstable();
            target_roads.dedup();
            for target_road in target_roads {
                let mut choices: Vec<&(usize, Movement, f32, Vec2)> = candidates
                    .iter()
                    .filter(|c| network.lanes[c.0].road == target_road)
                    .collect();
                choices.sort_by_key(|c| network.lanes[c.0].index);
                let Some(first) = choices.first().copied() else {
                    continue;
                };
                if !allowed_set.contains(&first.1) {
                    continue;
                }
                // Match right turns counting from the kerb, left and through
                // from the median. Parallel turns at a T must not converge on
                // the same exit lane when the receiving road has room.
                // A queue lane at the next junction shares the kerb lane
                // here, so do not count it as a second physical exit.
                let target_index = if first.1 == Movement::Right {
                    let from_kerb = inbound_on_road - 1 - lane.index as usize;
                    if from_kerb == 0 {
                        choices.len() - 1
                    } else {
                        let physical = network.road(target_road).map_or(choices.len(), |r| {
                            usize::from(r.section.motor_lanes_per_direction).min(choices.len())
                        });
                        physical.saturating_sub(1 + from_kerb)
                    }
                } else {
                    (lane.index as usize).min(choices.len() - 1)
                };
                let Some(choice) = choices.get(target_index).copied() else {
                    continue;
                };
                let (target_lane_index, movement, _degrees, out) = *choice;
                let a = lane.path.end();
                let b = network.lanes[target_lane_index].path.start();
                let gap = Vec2::new(b.x - a.x, b.z - a.z);
                let distance = gap.length();
                if distance < 0.5 {
                    continue;
                }
                // Fillet handles: bend the connector where the two lane tangents
                // actually meet, so the path hugs the corner instead of bulging
                // across the box.  A straight movement uses a symmetric handle
                // and stays straight.
                let cross = dir.cross(out);
                let (handle, handle_out) = if movement == Movement::Straight || cross.abs() < 0.08 {
                    let h = distance
                        * if movement == Movement::Straight {
                            0.33
                        } else {
                            0.45
                        };
                    (h, h)
                } else {
                    let along_in = gap.cross(out) / cross;
                    let along_out = (-gap).cross(dir) / cross;
                    (
                        (distance * 0.8).min((along_in.abs() * 0.55).max(1.5)),
                        (distance * 0.8).min((along_out.abs() * 0.55).max(1.5)),
                    )
                };
                // Twenty samples, exactly as the source kernel's connector
                // derivation: fewer bends the shoulder of the fillet flat and
                // the traffic kernel then cuts a corner no car could take.
                let plan = match roundabouts.get(&node_index) {
                    Some(shape) => shape.circulate(
                        local[node_index],
                        (Vec2::new(a.x, a.z), dir),
                        (Vec2::new(b.x, b.z), out),
                    ),
                    None => cubic_points(
                        Vec2::new(a.x, a.z),
                        Vec2::new(a.x, a.z) + dir * handle,
                        Vec2::new(b.x, b.z) - out * handle_out,
                        Vec2::new(b.x, b.z),
                        20,
                    ),
                };
                let y_from = a.y;
                let y_to = b.y;
                let steps = plan.len() - 1;
                let points: Vec<Vec3> = plan
                    .iter()
                    .enumerate()
                    .map(|(index, point)| {
                        let t = index as f32 / steps.max(1) as f32;
                        Vec3::from_plan(*point, lerp_height(y_from, y_to, smootherstep(t)))
                    })
                    .collect();
                let id = format!(
                    "{}>{}",
                    network.lanes[lane_index].id, network.lanes[target_lane_index].id
                );
                let from_id = network.lanes[lane_index].id.clone();
                let to_id = network.lanes[target_lane_index].id.clone();
                if network.connectors.iter().any(|c| c.id == id) {
                    continue;
                }
                network.lanes[lane_index].successors.push(to_id.clone());
                network.lanes[target_lane_index]
                    .predecessors
                    .push(from_id.clone());
                network.connectors.push(Connector {
                    id,
                    node,
                    from_lane: from_id,
                    to_lane: to_id,
                    movement,
                    turn_degrees: classify_movement(dir, out).1,
                    path: Path::new(points),
                    width: lane.width,
                });
            }
        }
    }

    // Fill in each lane's allowed movement set from the connectors that leave
    // it, so arrows, the signal programme and traffic all read one answer.
    for (id, lane) in network.lanes.iter().enumerate() {
        network.lane_by_id.insert(lane.id.clone(), id);
    }
    for connector in &network.connectors {
        let index = network.lane_by_id[&connector.from_lane];
        network.lanes[index].allowed.push(connector.movement);
    }
    for lane in &mut network.lanes {
        lane.allowed.sort_unstable();
        lane.allowed.dedup();
    }

    // --- junctions -----------------------------------------------------------
    for node_index in 0..local.len() {
        let node = node_index as u32;
        // Decks meeting in the air have no junction box.
        if air[node_index] {
            continue;
        }
        let centre = local[node_index];
        let mut ports: Vec<Port> = Vec::new();
        for road in &network.roads {
            if road.from_node != node && road.to_node != node {
                continue;
            }
            // A river bridge *ends* at this node and lands in its box like any
            // other arm, ramping down to road level; a flyover that merely passes
            // over has no kerb face here and must not grow a second box.
            // A ramp lands here and is an arm like any other.
            if road.layer != 0 && !road.bridge && !road.oneway {
                continue;
            }
            let at_start = road.from_node == node;
            let station = if at_start {
                road.trim_start
            } else {
                road.centreline.length() - road.trim_end
            };
            // The road's own tangent at its end, so the box's kerb runs on from
            // the street's kerb without a kink.
            let tangent = road.centreline.tangent_at(station);
            let inward = if at_start { -tangent } else { tangent };
            let side = if at_start { -1.0 } else { 1.0 };
            let half = road.half_width();
            let outer = half + road.section.sidewalk_metres;
            // The left kerb is the arriving traffic's, moved out by its queue lane.
            let extra = road.widen[usize::from(!at_start)].width;
            let left = road
                .centreline
                .offset_at(station, side * (half + extra), 0.0);
            let right = road.centreline.offset_at(station, -side * half, 0.0);
            let outer_left = road
                .centreline
                .offset_at(station, side * (outer + extra), 0.0);
            let outer_right = road.centreline.offset_at(station, -side * outer, 0.0);
            ports.push(Port {
                road: road.id,
                at_start,
                dir: inward,
                station,
                left: Vec2::new(left.x, left.z),
                right: Vec2::new(right.x, right.z),
                outer_left: Vec2::new(outer_left.x, outer_left.z),
                outer_right: Vec2::new(outer_right.x, outer_right.z),
                angle: (-inward).angle(),
            });
        }
        if ports.is_empty() {
            continue;
        }
        ports.sort_by(|a, b| a.angle.total_cmp(&b.angle));

        let shape = roundabouts.get(&node_index).copied();
        let roundabout = shape.is_some();
        let return_radius = |road: u32| {
            network
                .road(road)
                .map(|r| kerb_return_radius(r.class, r.oneway))
                .unwrap_or(9.0)
        };
        let mut corners: Vec<Corner> = Vec::with_capacity(ports.len());
        for index in 0..ports.len() {
            let port = ports[index];
            let next = ports[(index + 1) % ports.len()];
            if let Some(shape) = shape {
                // A roundabout's kerb: off this street's kerb round its entry
                // curve, along the circle, and round the next street's curve
                // onto its kerb. The footway behind is the same a footway out,
                // round a circle as much bigger as the widest footway.
                let width = |port: &Port| port.outer_right.distance(port.right);
                let walk = ports.iter().map(width).fold(0.0_f32, f32::max);
                let kerb = shape.corner(
                    centre,
                    (port.right, port.dir, (port.right - port.left).normalize()),
                    (next.left, next.dir, (next.left - next.right).normalize()),
                    shape.outer,
                    shape.fillet,
                );
                let walk = shape.corner(
                    centre,
                    (
                        port.outer_right,
                        port.dir,
                        (port.right - port.left).normalize(),
                    ),
                    (
                        next.outer_left,
                        next.dir,
                        (next.left - next.right).normalize(),
                    ),
                    shape.outer + walk,
                    (shape.fillet - width(&port).max(width(&next))).max(1.0),
                );
                corners.push(Corner {
                    kerb,
                    walk,
                    rounds_block: true,
                });
                continue;
            }
            let r = return_radius(port.road).min(return_radius(next.road));
            let kerb = crate::corner::kerb_return(port.right, port.dir, next.left, next.dir, r);
            // The back of the footway is the same construction one footway out,
            // its return smaller by the footway's width, so the corner paving
            // meets both footways along their own back edges.
            let walk_width =
                (port.outer_right.distance(port.right) + next.outer_left.distance(next.left)) * 0.5;
            let walk = crate::corner::kerb_return(
                port.outer_right,
                port.dir,
                next.outer_left,
                next.dir,
                (r - walk_width).max(0.0),
            );
            let rounds_block =
                crate::corner::gap(-port.dir, -next.dir) < std::f32::consts::PI - 0.03;
            corners.push(Corner {
                kerb,
                walk,
                rounds_block,
            });
        }
        let mut ring: Vec<Vec2> = Vec::new();
        let mut walk_ring: Vec<Vec2> = Vec::new();
        for (port, corner) in ports.iter().zip(&corners) {
            ring.push(port.left);
            ring.extend(corner.kerb[..corner.kerb.len() - 1].iter().copied());
            walk_ring.push(port.outer_left);
            walk_ring.extend(corner.walk[..corner.walk.len() - 1].iter().copied());
        }
        ring = dedup_ring(ring);
        walk_ring = dedup_ring(walk_ring);
        let kind = if roundabout {
            JunctionKind::Roundabout
        } else if ports.len() >= 4
            && network
                .incident_roads(node)
                .iter()
                .filter_map(|id| network.road(*id))
                .any(|road| road.layer != 0 && !road.oneway)
        {
            JunctionKind::GradeSeparated
        } else if ports.len() >= 3 {
            control[node_index].kind
        } else {
            JunctionKind::Channelized
        };
        network.junctions.push(Junction {
            node,
            kind,
            roundabout,
            centre,
            y: JUNCTION_Y,
            radius: radius[node_index],
            circle: shape.map_or(0.0, |r| r.outer),
            island: shape.map_or(0.0, |r| r.island),
            ports,
            ring,
            walk_ring,
            corners,
            warnings: Vec::new(),
        });
    }

    network
}

impl Network {
    fn warn(&mut self, warning: String) {
        if !self.warnings.contains(&warning) {
            self.warnings.push(warning);
        }
    }
}

/// How a junction is controlled, and the rank of the street that has priority.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Control {
    /// A ramp terminal: its spacing from the next signal is the interchange's.
    terminal: bool,
    kind: JunctionKind,
    /// `class_rank` of the major street; an arm of a lower rank is a minor arm.
    major: u8,
}

pub(crate) fn class_rank(class: ModernRoadClass) -> u8 {
    match class {
        ModernRoadClass::Expressway => 0,
        ModernRoadClass::Arterial => 1,
        ModernRoadClass::Collector => 2,
        ModernRoadClass::Local => 3,
    }
}

/// How far back a dead end at `node` must stop to clear every other at-grade
/// street's carriageway and footway, if its end is inside one.
fn dead_end_clearance(
    node: usize,
    road: u32,
    local: &[Vec2],
    incidence: &[Vec<u32>],
    sd_by_id: &HashMap<u32, &SdRoad>,
    hd_by_id: &HashMap<u32, &HdRoad>,
    frame: CityFrameInfo,
) -> Option<f32> {
    let (sd, hd) = (sd_by_id.get(&road)?, hd_by_id.get(&road)?);
    let plan = |road: &HdRoad| -> Vec<Vec2> {
        road.centreline
            .iter()
            .map(|p| {
                let [x, z] = frame.to_local(*p);
                Vec2::new(x, z)
            })
            .collect()
    };
    let mut own = plan(hd);
    if sd.from as usize != node {
        own.reverse();
    }
    let others: Vec<(Vec<Vec2>, f32)> = hd_by_id
        .values()
        .filter(|other| other.id != road && other.layer == 0 && other.centreline.len() >= 2)
        .map(|other| {
            let section = other.cross_section();
            (plan(other), section.half_width() + 0.5)
        })
        .filter(|(line, reach)| crate::math::distance_to_polyline(local[node], line) < *reach)
        .collect();
    let own_section = hd.cross_section();
    let own_reach = own_section.half_width();
    // Nor in another junction's box, whose corners reach past the corridors
    // of its streets: a circle of its widest street's half and a kerb return.
    let boxes: Vec<(Vec2, f32)> = incidence
        .iter()
        .enumerate()
        .filter(|(k, list)| *k != node && list.len() >= 3)
        .map(|(k, list)| {
            let widest = list
                .iter()
                .filter_map(|id| hd_by_id.get(id))
                .filter(|r| r.layer == 0)
                .map(|r| r.cross_section().half_width())
                .fold(0.0_f32, f32::max);
            (local[k], widest + 12.0)
        })
        .filter(|(centre, reach)| centre.distance(local[node]) < reach + own_reach)
        .collect();
    if others.is_empty() && boxes.is_empty() {
        return None;
    }
    let path = Path::flat(own);
    let length = path.length();
    // A dead end needs only a few metres of street left: it may be trimmed
    // back as far as that to get clear, across its whole width.
    let limit = (length - 6.0).max(0.0);
    let mut station = 0.0;
    // The footway that closes the end stands a footway's width ahead of it.
    let band = own_section.sidewalk_metres;
    while station < limit {
        let ahead = (station - band).max(0.0);
        let rows = [
            (
                path.plan_at(station),
                path.tangent_at(station).left_normal(),
            ),
            (path.plan_at(ahead), path.tangent_at(ahead).left_normal()),
        ];
        let clear = rows.iter().all(|(centre, across)| {
            [-1.0_f32, 0.0, 1.0].iter().all(|side| {
                let p = *centre + *across * (side * own_reach);
                others
                    .iter()
                    .all(|(line, reach)| crate::math::distance_to_polyline(p, line) >= *reach)
                    && boxes.iter().all(|(c, reach)| c.distance(p) >= *reach)
            })
        });
        if clear {
            return Some(station);
        }
        station += 1.0;
    }
    Some(limit)
}

/// Centreline to kerb face. A cross-section's width runs from property line to
/// property line, footways included (`RoadCrossSection::derived_width`): the
/// kerb stands a footway in from its half, and the footway fills the rest.
pub fn kerb_half(section: &urban::RoadCrossSection) -> f32 {
    urban::modern::roundabout::kerb_half(section)
}

/// The width of an added queue lane: an entry lane is 3.25 m (CJJ 152 §4.2.9).
pub(crate) const ENTRY_LANE_M: f32 = 3.25;

/// Which street ends get an approach widening, and how long.
///
/// CJJ 152 §4.2.13: at a signalised junction the arterial and collector
/// approaches gain a queue lane; the taper is 30 m on an arterial and 25 m on
/// a collector, and the widened length with no traffic counts is 70 to 90 m on
/// an arterial and 50 to 70 m on a collector, the upper value where the cross
/// street is an arterial. A street too short for it is not widened at all
/// rather than given a stub (`docs/city-visual-target.md` §8).
fn plan_widening(
    incidence: &[Vec<u32>],
    air: &[bool],
    control: &[Control],
    sd_by_id: &HashMap<u32, &SdRoad>,
    hd_roads: &[HdRoad],
    frame: CityFrameInfo,
    trims: &HashMap<(u32, bool), f32>,
) -> HashMap<(u32, bool), Widening> {
    let hd_by_id: HashMap<u32, &HdRoad> = hd_roads.iter().map(|road| (road.id, road)).collect();
    let mut out = HashMap::new();
    for (index, list) in incidence.iter().enumerate() {
        if air[index] || control[index].kind != JunctionKind::Signalized {
            continue;
        }
        let at_grade: Vec<&HdRoad> = list
            .iter()
            .filter_map(|id| hd_by_id.get(id).copied())
            .filter(|road| road.layer == 0)
            .collect();
        if at_grade.len() < 3 {
            continue;
        }
        // Each arm's direction out of the junction, 12 m along it.
        let out_dir = |road: &HdRoad| -> Option<Vec2> {
            let sd = sd_by_id.get(&road.id)?;
            let mut line: Vec<Vec2> = road
                .centreline
                .iter()
                .map(|p| {
                    let [x, z] = frame.to_local(*p);
                    Vec2::new(x, z)
                })
                .collect();
            if sd.from as usize != index {
                line.reverse();
            }
            let path = Path::flat(line);
            let d = path.plan_at(path.length().min(12.0)) - path.plan_at(0.0);
            (d.length() > 0.1).then(|| d.normalize())
        };
        for road in &at_grade {
            // The queue lane is a right-turn bay: no right turn, no bay.
            let Some(own) = out_dir(road) else {
                continue;
            };
            let turns_right = at_grade.iter().any(|other| {
                other.id != road.id
                    && out_dir(other).is_some_and(|exit| {
                        crate::spec::classify_movement(-own, exit).0 == Movement::Right
                    })
            });
            if !turns_right {
                continue;
            }
            let (taper, short, long) = match road.class {
                ModernRoadClass::Arterial => (30.0, 70.0, 90.0),
                ModernRoadClass::Collector => (25.0, 50.0, 70.0),
                _ => continue,
            };
            let section = road.cross_section();
            if road.oneway || section.motor_lanes_per_direction < 2 {
                continue;
            }
            let Some(sd) = sd_by_id.get(&road.id) else {
                continue;
            };
            let crosses_arterial = at_grade.iter().any(|other| {
                other.id != road.id
                    && class_rank(other.class) <= class_rank(ModernRoadClass::Arterial)
            });
            let length: f32 = road
                .centreline
                .windows(2)
                .map(|w| {
                    let [ax, az] = frame.to_local(w[0]);
                    let [bx, bz] = frame.to_local(w[1]);
                    Vec2::new(ax, az).distance(Vec2::new(bx, bz))
                })
                .sum();
            // The carriageway between the two boxes, less a margin for the
            // extra trim the widened corners ask for: the taper must end on
            // the street, not in the next junction's mouth.
            let trim = |at_start: bool| trims.get(&(road.id, at_start)).copied().unwrap_or(0.0);
            let room = length - trim(true) - trim(false) - 12.0;
            let hold = if crosses_arterial { long } else { short };
            let hold = if hold + taper <= room { hold } else { short };
            if hold + taper > room {
                continue;
            }
            out.insert(
                (road.id, sd.from as usize == index),
                Widening {
                    width: ENTRY_LANE_M,
                    hold,
                    taper,
                },
            );
        }
    }
    out
}

/// A roundabout's shape (`docs/city-visual-target.md` §8): the outer kerb a
/// true circle, the central island the circulating road's width inside it,
/// and every arm joined to the circle by an entry curve tangent to both. Its
/// size is the plan's (`urban::modern::roundabout`).
#[derive(Debug, Clone, Copy)]
pub struct Roundabout {
    /// Centre to the outer kerb.
    pub outer: f32,
    pub island: f32,
    /// The entry and exit curves' radius.
    pub fillet: f32,
}

use urban::modern::roundabout::{CIRCULATING_M, ROUNDABOUT_LEAD_M, RoundaboutSize};

impl From<RoundaboutSize> for Roundabout {
    fn from(size: RoundaboutSize) -> Self {
        Roundabout {
            outer: size.outer,
            island: size.island,
            fillet: size.fillet,
        }
    }
}

impl Roundabout {
    /// How far from the centre an arm's kerb, `kerb` from its centreline,
    /// leaves the entry curve: where the arm stops.
    pub fn trim(&self, kerb: f32) -> f32 {
        RoundaboutSize {
            outer: self.outer,
            island: self.island,
            fillet: self.fillet,
        }
        .trim(kerb)
    }

    /// Where an arm along `path` (out of the junction at `centre`) stops: the
    /// first station at which both its kerbs, as the street actually runs
    /// there, leave their entry curves on a straight. A street that bends on
    /// its way in sits off the centre, and its outer kerb needs longer.
    pub fn fit(&self, path: &Path, centre: Vec2, kerb: f32, limit: f32) -> f32 {
        let reach = self.outer + self.fillet;
        let clear = |s: f32| {
            let (p, t) = (path.plan_at(s), path.tangent_at(s));
            let n = Vec2::new(-t.y, t.x);
            [kerb, -kerb].iter().all(|side| {
                let edge = p + n * *side - centre;
                // The entry curve's centre runs a fillet outside the kerb.
                let line = (edge + n * side.signum() * self.fillet).dot(n).abs();
                if line >= reach {
                    return true;
                }
                edge.dot(t) >= (reach * reach - line * line).sqrt() + ROUNDABOUT_LEAD_M
            })
        };
        let mut s = (self.trim(kerb) - ROUNDABOUT_LEAD_M).min(limit);
        while s < limit && !clear(s) {
            s += 0.5;
        }
        s
    }

    /// A car's way through: off its lane's end onto the circulating road,
    /// anticlockwise round the island (the first exit is the right turn, as
    /// traffic keeps right), and off onto the exit lane. Going further round
    /// it keeps nearer the island, as the lane arrows of a two-lane ring say.
    pub fn circulate(&self, centre: Vec2, from: (Vec2, Vec2), to: (Vec2, Vec2)) -> Vec<Vec2> {
        let angle = |p: Vec2| (p - centre).y.atan2((p - centre).x);
        let (a, b) = (angle(from.0), angle(to.0));
        // Plan angles grow from +x toward +z, which seen from above (north
        // up the screen, +z south) is clockwise: round the island the way
        // traffic keeping right goes, they fall.
        let mut sweep = a - b;
        while sweep <= 0.0 {
            sweep += std::f32::consts::TAU;
        }
        // Where it joins and leaves the ring, a fifth of a radian round.
        const JOIN: f32 = 0.4;
        let ring = if sweep > std::f32::consts::PI {
            self.island + CIRCULATING_M * 0.3
        } else {
            self.island + CIRCULATING_M * 0.65
        };
        let round = |theta: f32| centre + Vec2::new(theta.cos(), theta.sin()) * ring;
        let along = |theta: f32| Vec2::new(theta.sin(), -theta.cos());
        if sweep < 2.5 * JOIN {
            // The first exit, close by: one curve, kept off the island.
            let reach = from.0.distance(to.0) * 0.45;
            return cubic_points(
                from.0,
                from.0 + from.1 * reach,
                to.0 - to.1 * reach,
                to.0,
                20,
            )
            .into_iter()
            .map(|p| {
                let r = (p - centre).length();
                if r < ring {
                    centre + (p - centre) / r.max(0.01) * ring
                } else {
                    p
                }
            })
            .collect();
        }
        let (enter, leave) = (a - JOIN, a - sweep + JOIN);
        let handle = |p: Vec2, q: Vec2| p.distance(q) * 0.45;
        let mut out = cubic_points(
            from.0,
            from.0 + from.1 * handle(from.0, round(enter)),
            round(enter) - along(enter) * handle(from.0, round(enter)),
            round(enter),
            12,
        );
        let steps = (((enter - leave) * 8.0).ceil() as usize).max(2);
        out.extend((1..steps).map(|k| round(enter + (leave - enter) * k as f32 / steps as f32)));
        out.extend(cubic_points(
            round(leave),
            round(leave) + along(leave) * handle(round(leave), to.0),
            to.0 - to.1 * handle(round(leave), to.0),
            to.0,
            12,
        ));
        out
    }

    /// The kerb from one street's kerb corner to the next one's, round
    /// `circle`: each corner is (point, its street's direction into the
    /// junction, the outward side of that kerb).
    pub fn corner(
        &self,
        centre: Vec2,
        from: (Vec2, Vec2, Vec2),
        to: (Vec2, Vec2, Vec2),
        circle: f32,
        fillet: f32,
    ) -> Vec<Vec2> {
        // Where a kerb line leaves for the circle: the point on it, the
        // curve's centre, and the point it meets the circle at.
        let leave = |(p, dir, out): (Vec2, Vec2, Vec2)| -> Option<(Vec2, Vec2, Vec2)> {
            let q = p + out * fillet - centre;
            let b = q.dot(dir);
            let disc = b * b - (q.length_squared() - (circle + fillet).powi(2));
            if disc < 0.0 {
                return None;
            }
            let t = -b - disc.sqrt();
            // An arm cut short (the next junction is near) stops inside its
            // entry curve: a tighter curve, tangent to the kerb right at the
            // arm's end, still meets the circle.
            let (t, fillet) = if t >= 0.0 {
                (t, fillet)
            } else {
                let q0 = p - centre;
                let tight =
                    (q0.length_squared() - circle * circle) / (2.0 * (circle - q0.dot(out)));
                (0.0, tight.clamp(0.5, fillet))
            };
            let curve = p + out * fillet + dir * t;
            let on_circle = centre + (curve - centre).normalize() * circle;
            Some((p + dir * t, curve, on_circle))
        };
        let (Some((a0, f0, b0)), Some((a1, f1, b1))) = (leave(from), leave(to)) else {
            return vec![from.0, to.0];
        };
        let arc = |around: Vec2, start: Vec2, end: Vec2, longer: bool| -> Vec<Vec2> {
            let r = start.distance(around);
            let a = (start - around).y.atan2((start - around).x);
            let mut sweep = (end - around).y.atan2((end - around).x) - a;
            while sweep > std::f32::consts::PI {
                sweep -= std::f32::consts::TAU;
            }
            while sweep < -std::f32::consts::PI {
                sweep += std::f32::consts::TAU;
            }
            if longer {
                // Round the circle the way the ports run: anticlockwise.
                while sweep <= 0.0 {
                    sweep += std::f32::consts::TAU;
                }
            }
            let steps = ((sweep.abs() * 12.0).ceil() as usize).max(2);
            (0..=steps)
                .map(|k| {
                    let angle = a + sweep * k as f32 / steps as f32;
                    around + Vec2::new(angle.cos(), angle.sin()) * r
                })
                .collect()
        };
        let mut out = vec![from.0];
        out.extend(arc(f0, a0, b0, false));
        out.extend(arc(centre, b0, b1, true).into_iter().skip(1));
        out.extend(arc(f1, b1, a1, false).into_iter().skip(1));
        out.push(to.0);
        out.dedup_by(|a, b| a.distance(*b) < 0.05);
        out
    }
}

/// The roundabouts the plan marked (`urban::modern::roundabout::mark`, made
/// on the whole town so every tile built from it agrees), sized to their
/// widest arm. A marked node that is not one here (raised, or its arms out
/// of range) is left an ordinary junction.
fn plan_roundabouts(
    nodes: &[SdNode],
    incidence: &[Vec<u32>],
    air: &[bool],
    hd_roads: &[HdRoad],
) -> HashMap<usize, Roundabout> {
    let hd_by_id: HashMap<u32, &HdRoad> = hd_roads.iter().map(|road| (road.id, road)).collect();
    let mut out = HashMap::new();
    for (index, node) in nodes.iter().enumerate() {
        if node.role != urban::modern::roundabout::ROUNDABOUT_ROLE
            || air.get(index).copied().unwrap_or(true)
            || !(3..=5).contains(&incidence[index].len())
        {
            continue;
        }
        let widest = incidence[index]
            .iter()
            .filter_map(|id| hd_by_id.get(id))
            .map(|road| kerb_half(&road.cross_section()))
            .fold(0.0_f32, f32::max);
        let mut size=RoundaboutSize::for_widest_kerb(widest);
        if let Some(r)=node.roundabout_radius_m.filter(|r|(15.0..=65.0).contains(r)){
            size.outer=r+CIRCULATING_M*0.5;
            size.island=r-CIRCULATING_M*0.5;
            size.fillet=size.fillet.min(size.island);
        }
        out.insert(index, size.into());
    }
    out
}

/// Length over which a ramp peels away from the deck edge, metres.
const RAMP_PEEL_M: f32 = 140.0;

/// Lay the start of a ramp (`line[0]` its end at the deck) flush against the
/// main deck: its inner edge on the deck's edge where it begins, easing out
/// onto its own line over `RAMP_PEEL_M`.  The deck is every piece of the main
/// line together, since a ramp often runs on past the piece its node ends.
fn merge_ramp(line: &mut [Vec2], decks: &[Vec<Vec2>], half_main: f32, half_ramp: f32) {
    if line.len() < 2 || decks.is_empty() {
        return;
    }
    // Foot and unit left normal of the nearest point of any deck, and the
    // signed lateral offset of `p` along that normal.
    let project = |p: Vec2| -> Option<(Vec2, Vec2, f32)> {
        let mut best: Option<(f32, Vec2, Vec2, f32)> = None;
        for deck in decks {
            for pair in deck.windows(2) {
                let d = pair[1] - pair[0];
                let l = d.length();
                if l < 1.0e-6 {
                    continue;
                }
                let t = ((p - pair[0]).dot(d) / (l * l)).clamp(0.0, 1.0);
                let q = pair[0] + d * t;
                let gap = p.distance(q);
                if best.is_none_or(|b| gap < b.0) {
                    let n = (d / l).left_normal();
                    best = Some((gap, q, n, (p - q).dot(n)));
                }
            }
        }
        best.map(|(_, q, n, lateral)| (q, n, lateral))
    };
    // Stations along the ramp as planned, before any point moves.
    let mut stations = vec![0.0_f32; line.len()];
    for k in 1..line.len() {
        stations[k] = stations[k - 1] + line[k - 1].distance(line[k]);
    }
    // Only the run that lies along the deck is laid against it: a loop turns
    // away within a few tens of metres, and peeled over the full length its
    // curve would be pressed flat onto the deck's edge.
    let mut peel = RAMP_PEEL_M;
    for k in 1..line.len() {
        if stations[k] >= peel {
            break;
        }
        let Some((_, normal, _)) = project(line[k]) else {
            continue;
        };
        let along = Vec2::new(normal.y, -normal.x);
        let heading = (line[k] - line[k - 1]).normalize();
        if heading.dot(along).abs() < 0.94 {
            peel = stations[k - 1].max(1.0);
            break;
        }
    }
    for k in 0..line.len() {
        let w = smootherstep(stations[k] / peel);
        if w >= 1.0 {
            break;
        }
        let Some((foot, normal, lateral)) = project(line[k]) else {
            continue;
        };
        // The ramp never crosses the deck, so its own side is the target side.
        let target = lateral.signum() * (half_main + half_ramp);
        let lateral = target + (lateral - target) * w;
        line[k] = foot + normal * lateral;
    }
}

/// Does this road meet the junction boxes at its ends?  A flyover only passes
/// over the node it was lifted off.
fn is_port(road: &HdRoad) -> bool {
    road.layer == 0 || road.bridge || road.oneway
}

/// Kerb return radius (缘石转弯半径) a street asks for at its corners, CJJ 37
/// practice for the right turn out of it.  A corner takes the smaller of its
/// two streets'.
fn kerb_return_radius(class: ModernRoadClass, oneway: bool) -> f32 {
    if oneway {
        return 12.0;
    }
    match class {
        ModernRoadClass::Expressway => 18.0,
        ModernRoadClass::Arterial => 15.0,
        ModernRoadClass::Collector => 12.0,
        ModernRoadClass::Local => 9.0,
    }
}

/// A closed ring without repeated points, so it triangulates.
fn dedup_ring(ring: Vec<Vec2>) -> Vec<Vec2> {
    let mut out: Vec<Vec2> = Vec::with_capacity(ring.len());
    for point in ring {
        if out.last().is_none_or(|last| last.distance(point) > 0.01) {
            out.push(point);
        }
    }
    while out.len() > 1 && out[0].distance(out[out.len() - 1]) <= 0.01 {
        out.pop();
    }
    out
}

/// The control of an at-grade junction from the classes of the streets meeting
/// at it, as Chinese streets are controlled (CJJ 37, CJJ 152):
///
/// - wherever an arterial (or expressway) meets anything but local streets, and
///   where four or more collector arms meet, there is a signal;
/// - a local street on an arterial that runs through is right-in, right-out
///   across an unbroken median;
/// - everything else gives way to its major street (让行).
///
/// The major street is the best class present; an arm of a lower class is a
/// minor arm.
fn control_for(classes: &[ModernRoadClass]) -> Control {
    let ranks: Vec<u8> = classes.iter().map(|c| class_rank(*c)).collect();
    let Some(&major) = ranks.iter().min() else {
        return Control {
            terminal: false,
            kind: JunctionKind::Channelized,
            major: 3,
        };
    };
    let count = |r: u8| ranks.iter().filter(|x| **x == r).count();
    let minors_all_local = ranks.iter().all(|r| *r == major || *r == 3);
    let kind = if major <= 1 {
        if count(major) >= 2 && minors_all_local && count(3) > 0 {
            JunctionKind::RightInRightOut
        } else {
            JunctionKind::Signalized
        }
    } else if major == 2 && count(2) >= 4 {
        JunctionKind::Signalized
    } else {
        JunctionKind::Priority
    };
    Control {
        terminal: false,
        kind,
        major,
    }
}

/// An arterial's median opens for a signal no closer than 300 m to the next
/// opening (CJJ 37 §6.2.8, 断口间距). Where two signalised junctions on one
/// arterial are closer, the one whose cross street is the lesser becomes
/// right-in, right-out; a crossing of two arterials is never closed.
fn space_median_openings(
    mut control: Vec<Control>,
    incidence: &[Vec<u32>],
    sd_by_id: &HashMap<u32, &SdRoad>,
    hd_roads: &[HdRoad],
    frame: CityFrameInfo,
) -> Vec<Control> {
    const OPENING_M: f32 = 300.0;
    let length: HashMap<u32, f32> = hd_roads
        .iter()
        .map(|road| {
            let pts: Vec<Vec2> = road
                .centreline
                .iter()
                .map(|p| {
                    let [x, z] = frame.to_local(*p);
                    Vec2::new(x, z)
                })
                .collect();
            (road.id, pts.windows(2).map(|w| w[0].distance(w[1])).sum())
        })
        .collect();
    // The best cross street at a node: the lowest rank among arms that are not
    // the major street.
    let cross = |node: usize, major: u8| {
        incidence[node]
            .iter()
            .filter_map(|id| sd_by_id.get(id))
            .map(|road| class_rank(road.class))
            .filter(|r| *r > major)
            .min()
            .unwrap_or(major)
    };
    let opening = |c: &Control| c.kind == JunctionKind::Signalized && c.major <= 1 && !c.terminal;
    for node in 0..incidence.len() {
        if !opening(&control[node]) {
            continue;
        }
        let major = control[node].major;
        for &first in &incidence[node] {
            let Some(road) = sd_by_id.get(&first) else {
                continue;
            };
            if class_rank(road.class) != major {
                continue;
            }
            // Walk along the arterial to the next opening.
            let (mut at, mut via, mut walked) = (node, first, 0.0_f32);
            let next = loop {
                let Some(road) = sd_by_id.get(&via) else {
                    break None;
                };
                walked += length.get(&via).copied().unwrap_or(0.0);
                let far = if road.from as usize == at {
                    road.to as usize
                } else {
                    road.from as usize
                };
                if walked >= OPENING_M || far >= control.len() {
                    break None;
                }
                if opening(&control[far]) {
                    break Some(far);
                }
                let onward = incidence[far].iter().copied().find(|id| {
                    *id != via
                        && sd_by_id
                            .get(id)
                            .is_some_and(|r| class_rank(r.class) == major)
                });
                match onward {
                    Some(id) => {
                        at = far;
                        via = id;
                    }
                    None => break None,
                }
            };
            let Some(other) = next else {
                continue;
            };
            let (mine, theirs) = (cross(node, major), cross(other, control[other].major));
            // The lesser cross street closes; a tie closes the one with fewer arms.
            let close_mine =
                mine > theirs || (mine == theirs && incidence[node].len() < incidence[other].len());
            let target = if close_mine { node } else { other };
            if cross(target, control[target].major) > 1 {
                control[target].kind = JunctionKind::RightInRightOut;
            }
            if close_mine {
                break;
            }
        }
    }
    control
}

/// Join every chain of streets that meet two at a time, end to end, at nodes
/// where nothing else meets them, into one street with one centreline.
///
/// Only like is joined to like: the same class, the same layer, neither a
/// bridge, both one-way and end to start or neither. A node where a third
/// street meets, or where the class or layer changes, stays a junction. The
/// joined street keeps the id, lanes and cross section of its first piece. A
/// chain that closes on itself (a ring road with nothing on it) is joined as
/// two halves, so no street starts and ends at one node.
fn merge_continuations(
    node_count: usize,
    sd_roads: &[SdRoad],
    hd_roads: &[HdRoad],
) -> (Vec<SdRoad>, Vec<HdRoad>) {
    let hd_by_id: HashMap<u32, &HdRoad> = hd_roads.iter().map(|road| (road.id, road)).collect();
    let mut incidence: Vec<Vec<usize>> = vec![Vec::new(); node_count];
    for (index, road) in sd_roads.iter().enumerate() {
        for node in [road.from as usize, road.to as usize] {
            if node < node_count {
                incidence[node].push(index);
            }
        }
    }
    let joinable = |a: usize, b: usize, node: usize| {
        let (ra, rb) = (&sd_roads[a], &sd_roads[b]);
        let (Some(ha), Some(hb)) = (hd_by_id.get(&ra.id), hd_by_id.get(&rb.id)) else {
            return false;
        };
        let end_to_start =
            |x: &SdRoad, y: &SdRoad| x.to as usize == node && y.from as usize == node;
        // The way a piece leaves the node, over its first 15 m, in metres.
        let leaving = |sd: &SdRoad, hd: &HdRoad| -> Option<(f64, f64)> {
            let mut pts: Vec<(f64, f64)> = hd
                .centreline
                .iter()
                .map(|p| (f64::from(p.x_km) * 1000.0, f64::from(p.y_km) * 1000.0))
                .collect();
            if sd.from as usize != node {
                pts.reverse();
            }
            let start = *pts.first()?;
            let end = pts
                .iter()
                .copied()
                .find(|p| (p.0 - start.0).hypot(p.1 - start.1) > 15.0)
                .or_else(|| pts.last().copied())?;
            let (dx, dy) = (end.0 - start.0, end.1 - start.1);
            let l = dx.hypot(dy);
            (l > 1e-6).then(|| (dx / l, dy / l))
        };
        // A street turning sharply at the node is not one street running on:
        // left as a corner, it gets a kerb return; joined, its kerb would fold.
        let gentle = match (leaving(ra, ha), leaving(rb, hb)) {
            (Some(u), Some(v)) => u.0 * v.0 + u.1 * v.1 < -(35.0_f64.to_radians().cos()),
            _ => true,
        };
        a != b
            && ra.class == rb.class
            && !ra.bridge
            && !rb.bridge
            && ha.layer == hb.layer
            && ha.oneway == hb.oneway
            && ha.cross_section() == hb.cross_section()
            && (!ha.oneway || end_to_start(ra, rb) || end_to_start(rb, ra))
            && gentle
    };
    // A node a chain passes through.
    let through = |node: usize| {
        let list = &incidence[node];
        list.len() == 2 && joinable(list[0], list[1], node)
    };
    let mut used = vec![false; sd_roads.len()];
    let mut sd_out = Vec::with_capacity(sd_roads.len());
    let mut hd_out = Vec::with_capacity(hd_roads.len());
    for start in 0..sd_roads.len() {
        if used[start] || !hd_by_id.contains_key(&sd_roads[start].id) {
            continue;
        }
        // Walk back to the chain's first piece, so a chain is joined once and in
        // order. A closed ring has no first piece; it starts here.
        let mut first = start;
        let mut first_from = sd_roads[start].from as usize;
        let mut guard = 0;
        loop {
            guard += 1;
            if guard > sd_roads.len() || !through(first_from) {
                break;
            }
            let list = &incidence[first_from];
            let prev = if list[0] == first { list[1] } else { list[0] };
            if prev == start || used[prev] {
                break;
            }
            let road = &sd_roads[prev];
            first_from = if road.to as usize == first_from {
                road.from as usize
            } else {
                road.to as usize
            };
            first = prev;
        }
        // Walk forward, gathering the centreline.
        let mut pieces: Vec<(usize, bool)> = Vec::new();
        let mut current = first;
        let mut at = first_from;
        loop {
            used[current] = true;
            let road = &sd_roads[current];
            let forward = road.from as usize == at;
            pieces.push((current, forward));
            let next_node = if forward {
                road.to as usize
            } else {
                road.from as usize
            };
            if !through(next_node) {
                at = next_node;
                break;
            }
            let list = &incidence[next_node];
            let next = if list[0] == current { list[1] } else { list[0] };
            if used[next] {
                at = next_node;
                break;
            }
            current = next;
            at = next_node;
        }
        // A closed chain is joined as two halves, meeting at the node where the
        // second half starts.
        let halves: Vec<&[(usize, bool)]> = if at == first_from && pieces.len() >= 2 {
            let (a, b) = pieces.split_at(pieces.len() / 2);
            vec![a, b]
        } else {
            vec![&pieces[..]]
        };
        for half in halves {
            let head = &sd_roads[half[0].0];
            let head_hd = hd_by_id[&head.id];
            let mut centreline: Vec<urban::Point> = Vec::new();
            for (index, forward) in half {
                let hd = hd_by_id[&sd_roads[*index].id];
                let mut line = hd.centreline.clone();
                if !forward {
                    line.reverse();
                }
                if !centreline.is_empty() && !line.is_empty() {
                    line.remove(0);
                }
                centreline.extend(line);
            }
            let end = |piece: (usize, bool), last: bool| {
                let road = &sd_roads[piece.0];
                if piece.1 == last { road.to } else { road.from }
            };
            sd_out.push(SdRoad {
                id: head.id,
                from: end(half[0], false),
                to: end(half[half.len() - 1], true),
                class: head.class,
                bridge: head.bridge,
            });
            // The first piece may run against the chain; its lanes are kept as
            // they are, and they are symmetric about the centreline for every
            // class but a one-way ramp, whose pieces only ever join end to start.
            hd_out.push(HdRoad {
                id: head.id,
                sd_road: head.id,
                centreline,
                ..head_hd.clone()
            });
        }
    }
    (sd_out, hd_out)
}

/// Lane connections where decks meet in the air, with no junction: each main
/// lane runs on into the lane of the same index; a ramp that leaves takes the
/// kerb-side lane of the carriageway running its way, and one that joins runs
/// into it (exits and entries are on the right, CJJ 129).
///
/// A ramp's deck end is beside the main deck, a taper's length from the node,
/// so its connector is the lane change a driver makes along the taper.
fn free_flow_connectors(network: &mut Network, node: u32) {
    let motor = |lane: &Lane| lane.use_kind != LaneUse::Bike && lane.use_kind != LaneUse::Shoulder;
    let incoming: Vec<usize> = (0..network.lanes.len())
        .filter(|&i| network.lanes[i].to_node == node && motor(&network.lanes[i]))
        .collect();
    let outgoing: Vec<usize> = (0..network.lanes.len())
        .filter(|&i| network.lanes[i].from_node == node && motor(&network.lanes[i]))
        .collect();
    let oneway = |lane: usize| {
        network
            .road(network.lanes[lane].road)
            .is_some_and(|road| road.oneway)
    };
    let end_dir = |lane: &Lane| lane.path.tangent_at(lane.path.length() - 0.01);
    let start_dir = |lane: &Lane| lane.path.tangent_at(0.01);
    let mut links: Vec<(usize, usize, Movement)> = Vec::new();
    for &a in &incoming {
        let lane = &network.lanes[a];
        let dir = end_dir(lane);
        // Lanes leaving the node the same way, by road.
        let mut roads: Vec<u32> = outgoing
            .iter()
            .map(|&b| network.lanes[b].road)
            .filter(|&road| road != lane.road)
            .collect();
        roads.sort_unstable();
        roads.dedup();
        for road in roads {
            let mut targets: Vec<usize> = outgoing
                .iter()
                .copied()
                .filter(|&b| network.lanes[b].road == road)
                .collect();
            targets.sort_by_key(|&b| network.lanes[b].index);
            let Some(&first) = targets.first() else {
                continue;
            };
            if start_dir(&network.lanes[first]).dot(dir) < 0.3 {
                continue;
            }
            let kerb_in = incoming
                .iter()
                .filter(|&&x| network.lanes[x].road == lane.road)
                .map(|&x| network.lanes[x].index)
                .max()
                .unwrap_or(0);
            match (oneway(a), oneway(first)) {
                // Main line on into main line, lane for lane.
                (false, false) => {
                    if let Some(&b) = targets.get(lane.index as usize) {
                        links.push((a, b, Movement::Straight));
                    }
                }
                // Off the main line: from its kerb-side lane only.
                (false, true) => {
                    if lane.index == kerb_in {
                        for &b in &targets {
                            links.push((a, b, Movement::Right));
                        }
                    }
                }
                // Onto the main line: into its kerb-side lane.
                (true, false) => {
                    if let Some(&b) = targets.last() {
                        links.push((a, b, Movement::Straight));
                    }
                }
                // A ramp on into a ramp.
                (true, true) => {
                    if let Some(&b) = targets.get(lane.index as usize) {
                        links.push((a, b, Movement::Straight));
                    }
                }
            }
        }
    }
    for (a, b, movement) in links {
        let (from, to) = (network.lanes[a].clone(), network.lanes[b].clone());
        let (p, q) = (from.path.end(), to.path.start());
        let (dir, out) = (end_dir(&from), start_dir(&to));
        let gap = Vec2::new(q.x - p.x, q.z - p.z).length();
        // A through lane on a pair of abutting decks has a common station.
        // Offset ends on the inside of a bend can overlap by centimetres.
        // Snap both to the joint so a short cubic never doubles back on itself.
        let joint=movement==Movement::Straight && gap<1.0 && dir.dot(out)>0.97
            && [from.road,to.road].iter().all(|&id|network.road(id).is_some_and(|r|!r.oneway));
        let handle = gap * 0.4;
        let plan = if joint {
            let mid=(p+q)*0.5;
            let mut inbound=from.path.points().to_vec();
            let mut outbound=to.path.points().to_vec();
            *inbound.last_mut().unwrap()=mid;
            outbound[0]=mid;
            network.lanes[a].path=Path::new(inbound);
            network.lanes[b].path=Path::new(outbound);
            vec![Vec2::new(mid.x,mid.z);2]
        } else {cubic_points(
            Vec2::new(p.x, p.z),
            Vec2::new(p.x, p.z) + dir * handle,
            Vec2::new(q.x, q.z) - out * handle,
            Vec2::new(q.x, q.z),
            20,
        )};
        let steps = plan.len() - 1;
        let points: Vec<Vec3> = plan
            .iter()
            .enumerate()
            .map(|(index, point)| {
                let t = index as f32 / steps.max(1) as f32;
                Vec3::from_plan(*point, if joint{(p.y+q.y)*0.5}else{lerp_height(p.y, q.y, t)})
            })
            .collect();
        let id = format!("{}>{}", from.id, to.id);
        if network.connectors.iter().any(|c| c.id == id) {
            continue;
        }
        network.lanes[a].successors.push(to.id.clone());
        network.lanes[b].predecessors.push(from.id.clone());
        network.connectors.push(Connector {
            id,
            node,
            from_lane: from.id.clone(),
            to_lane: to.id.clone(),
            movement,
            turn_degrees: classify_movement(dir, out).1,
            path: Path::new(points),
            width: from.width,
        });
    }
}

/// A street that ends goes back the way it came: each lane arriving at the
/// end turns into the lane of the same index leaving it, round a turning head.
/// Without it a vehicle that reached a dead end had nowhere to go.
fn dead_end_turns(network: &mut Network, node: u32) {
    let motor = |lane: &Lane| lane.use_kind != LaneUse::Bike && lane.use_kind != LaneUse::Shoulder;
    let pairs: Vec<(usize, usize)> = (0..network.lanes.len())
        .filter(|&a| network.lanes[a].to_node == node && motor(&network.lanes[a]))
        .filter_map(|a| {
            let lane = &network.lanes[a];
            (0..network.lanes.len())
                .find(|&b| {
                    let other = &network.lanes[b];
                    other.from_node == node
                        && other.road == lane.road
                        && other.index == lane.index
                        && motor(other)
                })
                .map(|b| (a, b))
        })
        .collect();
    for (a, b) in pairs {
        let (from, to) = (network.lanes[a].clone(), network.lanes[b].clone());
        let (p, q) = (from.path.end(), to.path.start());
        let dir = from.path.tangent_at(from.path.length() - 0.01);
        let out = to.path.tangent_at(0.01);
        let across = Vec2::new(q.x - p.x, q.z - p.z).length();
        // Out past the end and round: the handles reach as far as the turn is wide.
        let reach = across * 0.9 + 3.0;
        let plan = cubic_points(
            Vec2::new(p.x, p.z),
            Vec2::new(p.x, p.z) + dir * reach,
            Vec2::new(q.x, q.z) - out * reach,
            Vec2::new(q.x, q.z),
            20,
        );
        let points: Vec<Vec3> = plan
            .iter()
            .enumerate()
            .map(|(index, point)| {
                let t = index as f32 / 20.0;
                Vec3::from_plan(*point, lerp_height(p.y, q.y, t))
            })
            .collect();
        let id = format!("{}>{}", from.id, to.id);
        network.lanes[a].successors.push(to.id.clone());
        network.lanes[b].predecessors.push(from.id.clone());
        network.connectors.push(Connector {
            id,
            node,
            from_lane: from.id.clone(),
            to_lane: to.id.clone(),
            movement: Movement::UTurn,
            turn_degrees: 180.0,
            path: Path::new(points),
            width: from.width,
        });
    }
}

/// The long section of a deck that meets another in the air.
///
/// Between two air nodes it is level at viaduct height. From an air node to the
/// ground it is a ramp as a road engineer draws one: level beside the deck for
/// the taper, then a parabolic vertical curve into a constant grade and another
/// out of it, landing short of the junction. A short ramp steepens rather than
/// leaves the deck in the air, and the grade check reports it.
struct RampProfile {
    top: f32,
    length: f32,
    /// Station of the ground end's kerb face, and which end that is.
    ground_at: f32,
    ground_is_end: bool,
    /// Grade and vertical-curve length of the fall.
    grade: f32,
    curve: f32,
    level: Option<(f32, f32)>,
}

impl RampProfile {
    fn new(length: f32, trim_start: f32, trim_end: f32, y_from: f32, y_to: f32) -> Self {
        let top = y_from.max(y_to);
        if y_from > 0.0 && y_to > 0.0 {
            return Self {
                top,
                length,
                ground_at: 0.0,
                ground_is_end: true,
                grade: 0.0,
                curve: 1.0,
                level: Some((y_from, y_to)),
            };
        }
        let ground_is_end = y_to <= 0.0;
        let ground_at = if ground_is_end {
            length - trim_end
        } else {
            trim_start
        };
        // The run the fall has: from the end of the level hold beside the deck
        // to the landing short of the ground end's junction.
        let run = (length - trim_start - trim_end - RAMP_HOLD_M - RAMP_LANDING_M).max(20.0);
        let curve = VERTICAL_CURVE_M.min(run / 3.0);
        let wanted = top / RAMP_GRADE + curve;
        let grade = if run >= wanted {
            RAMP_GRADE
        } else {
            top / (run - curve)
        };
        Self {
            top,
            length,
            ground_at,
            ground_is_end,
            grade,
            curve,
            level: None,
        }
    }

    fn height(&self, station: f32) -> f32 {
        if let Some((a, b)) = self.level {
            return a + (b - a) * (station / self.length.max(1.0));
        }
        // Distance up the ramp from its landing.
        let from_ground = if self.ground_is_end {
            self.ground_at - station
        } else {
            station - self.ground_at
        } - RAMP_LANDING_M;
        let (g, lv, h) = (self.grade, self.curve, self.top);
        let run = h / g + lv;
        if from_ground <= 0.0 {
            ROADBED_Y
        } else if from_ground >= run {
            h
        } else if from_ground < lv {
            g * from_ground * from_ground / (2.0 * lv)
        } else if from_ground < run - lv {
            g * lv * 0.5 + g * (from_ground - lv)
        } else {
            h - g * (run - from_ground).powi(2) / (2.0 * lv)
        }
    }
}

fn lerp_height(from: f32, to: f32, t: f32) -> f32 {
    from + (to - from) * t
}

/// Station and width of each street under a bridge. Use arc length on
/// the same densified centreline that receives the elevation profile.
fn crossing_stations(deck: &[Vec2], length: f32, ground: &[(Vec2, Vec2, f32)]) -> Vec<(f32, f32)> {
    let mut result = Vec::new();
    let mut start = 0.;
    for pair in deck.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let size = a.distance(b);
        let (x0, x1) = (a.x.min(b.x), a.x.max(b.x));
        let (z0, z1) = (a.y.min(b.y), a.y.max(b.y));
        for &(c, d, width) in ground {
            if c.x.min(d.x) > x1 || c.x.max(d.x) < x0 || c.y.min(d.y) > z1 || c.y.max(d.y) < z0 {
                continue;
            }
            if let Some((t, _)) = segment_intersection(a, b, c, d) {
                let station = start + t * size;
                // An at-grade connection at either abutment is not an
                // underpass. Interior polyline vertices remain eligible.
                if station > length * 0.01 && station < length * 0.99 {
                    result.push((station, width));
                }
            }
        }
        start += size;
    }
    result
}

pub fn segment_intersection(a: Vec2, b: Vec2, c: Vec2, d: Vec2) -> Option<(f32, f32)> {
    let ab = b - a;
    let cd = d - c;
    let denominator = ab.cross(cd);
    if denominator.abs() < 1.0e-9 {
        return None;
    }
    let ac = c - a;
    let t = ac.cross(cd) / denominator;
    let u = ac.cross(ab) / denominator;
    if !(0.0..=1.0).contains(&t) || !(0.0..=1.0).contains(&u) {
        return None;
    }
    Some((t, u))
}

/// Compact projection of the network for the render payload and the traffic
/// kernel.  Paths are emitted as flat metre triples relative to the city origin
/// so the renderer needs no further coordinate conversion.
pub mod export {
    use super::{Connector, Junction, Lane, Network, Road};
    use crate::math::Path;
    use serde::Serialize;

    #[derive(Debug, Clone, Serialize)]
    #[serde(rename_all = "camelCase")]
    pub struct LaneRecord {
        pub id: String,
        pub road: u32,
        pub index: u8,
        pub direction: i8,
        pub width: f32,
        pub offset: f32,
        pub kind: &'static str,
        pub length: f32,
        pub from_node: u32,
        pub to_node: u32,
        pub allowed: Vec<&'static str>,
        pub successors: Vec<String>,
        pub predecessors: Vec<String>,
        pub points: Vec<[f32; 3]>,
    }

    #[derive(Debug, Clone, Serialize)]
    #[serde(rename_all = "camelCase")]
    pub struct ConnectorRecord {
        pub id: String,
        pub node: u32,
        pub from_lane: String,
        pub to_lane: String,
        pub movement: &'static str,
        pub width: f32,
        pub points: Vec<[f32; 3]>,
    }

    #[derive(Debug, Clone, Serialize)]
    #[serde(rename_all = "camelCase")]
    pub struct JunctionRecord {
        pub node: u32,
        pub kind: &'static str,
        pub roundabout: bool,
        pub centre: [f32; 2],
        pub radius: f32,
        pub ring: Vec<[f32; 2]>,
        pub walk_ring: Vec<[f32; 2]>,
        pub ports: Vec<PortRecord>,
    }

    #[derive(Debug, Clone, Serialize)]
    #[serde(rename_all = "camelCase")]
    pub struct PortRecord {
        pub road: u32,
        pub at_start: bool,
        pub station: f32,
        pub left: [f32; 2],
        pub right: [f32; 2],
        pub outer_left: [f32; 2],
        pub outer_right: [f32; 2],
    }

    #[derive(Debug, Clone, Serialize)]
    #[serde(rename_all = "camelCase")]
    pub struct RoadRecord {
        pub id: u32,
        pub class: &'static str,
        pub width: f32,
        pub median: f32,
        pub sidewalk: f32,
        pub layer: i8,
        pub bridge: bool,
        pub length: f32,
        pub trim_start: f32,
        pub trim_end: f32,
        pub deck: f32,
        pub max_grade: f32,
        pub crossing_start: bool,
        pub crossing_end: bool,
        pub walk_start: bool,
        pub walk_end: bool,
        pub has_sidewalk: bool,
        pub centreline: Vec<[f32; 3]>,
    }

    #[derive(Debug, Clone, Serialize)]
    #[serde(rename_all = "camelCase")]
    pub struct NetworkRecord {
        pub roads: Vec<RoadRecord>,
        pub lanes: Vec<LaneRecord>,
        pub connectors: Vec<ConnectorRecord>,
        pub junctions: Vec<JunctionRecord>,
        pub warnings: Vec<String>,
    }

    fn points(path: &Path) -> Vec<[f32; 3]> {
        path.points()
            .iter()
            .map(|point| [point.x, point.y, point.z])
            .collect()
    }

    fn plan(point: crate::math::Vec2) -> [f32; 2] {
        [point.x, point.y]
    }

    pub fn lane_kind(lane: &Lane) -> &'static str {
        match lane.use_kind {
            super::LaneUse::Through => "through",
            super::LaneUse::LeftTurn => "leftTurn",
            super::LaneUse::RightTurn => "rightTurn",
            super::LaneUse::Bike => "bike",
            super::LaneUse::Shoulder => "shoulder",
        }
    }

    pub fn junction_kind(junction: &Junction) -> &'static str {
        match junction.kind {
            urban::JunctionKind::Signalized => "signalized",
            urban::JunctionKind::Channelized => "channelized",
            urban::JunctionKind::Roundabout => "roundabout",
            urban::JunctionKind::GradeSeparated => "gradeSeparated",
            urban::JunctionKind::Priority => "priority",
            urban::JunctionKind::RightInRightOut => "rightInRightOut",
        }
    }

    pub fn road_class(class: urban::ModernRoadClass) -> &'static str {
        match class {
            urban::ModernRoadClass::Expressway => "expressway",
            urban::ModernRoadClass::Arterial => "arterial",
            urban::ModernRoadClass::Collector => "collector",
            urban::ModernRoadClass::Local => "local",
        }
    }

    fn lane_record(lane: &Lane) -> LaneRecord {
        LaneRecord {
            id: lane.id.clone(),
            road: lane.road,
            index: lane.index,
            direction: lane.direction,
            width: lane.width,
            offset: lane.offset,
            kind: lane_kind(lane),
            length: lane.path.length(),
            from_node: lane.from_node,
            to_node: lane.to_node,
            allowed: lane.allowed.iter().map(|m| m.as_str()).collect(),
            successors: lane.successors.clone(),
            predecessors: lane.predecessors.clone(),
            points: points(&lane.path),
        }
    }

    fn connector_record(connector: &Connector) -> ConnectorRecord {
        ConnectorRecord {
            id: connector.id.clone(),
            node: connector.node,
            from_lane: connector.from_lane.clone(),
            to_lane: connector.to_lane.clone(),
            movement: connector.movement.as_str(),
            width: connector.width,
            points: points(&connector.path),
        }
    }

    fn junction_record(junction: &Junction) -> JunctionRecord {
        JunctionRecord {
            node: junction.node,
            kind: junction_kind(junction),
            roundabout: junction.roundabout,
            centre: plan(junction.centre),
            radius: junction.radius,
            ring: junction.ring.iter().copied().map(plan).collect(),
            walk_ring: junction.walk_ring.iter().copied().map(plan).collect(),
            ports: junction
                .ports
                .iter()
                .map(|port| PortRecord {
                    road: port.road,
                    at_start: port.at_start,
                    station: port.station,
                    left: plan(port.left),
                    right: plan(port.right),
                    outer_left: plan(port.outer_left),
                    outer_right: plan(port.outer_right),
                })
                .collect(),
        }
    }

    fn road_record(road: &Road) -> RoadRecord {
        RoadRecord {
            id: road.id,
            class: road_class(road.class),
            width: road.section.width_metres,
            median: road.section.median_metres,
            sidewalk: road.section.sidewalk_metres,
            layer: road.layer,
            bridge: road.bridge,
            length: road.centreline.length(),
            trim_start: road.trim_start,
            trim_end: road.trim_end,
            deck: road.deck_thickness,
            max_grade: road.max_grade,
            crossing_start: road.crossing_start,
            crossing_end: road.crossing_end,
            walk_start: road.walk_start,
            walk_end: road.walk_end,
            has_sidewalk: road.has_sidewalk(),
            centreline: points(&road.centreline),
        }
    }

    impl Network {
        pub fn record(&self) -> NetworkRecord {
            NetworkRecord {
                roads: self.roads.iter().map(road_record).collect(),
                lanes: self.lanes.iter().map(lane_record).collect(),
                connectors: self.connectors.iter().map(connector_record).collect(),
                junctions: self.junctions.iter().map(junction_record).collect(),
                warnings: self.warnings.clone(),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spec::JunctionSpec;
    use urban::{ModernChinaSpec, generate_modern_chinese_city};

    #[test]
    fn bridge_clearance_follows_curves_and_measures_along_the_deck() {
        let p = Vec2::new;
        let deck = [p(0., 0.), p(0., 100.), p(100., 100.), p(100., 0.)];
        // One street through the empty chord, one through the actual span
        // and an approach touching the abutment.
        let streets = [
            (p(20., -5.), p(20., 5.), 9.),
            (p(35., 80.), p(35., 110.), 14.),
            (p(-5., 0.), p(5., 0.), 10.),
        ];
        assert_eq!(crossing_stations(&deck, 300., &streets), vec![(135., 14.)]);
    }

    /// The default-radius cities the grade report is quoted for.
    const SEEDS: [u32; 3] = [42, 1, 7];

    fn derived(seed: u32) -> Network {
        let city = generate_modern_chinese_city(ModernChinaSpec {
            seed,
            radius_km: 0.5,
            block_size_metres: 110.0,
            ..ModernChinaSpec::default()
        });
        derive(
            &city.nodes,
            &city.sd_roads,
            &city.hd_roads,
            city.frame,
            JunctionSpec::default(),
            city.seed,
        )
    }

    #[test]
    fn parallel_right_turns_at_a_t_junction_keep_distinct_exit_lanes() {
        let frame = CityFrameInfo {
            origin: urban::Point {
                x_km: 0.0,
                y_km: 0.0,
            },
            rotation_radians: 0.0,
        };
        let nodes: Vec<_> = [(0., 0.), (-110., 0.), (0., 110.), (0., -110.)]
            .into_iter()
            .enumerate()
            .map(|(i, (x, z))| SdNode {
                roundabout_radius_m:None,
                id: i as u32,
                point: frame.to_world(x, z),
                role: "junction".into(),
            })
            .collect();
        let class = ModernRoadClass::Arterial;
        let section = urban::cross_section(class);
        let sd: Vec<_> = (1..=3)
            .map(|id| SdRoad {
                id,
                from: id,
                to: 0,
                class,
                bridge: false,
            })
            .collect();
        let hd: Vec<_> = sd
            .iter()
            .map(|r| HdRoad {
                survey: None,
                id: r.id,
                sd_road: r.id,
                class,
                width_metres: section.width_metres,
                median_metres: section.median_metres,
                centreline: vec![nodes[r.from as usize].point, nodes[0].point],
                bridge: false,
                layer: 0,
                oneway: false,
                lanes: Vec::new(),
                connectors: Vec::new(),
            })
            .collect();
        let network = derive(&nodes, &sd, &hd, frame, JunctionSpec::default(), 42);
        let mut targets = Vec::new();
        for lane in network
            .incoming(0)
            .filter(|lane| lane.road == 1 && lane.use_kind != LaneUse::Bike)
        {
            assert!(!lane.allowed.contains(&Movement::Straight));
            if lane.allowed.contains(&Movement::Right) {
                let exits = network.successors_of(lane);
                assert_eq!(exits.len(), 1);
                assert_eq!(exits[0].road, 2);
                targets.push(exits[0].index);
            }
        }
        assert_eq!(targets, vec![1, 2]);
    }

    #[test]
    fn junctions_are_controlled_by_the_streets_that_meet() {
        use ModernRoadClass::{Arterial as A, Collector as C, Local as L};
        let kind = |classes: &[ModernRoadClass]| control_for(classes).kind;
        // A local street on a through arterial turns right in and right out.
        assert_eq!(kind(&[A, A, L]), JunctionKind::RightInRightOut);
        assert_eq!(kind(&[A, A, L, L]), JunctionKind::RightInRightOut);
        // Major streets meeting, or a collector arm on an arterial, are signalised.
        assert_eq!(kind(&[A, A, A, A]), JunctionKind::Signalized);
        assert_eq!(kind(&[A, A, C]), JunctionKind::Signalized);
        assert_eq!(kind(&[A, C, C]), JunctionKind::Signalized);
        assert_eq!(kind(&[C, C, C, C]), JunctionKind::Signalized);
        // Everything else gives way.
        assert_eq!(kind(&[C, C, L]), JunctionKind::Priority);
        assert_eq!(kind(&[C, C, C]), JunctionKind::Priority);
        assert_eq!(kind(&[L, L, L, L]), JunctionKind::Priority);
    }

    #[test]
    fn arterial_median_openings_are_three_hundred_metres_apart() {
        // CJJ 37 §6.2.8: no two signals on one arterial closer than 300 m,
        // except where two arterials cross.
        let mut closed = 0;
        for seed in SEEDS {
            let network = derived(seed);
            let arterial = |road: u32| {
                network
                    .road(road)
                    .is_some_and(|r| r.class == ModernRoadClass::Arterial)
            };
            let ramp = |road: u32| network.road(road).is_some_and(|r| r.oneway);
            let openings: Vec<&Junction> = network
                .junctions
                .iter()
                .filter(|j| j.kind == JunctionKind::Signalized)
                // A diamond's terminals are spaced by the interchange.
                .filter(|j| !j.ports.iter().any(|p| ramp(p.road)))
                .filter(|j| j.ports.iter().filter(|p| arterial(p.road)).count() == 2)
                .filter(|j| j.ports.len() >= 3)
                .collect();
            closed += network
                .junctions
                .iter()
                .filter(|j| j.kind == JunctionKind::RightInRightOut)
                .count();
            for road in network
                .roads
                .iter()
                .filter(|r| r.class == ModernRoadClass::Arterial)
            {
                let at = |node: u32| openings.iter().any(|j| j.node == node);
                let both = at(road.from_node) && at(road.to_node);
                assert!(
                    !both || road.centreline.length() >= 300.0,
                    "seed {seed}: arterial {} has signals {} m apart",
                    road.id,
                    road.centreline.length()
                );
            }
        }
        assert!(closed > 0, "no opening was ever closed");
    }

    #[test]
    fn a_right_in_right_out_junction_only_turns_right_into_or_out_of_its_side_street() {
        let mut checked = 0;
        for seed in SEEDS {
            let network = derived(seed);
            let rank = |lane: &str| {
                network
                    .lane(lane)
                    .and_then(|l| network.road(l.road))
                    .map(|r| class_rank(r.class))
                    .unwrap_or(3)
            };
            for junction in network
                .junctions
                .iter()
                .filter(|j| j.kind == JunctionKind::RightInRightOut)
            {
                let major = junction
                    .ports
                    .iter()
                    .filter_map(|p| network.road(p.road))
                    .map(|r| class_rank(r.class))
                    .min()
                    .unwrap_or(3);
                for connector in network
                    .connectors
                    .iter()
                    .filter(|c| c.node == junction.node)
                {
                    let minor =
                        rank(&connector.from_lane) > major || rank(&connector.to_lane) > major;
                    if minor {
                        assert_eq!(
                            connector.movement,
                            Movement::Right,
                            "seed {seed}: {} across the median at node {}",
                            connector.id,
                            junction.node
                        );
                        checked += 1;
                    }
                }
            }
        }
        assert!(
            checked > 0,
            "no right-in, right-out junction in the test cities"
        );
    }

    #[test]
    fn a_street_is_one_road_from_junction_to_junction() {
        // Built piece by piece, a street was trimmed at every bend and its median
        // and paint broke there. No node may join exactly two at-grade, non-bridge
        // roads of one class: that is a bend, and the two are one road. A corner
        // sharper than 35 degrees is not a bend but a corner, and stays one.
        for seed in SEEDS {
            let network = derived(seed);
            let mut at: HashMap<u32, Vec<&Road>> = HashMap::new();
            for road in &network.roads {
                at.entry(road.from_node).or_default().push(road);
                at.entry(road.to_node).or_default().push(road);
            }
            let bends = at
                .iter()
                .filter(|(node, list)| {
                    // As the join reads it: the chord over the first 15 m.
                    let out = |r: &Road| {
                        let length = r.centreline.length();
                        let (a, b) = if r.from_node == **node {
                            (
                                r.centreline.plan_at(0.0),
                                r.centreline.plan_at(length.min(15.0)),
                            )
                        } else {
                            (
                                r.centreline.plan_at(length),
                                r.centreline.plan_at((length - 15.0).max(0.0)),
                            )
                        };
                        (b - a).normalize()
                    };
                    list.len() == 2
                        && list[0].id != list[1].id
                        && list[0].class == list[1].class
                        && list.iter().all(|r| r.layer == 0 && !r.bridge)
                        && out(list[0]).dot(out(list[1])) < -(35.0_f32.to_radians().cos())
                })
                .count();
            assert_eq!(bends, 0, "seed {seed}: {bends} bends still split a street");
        }
    }

    #[test]
    fn elevated_roads_meet_the_roadbed_at_both_junction_edges() {
        // Where an elevated road meets its junction box it must already be at
        // roadbed level, and where it meets another deck in the air (no box,
        // two or more decks) it must be at viaduct height, the same as the deck
        // it meets.  The tolerance is 1 mm, well under anything visible.
        for seed in SEEDS {
            let network = derived(seed);
            let degree = |node: u32| network.incident_roads(node).len();
            for road in network.roads.iter().filter(|road| road.layer != 0) {
                let length = road.centreline.length();
                for (station, node) in [
                    (road.trim_start, road.from_node),
                    (length - road.trim_end, road.to_node),
                ] {
                    let (point, _) = road.centreline.sample(station);
                    let in_air = degree(node) >= 2 && network.junction(node).is_none();
                    let expected = if in_air { point.y } else { ROADBED_Y };
                    assert!(
                        !in_air
                            || [VIADUCT_Y, VIADUCT2_Y]
                                .iter()
                                .any(|y| (point.y - y).abs() < 1.0e-3),
                        "seed {seed}: road {} meets a deck at {:.3} m, not a viaduct level",
                        road.id,
                        point.y
                    );
                    assert!(
                        (point.y - expected).abs() < 1.0e-3,
                        "seed {seed}: road {} stands {:.3} m above roadbed where it meets \
                         its {} (station {station:.1} m)",
                        road.id,
                        point.y,
                        if in_air { "deck" } else { "junction box" }
                    );
                }
            }
        }
    }

    #[test]
    fn an_expressway_meets_no_street_and_is_reached_by_ramps() {
        // CJJ 129: an expressway is fully access-controlled. Its main line meets
        // no street at grade, every ramp leaves or joins it on the kerb side in
        // the air, and lands at a signalised terminal on a street.
        let mut ramps = 0;
        for seed in SEEDS {
            let network = derived(seed);
            // A town whose expressway has no interchange keeps it at grade:
            // lifted, it would be an island nobody can reach.
            if !network.roads.iter().any(|road| road.oneway) {
                continue;
            }
            for junction in &network.junctions {
                let main_line = junction.ports.iter().any(|port| {
                    network
                        .road(port.road)
                        .is_some_and(|road| road.is_motorway() && !road.oneway)
                });
                assert!(
                    !main_line,
                    "seed {seed}: the expressway meets a street at grade at node {}",
                    junction.node
                );
            }
            for road in network.roads.iter().filter(|road| road.oneway) {
                ramps += 1;
                let deck = [road.from_node, road.to_node]
                    .into_iter()
                    .filter(|node| network.junction(*node).is_none())
                    .count();
                let terminal = [road.from_node, road.to_node]
                    .into_iter()
                    .filter_map(|node| network.junction(node))
                    .find(|junction| junction.kind == JunctionKind::Signalized);
                assert!(
                    deck == 1 && terminal.is_some(),
                    "seed {seed}: ramp {} does not run from the deck to a signalised terminal: deck ends {deck}, junctions {:?}",
                    road.id,
                    [road.from_node, road.to_node]
                        .into_iter()
                        .map(|node| network.junction(node).map(|j| (j.kind, j.ports.len())))
                        .collect::<Vec<_>>()
                );
                // Every lane of a ramp is reached from the network and leads on.
                for id in &road.lane_ids {
                    let lane = network.lane(id).expect("a ramp's lane exists");
                    assert!(
                        !lane.successors.is_empty() && !lane.predecessors.is_empty(),
                        "seed {seed}: ramp lane {id} is a dead end"
                    );
                }
            }
        }
        assert!(ramps >= 4, "no interchange was built in any test city");
    }

    #[test]
    fn every_grade_over_the_limit_is_reported() {
        // Nothing may exceed the limit silently: each over-limit road gets exactly
        // one grade warning, and no warning refers to a road that is within it.
        for seed in SEEDS {
            let network = derived(seed);
            let over: Vec<u32> = network
                .roads
                .iter()
                .filter(|road| road.max_grade > MAX_GRADE)
                .map(|road| road.id)
                .collect();
            for id in &over {
                let prefix = format!("road {id} reaches ");
                assert!(
                    network.warnings.iter().any(|w| w.starts_with(&prefix)),
                    "seed {seed}: road {id} is over the grade limit with no warning"
                );
            }
            let grade_warnings = network
                .warnings
                .iter()
                .filter(|w| w.contains("% grade on a"))
                .count();
            assert_eq!(
                grade_warnings,
                over.len(),
                "seed {seed}: grade warnings and over-limit roads disagree"
            );
        }
    }

    #[test]
    fn elevated_roads_stay_within_the_grade_limit() {
        // Every deck is sized to the ramp its span can carry, so no elevated road
        // exceeds the grade limit.  A span too short even for a causeway is
        // reported by `derive` and fails here.
        for seed in SEEDS {
            let network = derived(seed);
            for road in network.roads.iter().filter(|road| road.layer != 0) {
                assert!(
                    road.max_grade <= MAX_GRADE,
                    "seed {seed}: road {} reaches {:.1}% grade",
                    road.id,
                    road.max_grade * 100.0
                );
            }
        }
    }
}
