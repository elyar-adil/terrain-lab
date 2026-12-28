//! Traffic: signal timing, route planning and a deterministic agent fleet.
//!
//! The project had **no traffic at all** — `urban::model::traffic` emitted a
//! static phase programme that nothing ever stepped.  This module is the whole
//! simulation: vehicles follow the connector graph, obey the signal clock, keep
//! a headway on the car in front, and stop for the signal at the end of a lane.
//!
//! It lives in Rust rather than in the renderer for one reason that matters: a
//! vehicle's route is derived from the *same* lane and connector graph the road
//! surface was drawn from.  A renderer-side simulation would have to re-derive
//! that graph from geometry and would eventually disagree with the paint on the
//! road.
//!
//! # Routes cross junctions, not lanes
//!
//! The load-bearing idea here is that a route is a sequence of **elements** —
//! lane, connector, lane, connector — not a sequence of lanes.  A route made of
//! lanes alone has to teleport from one carriageway to the next at every
//! junction, because two lanes meeting at a node are not physically joined; the
//! *connector* between them is.  Walking lanes only also means a vehicle drives
//! along the wrong path through every turn, which is precisely the junction
//! behaviour the whole port is about.
//!
//! # Model
//!
//! A rule model, documented as such: car-following with a lane-width gate,
//! signal obedience, curvature-limited corner speeds, and right-hand priority at
//! the stop line.  No lane-changing, no pedestrian interaction, no
//! traffic-capacity solution.

use std::{
    collections::{BinaryHeap, HashMap},
    sync::Arc,
};

use serde::{Deserialize, Serialize};

use crate::car::{CAR_VARIANTS, Dimensions, VehicleIdentity};
use crate::math::{Path, Rng, Vec2};
use crate::network::{LaneUse, Network};
use crate::spec::Movement;
use crate::street::SignalRig;

mod priority;
mod observed;
pub use observed::VehicleTrack;
mod trajectory;
use priority::{JunctionRules, Visit};

/// Signal cycle length, seconds.  One clock drives the lamps, the vehicles and
/// any camera the renderer attaches, so a light can never disagree with the car
/// that stopped for it.
pub const CYCLE_SECONDS: f32 = 70.0;
const GREEN: f32 = 30.;
const AMBER: f32 = 3.;
/// Integrate on a fixed time grid, independent of the GUI refresh rate.
pub const TICK: f32 = 1. / 30.;

/// Vehicle envelope, metres.
pub const CAR_LENGTH: f32 = 4.5;
pub const CAR_WIDTH: f32 = 1.85;
/// Stand-off gap kept from the car in front.
pub const MIN_GAP: f32 = 1.8;

const MAX_SPEED_RANGE: (f32, f32) = (8.5, 13.0);
const ACCEL_RANGE: (f32, f32) = (1.4, 2.35);
const BRAKE: f32 = 3.2;
const COMFORT: f32 = 1.8;
const LATERAL_ACCEL: f32 = 2.2;
/// Speed allowed inside a junction box, where turning radii and pedestrians are.
const BOX_SPEED: f32 = 5.6;
/// How long a vehicle may sit still before the graph is presumed deadlocked.
const DEADLOCK_SECONDS: f32 = 2. * CYCLE_SECONDS;

/// Relative demand for departure locations, in the city's local XZ frame.
/// It tapers to the surrounding density at the boundary of the circle.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DemandZone {
    pub centre: [f32; 2],
    pub radius: f32,
    pub weight: f32,
}

/// Reproducible, project-wide fleet. All units are metric except the two
/// livery colours, which are specified as display RGB bytes, roof first.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct TrafficProfile {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<usize>,
    pub warmup_seconds: f32,
    pub signal_offset: f32,
    pub demand: Vec<DemandZone>,
    /// Optional measured vehicle paths, relative to the end of warm-up.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tracks: Vec<VehicleTrack>,
    pub taxi_share: f32,
    pub taxi_paint: [[u8; 3]; 2],
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plate_prefix: Option<String>,
}

impl Default for TrafficProfile {
    fn default() -> Self {
        Self {
            count: None,
            warmup_seconds: 0.,
            signal_offset: 0.,
            demand: vec![],
            tracks: vec![],
            taxi_share: 0.,
            taxi_paint: [[255, 204, 8], [5, 177, 101]],
            plate_prefix: None,
        }
    }
}

impl TrafficProfile {
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.count.is_some_and(|count| count > 20000)
            || !(0.0..=120.).contains(&self.warmup_seconds)
            || !(0.0..=CYCLE_SECONDS).contains(&self.signal_offset)
            || !(0.0..=1.).contains(&self.taxi_share)
        {
            return Err("invalid traffic count, warmupSeconds, signalOffset or taxiShare");
        }
        for track in &self.tracks {
            track.validate()?;
        }
        if self.demand.iter().any(|z| {
            !(1.0..=100000.).contains(&z.radius)
                || !(0.0..=100.).contains(&z.weight)
                || z.centre.iter().any(|m| !m.is_finite() || m.abs() > 100000.)
        }) {
            return Err("invalid traffic demand zone");
        }
        if self.plate_prefix.as_deref().is_some_and(|s| crate::car::plate_region(s).is_none()) {
            return Err("platePrefix must use 京, 沪, 渝 or 新 and a letter A-Z excluding I and O");
        }
        Ok(())
    }

    fn demand_at(&self, at: Vec2) -> f32 {
        let mut factor = 1.;
        for z in &self.demand {
            let t = (at.distance(Vec2::new(z.centre[0], z.centre[1])) / z.radius).min(1.);
            factor += (z.weight - 1.) * (1. - t * t).powi(2);
        }
        factor.max(0.)
    }
}

/// Which aspect a signal shows at cycle time `t` for a given axis.
pub fn aspect_at(time: f32, axis: &str) -> u8 {
    let start = if axis == "ns" {
        0.
    } else {
        CYCLE_SECONDS * 0.5
    };
    let phase = (time - start).rem_euclid(CYCLE_SECONDS);
    if phase < GREEN {
        2
    } else if phase < GREEN + AMBER {
        1
    } else {
        0
    }
}

/// One piece of a route: a lane, or the connector that joins two lanes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Element {
    Lane(usize),
    Connector(usize),
}

#[derive(Debug, Clone)]
struct RoutePiece {
    element: Element,
    /// Route arc length at which this piece starts, so `s` is global.
    start_s: f32,
    length: f32,
    /// Global route station where the vehicle centre must stop, keeping
    /// the front bumper behind the near edge of the painted bar.
    stop_line: Option<f32>,
    /// Signal axis at the end of this piece: 0 = north-south, 1 = east-west.
    axis: u8,
}

/// The yaw a renderer must give a body whose local `+X` axis should point along
/// `direction`, in the **three.js `rotation.y` convention**.
///
/// # Why this is not `Vec2::angle()`
///
/// three.js maps a local `+X` axis to `(cos y, 0, -sin y)` in the `(x, z)`
/// ground plane, so the yaw is `atan2(-z, x)` while a plan bearing is
/// `atan2(z, x)`.  The two differ by the sign of the `z` component: a car on a
/// north-south street placed with the bearing and drawn with the yaw is driving
/// **backwards**, and on a diagonal it is out by twice the error.  The renderer
/// writes `dummy.rotation.set(0, y, 0)` for both traffic and furniture, so the
/// payload states the convention once and every writer here obeys it.
pub fn heading_for(direction: Vec2) -> f32 {
    (-direction.y).atan2(direction.x)
}

#[derive(Debug, Clone, Copy, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentPose {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    /// Yaw in radians, `heading_for` convention: a local `+X` axis maps to
    /// `(cos heading, 0, -sin heading)`.
    pub heading: f32,
    /// Rise over the wheelbase (radians), positive nose up.
    pub pitch: f32,
    /// Signed change in yaw per metre. Positive means steering left.
    pub curvature: f32,
    /// Integrated wheel travel along the route, independent of re-planning.
    pub odometer: f32,
    pub acceleration: f32,
    /// Left +1, right -1. Set on approach and through the turn.
    pub indicator: i8,
    pub speed: f32,
    /// Tint index into the renderer's car palette.
    pub colour: u8,
    /// `true` while the vehicle is stopped at a signal or in a queue.
    pub stopped: bool,
}

impl AgentPose {
    fn plan(&self) -> Vec2 {
        Vec2::new(self.x, self.z)
    }

    pub fn interpolate(self, next: Self, alpha: f32) -> Self {
        let t = alpha.clamp(0., 1.);
        let mix = |a: f32, b: f32| a + (b - a) * t;
        let delta = next.heading - self.heading;
        let speed = mix(self.speed, next.speed);
        Self {
            x: mix(self.x, next.x),
            y: mix(self.y, next.y),
            z: mix(self.z, next.z),
            heading: self.heading + t * delta.sin().atan2(delta.cos()),
            pitch: mix(self.pitch, next.pitch),
            curvature: mix(self.curvature, next.curvature),
            speed,
            stopped: speed < 0.2,
            odometer: mix(self.odometer, next.odometer),
            acceleration: mix(self.acceleration, next.acceleration),
            ..self
        }
    }
}

#[derive(Debug, Clone)]
pub struct Agent {
    identity: VehicleIdentity,
    size: Dimensions,
    route: Vec<RoutePiece>,
    piece: usize,
    /// Arc length along the current route.
    s: f32,
    speed: f32,
    max_speed: f32,
    accel: f32,
    acceleration: f32,
    odometer: f32,
    terminal: bool,
    colour: u8,
    blocked_for: f32,
    /// Queue age at the line. Preserve it through a slow first metre so
    /// simultaneous yielding vehicles cannot swap priority while starting.
    waiting:f32,
    /// Last computed world pose, kept so spawn separation can test real
    /// positions rather than re-deriving them.
    pose: AgentPose,
    /// Per-agent stream for the tie-breaks the router needs.
    rng: u32,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrafficState {
    /// Cycle time in seconds, so the renderer can phase its own signals.
    pub time: f32,
    pub agents: Vec<AgentPose>,
    /// Lit aspect per signal rig: 0 red, 1 yellow, 2 green.
    pub aspects: Vec<u8>,
    /// Vehicles that have been stationary long enough to indicate a graph
    /// deadlock, reported rather than hidden.
    pub stalled: Vec<String>,
}

/// One agent's committed movement for a step.
#[derive(Debug, Clone, Copy)]
struct Decision {
    s: f32,
    speed: f32,
    acceleration: f32,
    blocked_for: f32,
}

/// A live traffic simulation over one city's lane graph.
#[derive(Clone)]
pub struct TrafficSim {
    profile: TrafficProfile,
    network: Arc<Network>,
    agents: Vec<Agent>,
    // Independent observations do not participate in route planning.
    observed: Vec<(VehicleIdentity, AgentPose)>,
    elapsed_ticks: u64,
    time: f32,
    remainder: f64,
    /// Connector indices grouped by the lane they leave.
    successors: Arc<Vec<Vec<(usize, usize)>>>,
    /// Connector indices grouped by the lane they enter.
    predecessors: Arc<Vec<Vec<(usize, usize)>>>,
    continuous:Arc<Vec<bool>>,
    signals: Arc<Vec<SignalRig>>,
    signal_by_lane: Arc<HashMap<(u32, u32), u8>>,
    neighbours: HashMap<(i32, i32), Vec<usize>>,
    occupied: Vec<Vec<usize>>,
    turns: Vec<Vec<Visit>>,
    rules: Arc<JunctionRules>,
    lane_tracks: Arc<Vec<Path>>,
    curves: Arc<Vec<Vec<(f32, f32)>>>,
    grip: f32,
}

// Each station stores squared speed at dry lateral acceleration.
// A scan of upcoming bends avoids repeated sampling on straight roads.
fn curve_limits(path: &Path) -> Vec<(f32, f32)> {
    let mut bends = vec![];
    for &s in path
        .stations()
        .iter()
        .skip(1)
        .take(path.points().len().saturating_sub(2))
    {
        let w = s.min(path.length() - s).min(2.4);
        if w < 0.04 {
            continue;
        }
        let a = path.plan_at(s) - path.plan_at(s - w);
        let b = path.plan_at(s + w) - path.plan_at(s);
        let da = a.cross(b).abs().atan2(a.dot(b));
        let k = da / w.max(1.3);
        if k > 0.004 {
            bends.push((s, (LATERAL_ACCEL / k).max(1.)));
        }
    }
    bends
}

fn cell(p: Vec2) -> (i32, i32) {
    ((p.x / 36.).floor() as i32, (p.y / 36.).floor() as i32)
}

impl TrafficSim {
    pub fn profile(&self) -> &TrafficProfile {
        &self.profile
    }

    pub fn identity(&self, index: usize) -> VehicleIdentity {
        if index < self.agents.len() {
            self.agents[index].identity
        } else {
            self.observed[index - self.agents.len()].0
        }
    }

    /// Slippery roads reduce cruise speed and increase braking distance.
    pub fn set_grip(&mut self, grip: f32) {
        self.grip = grip.clamp(0.38, 1.);
    }
    /// Renderers may borrow the committed poses without advancing time.
    pub fn poses(&self) -> impl Iterator<Item = &AgentPose> {
        self.agents.iter().map(|a| &a.pose).chain(self.observed.iter().map(|a| &a.1))
    }

    /// Build a fleet.  Agents are spread over the network and given long
    /// routes, so a city reads as busy rather than as a single convoy.
    pub fn new(network: &Network, signals: Vec<SignalRig>, seed: u32, count: usize) -> Self {
        Self::create(network, signals, seed, count, TrafficProfile::default())
    }

    /// Start a project from one deterministic state. Fast-forwarding here
    /// also fills junctions, for which there is no legal spawn station.
    pub fn moving(
        network: &Network,
        signals: Vec<SignalRig>,
        seed: u32,
        profile: TrafficProfile,
    ) -> Result<Self, &'static str> {
        profile.validate()?;
        let count = profile.count.unwrap_or_else(|| {
            let m = network.lanes.iter().map(|l| l.path.length()).sum::<f32>();
            (m / 115.).round().clamp(32., 3200.) as usize
        });
        let ticks = (profile.warmup_seconds * 30.).round() as usize;
        let mut sim = Self::create(network, signals, seed, count, profile);
        sim.start_moving();
        for _ in 0..ticks {
            sim.tick();
        }
        sim.elapsed_ticks = 0;
        let prefix = sim.profile.plate_prefix.as_deref().and_then(crate::car::plate_region);
        for (i, track) in sim.profile.tracks.iter().enumerate() {
            let pose = track.pose(0.);
            let id = VehicleIdentity::new(seed, (sim.agents.len() + i) as u32, pose.x, pose.z, track.taxi, prefix);
            sim.observed.push((id, pose));
        }
        Ok(sim)
    }

    fn create(network: &Network, signals: Vec<SignalRig>, seed: u32, count: usize, profile: TrafficProfile) -> Self {
        let lane_count = network.lanes.len();
        let lane_tracks: Vec<_> = network.lanes.iter()
            .map(|l|trajectory::track(&l.path,l.width)).collect();
        let mut successors: Vec<Vec<(usize, usize)>> = vec![Vec::new(); lane_count];
        let mut predecessors: Vec<Vec<(usize, usize)>> = vec![Vec::new(); lane_count];
        let mut lane_by_id = std::collections::HashMap::new();
        for (index, lane) in network.lanes.iter().enumerate() {
            lane_by_id.insert(lane.id.as_str(), index);
        }
        for (connector_index, connector) in network.connectors.iter().enumerate() {
            let (Some(from), Some(to)) = (
                lane_by_id.get(connector.from_lane.as_str()).copied(),
                lane_by_id.get(connector.to_lane.as_str()).copied(),
            ) else {
                continue;
            };
            let lane = &network.lanes[from];
            let dest = &network.lanes[to];
            let motor =
                |l: &crate::network::Lane| !matches!(l.use_kind, LaneUse::Shoulder | LaneUse::Bike);
            if !motor(lane)
                || !motor(dest)
                || lane.to_node != connector.node
                || dest.from_node != connector.node
                || !lane.allowed.contains(&connector.movement)
                || !trajectory::feasible(&lane_tracks[from],&connector.path,&lane_tracks[to])
                || connector.movement == Movement::UTurn
                    && network.road(lane.road).is_some_and(|r| r.is_motorway())
            {
                continue;
            }
            successors[from].push((connector_index, to));
            predecessors[to].push((connector_index, from));
        }
        // Same `(connector, lane)` order as `successors`, so the relaxation loop
        // and the route expansion cannot disagree about which index is which.
        let signal_by_lane = signals
            .iter()
            .map(|s| ((s.road, s.junction), u8::from(s.axis != "ns")))
            .collect();
        // Reverse elimination of sinks leaves the lanes with at least one
        // indefinitely extendible route. A non-cyclic test strip may still
        // carry traffic right up to its final, legal stopping point.
        let mut degree: Vec<_>=successors.iter().map(Vec::len).collect();
        let mut sinks:Vec<_>=(0..lane_count).filter(|&i|degree[i]==0).collect();
        while let Some(i)=sinks.pop(){
            for &(_,prev) in &predecessors[i]{
                degree[prev]-=1;
                if degree[prev]==0{sinks.push(prev)}
            }
        }
        let continuous: Vec<_>=degree.into_iter().map(|v|v!=0).collect();
        let cyclic=continuous.iter().any(|&v|v);
        let curves = lane_tracks.iter()
            .chain(network.connectors.iter().map(|c| &c.path))
            .map(curve_limits)
            .collect();
        let mut sim = Self {
            network: Arc::new(network.clone()),
            agents: Vec::new(),
            observed: vec![],
            elapsed_ticks: 0,
            time: profile.signal_offset.rem_euclid(CYCLE_SECONDS),
            profile,
            remainder: 0.,
            successors: Arc::new(successors),
            predecessors: Arc::new(predecessors),
            continuous: Arc::new(continuous),
            signals: Arc::new(signals),
            signal_by_lane: Arc::new(signal_by_lane),
            neighbours: HashMap::new(),
            grip: 1.,
            occupied: vec![Vec::new(); lane_count + network.connectors.len()],
            turns: vec![vec![];network.connectors.len()],
            rules: Arc::new(JunctionRules::build(network,&lane_by_id,&lane_tracks)),
            lane_tracks: Arc::new(lane_tracks),
            curves: Arc::new(curves),
        };
        let mut rng = Rng::new(seed ^ 0x7ea11c);
        let drivable: Vec<usize> = (0..lane_count)
            .filter(|index| {
                !matches!(
                    network.lanes[*index].use_kind,
                    LaneUse::Bike | LaneUse::Shoulder
                )
            })
            .collect();
        if drivable.is_empty() {
            return sim;
        }
        let placed = count.min(drivable.len() * 2);
        // Pick destinations on the complete network. A lane's share of the
        // traffic is proportional to usable length, with urban arterials busier
        // than service streets. No dependency on camera or loaded tiles.
        let mut total = 0.;
        let mut ends = vec![];
        let mut origins = vec![];
        for i in drivable {
            if sim.successors[i].is_empty() || (cyclic && !sim.continuous[i]) {
                continue;
            }
            let lane = &network.lanes[i];
            let weight = match network.road(lane.road).map(|r| r.class) {
                Some(urban::ModernRoadClass::Local) => 0.38,
                Some(urban::ModernRoadClass::Arterial) => 1.55,
                _ => 1.,
            };
            let length = sim.lane_tracks[i].length();
            let stop = sim.junction_end(i).map_or(length, |(s, _)| s);
            if stop < CAR_LENGTH {
                continue;
            }
            let margin = 5.0_f32.min(stop * 0.4);
            let usable = stop - 2. * margin;
            // Integrate along long roads as well. An outer suburb should
            // not acquire downtown demand just because a road crosses both.
            let bins = if sim.profile.demand.is_empty() { 1 } else {
                (usable / 18.).ceil().clamp(1., 512.) as usize
            };
            let step = usable / bins as f32;
            for bin in 0..bins {
                let start = margin + bin as f32 * step;
                let demand = sim.profile.demand_at(sim.lane_tracks[i].plan_at(start + 0.5 * step));
                if demand > 0. {
                    total += length.min(2400.) * weight * demand / bins as f32;
                    ends.push(total);
                    origins.push((i, start, start + step));
                }
            }
        }
        if origins.is_empty() {
            return sim;
        }
        let prefix = sim.profile.plate_prefix.as_deref().and_then(crate::car::plate_region);
        let sizes: [_; CAR_VARIANTS] = std::array::from_fn(|i|crate::car::dimensions(seed as u64,i));
        let mut tries = 0;
        while sim.agents.len() < placed && tries < placed * 40 {
            tries += 1;
            let roll = rng.unit() * total;
            let (start, low, high) = origins[ends.partition_point(|v| *v < roll).min(origins.len() - 1)];
            // Reject a spawn that lands on top of an existing vehicle: the
            // follow logic would filter the pair as "self" and the overlap
            // would never resolve.
            // Keep the cached position consistent with the first frame of the
            // simulation. Check clearance at the actual initial station.
            let station = rng.range(low, high);
            let pose_plan = sim.lane_tracks[start].plan_at(station);
            if sim
                .agents
                .iter()
                .any(|agent| pose_plan.distance_squared(agent.pose.plan()) < 144.)
            {
                continue;
            }
            let Some(route) = sim.plan(start, 0x51ed_270b ^ (tries as u32)) else {
                continue;
            };
            let index = sim.agents.len() as u32;
            let taxi = urban::hash_u32(seed ^ 0x715e, index as i32, 53) < sim.profile.taxi_share;
            let identity = VehicleIdentity::new(seed, index, pose_plan.x, pose_plan.y, taxi, prefix);
            let size = sizes[identity.variant];
            let pose = sim.pose_at(&route, 0, station, 0.0,size.axle);
            sim.agents.push(Agent {
                identity,
                size,
                route,
                piece: 0,
                s: station,
                speed: 0.0,
                max_speed: rng.range(MAX_SPEED_RANGE.0, MAX_SPEED_RANGE.1),
                accel: rng.range(ACCEL_RANGE.0, ACCEL_RANGE.1),
                acceleration: 0.,
                odometer: 0.,
                terminal: false,
                colour: rng.int(12) as u8,
                blocked_for: 0.0,
                waiting:0.,
                pose,
                rng: 0x9e37_79b9u32.wrapping_mul(index + 1) ^ 0x1234_5678,
            });
        }
        for i in 0..sim.agents.len() {
            sim.agents[i].pose = sim.pose_of(i);
        }
        sim
    }

    pub fn agent_count(&self) -> usize {
        self.agents.len() + self.observed.len()
    }

    pub fn signals(&self) -> &[SignalRig] {
        &self.signals
    }

    pub fn network(&self) -> &Network {
        &self.network
    }

    /// Routed agents only. Use poses() for the full fleet including observations.
    pub fn agents(&self) -> &[Agent] {
        &self.agents
    }

    /// How many lanes lead into each agent's current lane, for diagnostics.
    pub fn predecessor_count(&self, index: usize) -> usize {
        self.agents
            .get(index)
            .and_then(|agent| agent.route.get(agent.piece))
            .map(|piece| match piece.element {
                Element::Lane(lane) => self.predecessors.get(lane).map(Vec::len).unwrap_or(0),
                Element::Connector(_) => 1,
            })
            .unwrap_or(0)
    }

    /// Connector indices leaving a lane, for tests and debugging tools.
    pub fn successors_of(&self, lane: usize) -> usize {
        self.successors.get(lane).map(Vec::len).unwrap_or(0)
    }

    /// Plan a route from a lane and report its piece count, for tests and
    /// debugging tools.
    pub fn try_plan(&self, lane: usize) -> Option<usize> {
        self.plan(lane, 1).map(|route| route.len())
    }

    /// Where an agent is in its route, for tests and debugging tools.
    pub fn agent_state(&self, index: usize) -> (usize, f32, usize, f32) {
        match self.agents.get(index) {
            Some(agent) => (agent.piece, agent.s, agent.route.len(), agent.speed),
            None => (0, 0.0, 0, 0.0),
        }
    }

    /// Describe one agent's route, for tests and debugging tools.
    pub fn describe_route(&self, index: usize) -> String {
        let Some(agent) = self.agents.get(index) else {
            return "no agent".into();
        };
        let mut text = format!("piece {} of {}\n", agent.piece, agent.route.len());
        for (order, piece) in agent.route.iter().enumerate() {
            let kind = match piece.element {
                Element::Lane(_) => "lane",
                Element::Connector(_) => "conn",
            };
            text.push_str(&format!(
                "  {order:>3} {kind} start {:.2} len {:.2}\n",
                piece.start_s, piece.length
            ));
        }
        text
    }

    fn path_of(&self, element: Element) -> &Path {
        match element {
            Element::Lane(index) => &self.lane_tracks[index],
            Element::Connector(index) => &self.network.connectors[index].path,
        }
    }

    fn key(&self, e: Element) -> usize {
        match e {
            Element::Lane(i) => i,
            Element::Connector(i) => self.network.lanes.len() + i,
        }
    }

    pub fn time(&self) -> f32 {
        self.time
    }

    /// Keep the city-wide simulation, including cars outside the frustum, on
    /// the same 30 Hz clock. A caller can interpolate between the last two
    /// ticks instead of running the dynamics at the presentation frame rate.
    pub fn advance(&mut self, dt: f32, mut before: impl FnMut(&Self)) -> f32 {
        if dt.is_finite() && dt > 0. {
            self.remainder += dt.min(1.) as f64 * 30.;
        }
        while self.remainder >= 1. - 1e-7 {
            before(self);
            self.tick();
            self.remainder = (self.remainder - 1.).max(0.);
        }
        self.remainder as f32
    }

    pub fn step(&mut self, dt: f32) -> TrafficState {
        self.advance(dt, |_| {});
        self.snapshot()
    }

    fn snapshot(&self) -> TrafficState {
        TrafficState {
            time: self.time,
            agents: self.poses().copied().collect(),
            aspects: self
                .signals
                .iter()
                .map(|s| aspect_at(self.time, s.axis))
                .collect(),
            stalled: self
                .agents
                .iter()
                .enumerate()
                .filter(|(_, a)| a.blocked_for > DEADLOCK_SECONDS && !a.terminal)
                .map(|(i, _)| format!("vehicle {i}"))
                .collect(),
        }
    }

    fn index_fleet(&mut self) {
        for ids in self.neighbours.values_mut() {
            ids.clear();
        }
        for ids in &mut self.occupied {
            ids.clear();
        }
        for ids in &mut self.turns {
            ids.clear();
        }
        for (i, a) in self.agents.iter().enumerate() {
            self.neighbours
                .entry(cell(a.pose.plan()))
                .or_default()
                .push(i);
            let piece = &a.route[a.piece];
            let key = self.key(piece.element);
            self.occupied[key].push(i);
            let horizon=priority::horizon(a,self.grip);
            for (k,p) in a.route.iter().enumerate().skip(a.piece.saturating_sub(1)) {
                if p.start_s-a.s>horizon {break}
                if let Element::Connector(c)=p.element
                    && k>0 && p.start_s+p.length+5.>=a.s {
                    let v=self.visit(i,a,k,c);
                    self.turns[c].push(v);
                }
            }
        }
    }

    /// Seed the first visible frame with moving traffic. Start below the
    /// stopping envelope for the next curve, leader, junction or red signal.
    pub fn start_moving(&mut self) {
        self.index_fleet();
        let speeds: Vec<_> = self
            .agents
            .iter()
            .enumerate()
            .map(|(i, a)| {
                let mut v = self.speed_limit(a) * 0.84;
                let stand = |d: f32| (2. * COMFORT * self.grip * d.max(0.)).sqrt();
                if let Some(d) = self.signal_gap(a) {
                    v = v.min(stand(d - 0.5));
                }
                if let Some(d) = self.yield_gap(i) {
                    v = v.min(stand(d - 0.4));
                }
                if let Some((d, _)) = self.leader(i) {
                    v = v.min(stand(d - MIN_GAP));
                }
                v
            })
            .collect();
        for (a, v) in self.agents.iter_mut().zip(speeds) {
            a.speed = v;
            a.pose.speed = v;
            a.pose.stopped = v < 0.2;
        }
    }

    fn tick(&mut self) {
        self.elapsed_ticks += 1;
        for ((_, pose), track) in self.observed.iter_mut().zip(&self.profile.tracks) {
            let mut next = track.pose(self.elapsed_ticks as f32 * TICK);
            next.odometer = pose.odometer + pose.plan().distance(next.plan());
            *pose = next;
        }
        // Keep the 70 s programme on an exact tick grid even after hours of
        // rendering. Preserve an arbitrary configured phase offset.
        let origin=self.profile.signal_offset;
        let frame=((self.time-origin)*30.).round()+1.;
        self.time = (origin+frame/30.).rem_euclid(CYCLE_SECONDS);
        self.index_fleet();
        // All drivers make their decisions from the same committed snapshot.
        let decisions: Vec<_> = (0..self.agents.len())
            .map(|i| self.decide(i, TICK))
            .collect();
        for (i, d) in decisions.into_iter().enumerate() {
            let a = &mut self.agents[i];
            a.odometer += (d.s - a.s).max(0.);
            a.s = d.s;
            a.speed = d.speed;
            a.acceleration = d.acceleration;
            a.blocked_for = d.blocked_for;
            if a.speed<0.2 {a.waiting+=TICK}
            else if a.speed>2. {a.waiting=0.}
            self.roll_over(i);
            self.agents[i].pose = self.pose_of(i);
        }
    }

    /// The pose of one agent at an arbitrary route arc length.
    fn pose_at(&self, route: &[RoutePiece], piece: usize, s: f32, speed: f32, half_base:f32) -> AgentPose {
        let Some(entry) = route.get(piece.min(route.len().saturating_sub(1))) else {
            return AgentPose::default();
        };
        let local = (s - entry.start_s).clamp(0.0, entry.length);
        let (position, tangent) = self.path_of(entry.element).sample(local);
        // The front and rear contact patches follow the same continuous
        // road. Fit the chassis between them instead of snapping its yaw at
        // polyline vertices. Sample across lane and junction seams.
        let axle = |at: f32| {
            let mut k = piece.min(route.len() - 1);
            while k > 0 && at < route[k].start_s {
                k -= 1;
            }
            while k + 1 < route.len() && at >= route[k + 1].start_s {
                k += 1;
            }
            self.path_of(route[k].element)
                .sample(at - route[k].start_s)
                .0
        };
        let front = axle(s + half_base);
        let rear = axle(s - half_base);
        let chord = Vec2::new(front.x - rear.x, front.z - rear.z);
        let dir = if chord.length() > 0.01 {
            chord
        } else {
            tangent
        };
        let a = Vec2::new(position.x - rear.x, position.z - rear.z);
        let b = Vec2::new(front.x - position.x, front.z - position.z);
        let k = -2. * a.cross(b) / (a.length() * b.length() * chord.length()).max(0.1);
        let indicator = route
            .iter()
            .skip(piece)
            .take(2)
            .find_map(|piece| match piece.element {
                Element::Connector(i) if piece.start_s - s <= (speed * 3.5).clamp(15., 50.) => {
                    let c = &self.network.connectors[i];
                    Some(match c.movement {
                        Movement::Left | Movement::UTurn => 1,
                        Movement::Right => -1,
                        _ => 0,
                    })
                }
                _ => None,
            })
            .unwrap_or(0);
        AgentPose {
            x: position.x,
            y: (front.y + rear.y) * 0.5,
            z: position.z,
            heading: heading_for(dir),
            pitch: (front.y - rear.y).atan2(chord.length().max(0.01)),
            curvature: k.clamp(-0.27, 0.27),
            indicator,
            speed,
            stopped: speed < 0.2,
            ..Default::default()
        }
    }

    fn pose_of(&self, index: usize) -> AgentPose {
        let agent = &self.agents[index];
        let pose = self.pose_at(&agent.route, agent.piece, agent.s, agent.speed,agent.size.axle);
        AgentPose {
            colour: agent.colour,
            odometer: agent.odometer,
            acceleration: agent.acceleration,
            ..pose
        }
    }

    #[cfg(test)]
    fn next_turn(&self, a: &Agent) -> Option<(usize, f32)> {
        let k = if matches!(a.route[a.piece].element, Element::Connector(_)) {
            a.piece
        } else {
            a.piece + 1
        };
        let p = a.route.get(k)?;
        if let Element::Connector(c) = p.element {
            Some((c, p.start_s - a.s))
        } else {
            None
        }
    }

    fn signal_gap(&self, agent: &Agent) -> Option<f32> {
        for entry in &agent.route[agent.piece..] {
            if entry.start_s - agent.s > 115. {
                break;
            }
            let Some(line) = entry.stop_line else {
                continue;
            };
            let remaining = line - agent.s - (agent.size.nose - CAR_LENGTH*0.5).max(0.);
            if remaining < 0. {
                continue;
            }
            let axis = if entry.axis == 0 { "ns" } else { "ew" };
            let aspect = aspect_at(self.time, axis);
            // Start to brake before amber if the speed and distance mean
            // this car cannot reach the line during this green. Once the
            // bumper crosses on green, finish the movement.
            let phase = (self.time
                - if entry.axis == 0 {
                    0.
                } else {
                    CYCLE_SECONDS * 0.5
                })
            .rem_euclid(CYCLE_SECONDS);
            let until = (GREEN - phase).max(0.);
            let window = (agent.speed / (COMFORT * self.grip) + 1.).max(4.);
            let available = (until - 0.35).max(0.);
            let approach = (agent.speed + 0.5*agent.acceleration.min(0.)*available).max(0.);
            let reach = approach * available * 0.92;
            if aspect != 2 || (until < window && remaining > reach)
            {
                return Some(remaining);
            }
        }
        None
    }

    fn cruise(&self, agent: &Agent, element: Element) -> f32 {
        let lane = match element {
            Element::Lane(i) => &self.network.lanes[i],
            Element::Connector(i) => {
                let c = &self.network.connectors[i];
                if c.movement != Movement::Straight {
                    return if c.movement == Movement::UTurn {
                        2.8
                    } else {
                        BOX_SPEED
                    };
                }
                let Some(lane) = self.network.lane(&c.from_lane) else {
                    return BOX_SPEED;
                };
                lane
            }
        };
        let Some(road) = self.network.road(lane.road) else {
            return BOX_SPEED;
        };
        if road.oneway {
            return agent.max_speed.min(40. / 3.6);
        }
        use urban::ModernRoadClass::*;
        match road.class {
            Expressway => (agent.max_speed * 2.05).clamp(60. / 3.6, 80. / 3.6),
            Arterial => agent.max_speed.min(50. / 3.6),
            Collector => agent.max_speed.min(40. / 3.6),
            Local => agent.max_speed.min(30. / 3.6),
        }
    }

    fn speed_limit(&self, a: &Agent) -> f32 {
        let mut limit = self.cruise(a, a.route[a.piece].element).powi(2) * self.grip;
        let brake = COMFORT * self.grip;
        let horizon = limit / (2. * brake) + 14.;
        for entry in &a.route[a.piece..] {
            let start = entry.start_s - a.s;
            if start > horizon {
                break;
            }
            let braking = |d: f32| 2. * brake * (d - 3.2).max(0.);
            limit = limit.min(self.cruise(a, entry.element).powi(2) * self.grip + braking(start));
            let bends = &self.curves[self.key(entry.element)];
            let next = bends.partition_point(|(s, _)| *s + start < -1.5);
            for &(s, v2) in &bends[next..] {
                if s + start > horizon {
                    break;
                }
                limit = limit.min(v2 * self.grip + braking(s + start));
            }
        }
        limit.sqrt()
    }

    fn decide(&self, index: usize, dt: f32) -> Decision {
        let a = &self.agents[index];
        let speed = a.speed;
        let mut target = self.speed_limit(a);
        let mut hard = f32::INFINITY;
        let mut stop = self.signal_gap(a).unwrap_or(f32::INFINITY);
        if stop > 0. {
            if let Some(d) = self.yield_gap(index) {
                stop = stop.min(d);
            }
        }
        let last = a.route.last().unwrap();
        if a.terminal || matches!(last.element,Element::Lane(i) if self.successors[i].is_empty()) {
            stop = stop.min((last.start_s + last.length - a.size.nose - a.s).max(0.));
        }
        let comfort = COMFORT * self.grip;
        if let Some((space, lead_speed)) = self.leader(index) {
            let free = (space - MIN_GAP).max(0.);
            let headway = 1.35 / self.grip.sqrt();
            target = target.min((lead_speed + 0.49 * (free - speed * headway)).max(0.));
            target = target.min((lead_speed.powi(2) + 2. * comfort * free).sqrt());
            if lead_speed < 0.2 {
                stop = stop.min(free);
            }
            // Hard cap is contact prevention, distinct from the desired
            // standing clearance. A leader at cruise also travels this tick.
            hard = (space - 0.32 + lead_speed * dt - 0.5 * 7. * dt * dt).max(0.);
        }
        // Start braking a little ahead of the comfortable stopping parabola
        // so jerk-limited acceleration can pass continuously through zero.
        let margin = 0.10 + 0.44 * speed;
        target = target.min((2. * comfort * (stop - margin).max(0.)).sqrt());
        let demand =
            ((target - speed) * 1.55).clamp(-BRAKE * self.grip, a.accel * self.grip.sqrt());
        let mut accel = demand.clamp(a.acceleration - 3.7 * dt, a.acceleration + 2.8 * dt);
        if stop.is_finite() && speed > 0.01 {
            let need = speed * speed / (2. * (stop - 0.08).max(0.01));
            if need > comfort || stop < 3. {
                accel = accel.min(-need.min(6.8 * self.grip));
            }
        }
        let mut v = (speed + accel * dt).max(0.);
        let mut ds = (speed + v) * 0.5 * dt;
        if ds >= stop.min(hard) {
            ds = stop.min(hard);
            v = 0.;
        }
        if speed < 0.03 && target < 0.03 {
            v = 0.;
            ds = 0.;
        }
        Decision {
            s: a.s + ds,
            speed: v,
            acceleration: if v <= 0. { 0. } else { accel },
            blocked_for: if v < 0.2 { a.blocked_for + dt } else { 0. },
        }
    }

    /// Extend before reaching the final lane so a driver has sight of
    /// the next curve in time to brake. Retain the previous connector near
    /// the seam. Route rebasing never changes the odometer.
    fn roll_over(&mut self, index: usize) {
        let a = &mut self.agents[index];
        while a.piece + 1 < a.route.len() && a.s >= a.route[a.piece + 1].start_s {
            a.piece += 1;
        }
        let end = a.route.last().unwrap();
        if a.terminal || end.start_s + end.length - a.s > 180. {
            return;
        }
        let Element::Lane(lane) = end.element else {
            a.terminal = true;
            return;
        };
        let salt = a.rng.wrapping_add(1);
        let Some(route) = self.plan(lane, salt) else {
            self.agents[index].terminal = true;
            return;
        };
        let a = &mut self.agents[index];
        a.rng = salt;
        let drop = a.piece.saturating_sub(1);
        let base = a.route[drop].start_s;
        let start = a.route.last().unwrap().start_s;
        a.route.drain(0..drop);
        a.piece -= drop;
        a.s -= base;
        a.route.pop();
        for p in &mut a.route {
            p.start_s -= base;
            p.stop_line = p.stop_line.map(|s| s - base);
        }
        a.route.extend(route.into_iter().map(|mut p| {
            p.start_s += start - base;
            p.stop_line = p.stop_line.map(|s| s + start - base);
            p
        }));
    }

    /// Plan a route through the connector graph.
    ///
    /// Dijkstra runs over *lanes*, where an edge is a connector.  The result is
    /// then expanded into the lane/connector/lane sequence a vehicle physically
    /// drives, which is the whole point: the path a car takes through a junction
    /// is the connector curve that was drawn there.
    fn plan(&self, origin_lane: usize, salt: u32) -> Option<Vec<RoutePiece>> {
        if origin_lane >= self.network.lanes.len() {
            return None;
        }
        let lane_count = self.network.lanes.len();
        let mut best = vec![f32::INFINITY; lane_count];
        let mut previous: Vec<Option<(usize, usize)>> = vec![None; lane_count];
        let mut open = BinaryHeap::new();
        best[origin_lane] = 0.0;
        open.push(QueueEntry {
            cost: 0.0,
            lane: origin_lane,
        });
        let mut target = usize::MAX;
        let mut target_cost = 0.0_f32;
        let mut settled = 0;
        while let Some(QueueEntry { cost, lane }) = open.pop() {
            if cost > best[lane] {
                continue;
            }
            settled += 1;
            if lane != origin_lane && cost > target_cost {
                target = lane;
                target_cost = cost;
            }
            // Edge costs are nominal travel times. Plan about a minute
            // ahead, then extend while the driver still has braking room.
            if cost > 75.0 || settled > 800 {
                break;
            }
            for &(connector, to) in &self.successors[lane] {
                if to >= lane_count || (self.continuous[origin_lane] && !self.continuous[to]) {
                    continue;
                }
                let path = &self.network.connectors[connector].path;
                // The movement preference is a *cost* in the search, not a
                // post-hoc re-sample.  Re-sampling the chosen connector after
                // the fact is what produced routes that stepped from one lane
                // straight to another with no connector between them, and a
                // vehicle on such a route teleports across the junction.
                let bias = match self.network.connectors[connector].movement {
                    Movement::Straight => 1.00,
                    Movement::Right => 1.15,
                    Movement::Left => 1.35,
                    Movement::UTurn => 3.00,
                };
                let preference = 0.91 + 0.18 * urban::hash_u32(salt, lane as i32, to as i32);
                let cost = cost
                    + preference
                        * (path.length() / 7. * bias + self.network.lanes[to].path.length() / 11.);
                if cost < best[to] {
                    best[to] = cost;
                    previous[to] = Some((lane, connector));
                    open.push(QueueEntry { cost, lane: to });
                }
            }
        }
        if target == usize::MAX {
            return None;
        }
        // Walk the chain back to the origin, collecting (from, connector, to).
        let mut chain: Vec<(usize, usize)> = Vec::new();
        let mut cursor = target;
        let mut guard = 0;
        while cursor != origin_lane && guard < 256 {
            let (from, connector) = previous[cursor]?;
            chain.push((from, connector));
            cursor = from;
            guard += 1;
        }
        chain.reverse();
        if chain.is_empty() || cursor != origin_lane {
            return None;
        }
        // Expand into pieces.  The connector chain Dijkstra returned is used
        // verbatim: it is the only thing guaranteed to join the two lanes, and
        // re-choosing a connector here is exactly how a lane-to-lane step with
        // no geometry in between slips in.
        let mut lanes: Vec<usize> = vec![origin_lane];
        let mut connectors: Vec<usize> = Vec::with_capacity(chain.len());
        for &(from, connector) in &chain {
            let (_, to) = self.successors[from]
                .iter()
                .find(|(index, _)| *index == connector)?;
            connectors.push(connector);
            lanes.push(*to);
        }
        // Build the element sequence first.  The lane/connector alternation is
        // *structural*: emitting pieces in a single pass and skipping any piece
        // with a degenerate length silently produced lane→lane steps with no
        // connector between them, and a vehicle on such a route teleports across
        // the junction.  Deciding the sequence up front makes that impossible.
        let mut steps: Vec<Element> = Vec::with_capacity(lanes.len() + connectors.len());
        steps.push(Element::Lane(lanes[0]));
        for (index, connector) in connectors.iter().enumerate() {
            steps.push(Element::Connector(*connector));
            steps.push(Element::Lane(lanes[index + 1]));
        }
        let mut pieces: Vec<RoutePiece> = Vec::with_capacity(steps.len());
        let mut start_s = 0.0;
        for step in &steps {
            let length = self.path_of(*step).length();
            // Include the last lane: when a route ends it is extended at
            // the junction, so the signal also governs that crossing.
            let stop = match step {
                Element::Lane(lane) => self.junction_end(*lane),
                _ => None,
            };
            pieces.push(RoutePiece {
                element: *step,
                start_s,
                length,
                stop_line: stop.map(|(local, _)| start_s + local),
                axis: stop.map_or(0, |(_, axis)| axis),
            });
            start_s += length;
        }
        if pieces.len() < 2 {
            return None;
        }
        Some(pieces)
    }

    /// Lane-local stop station of a car's centre and the governing signal axis.
    fn junction_end(&self, lane_index: usize) -> Option<(f32, u8)> {
        let lane = &self.network.lanes[lane_index];
        let road = self.network.road(lane.road)?;
        let axis = *self.signal_by_lane.get(&(lane.road, lane.to_node))?;
        let spec = &self.network.spec;
        let setback = spec.stop_line_at(road.class) + spec.stop_line_width * 0.5;
        let station = (self.lane_tracks[lane_index].length() - setback - CAR_LENGTH * 0.5).max(0.0);
        Some((station, axis))
    }
}

#[derive(PartialEq)]
struct QueueEntry {
    cost: f32,
    lane: usize,
}

// `f32` is not `Eq`, but the ordering below is a total order over the finite
// costs this queue ever holds, which is all `BinaryHeap` requires.  Stating that
// explicitly is the standard way to express it.
impl Eq for QueueEntry {}

/// Reversed ordering, so `BinaryHeap` behaves as a min-heap.
impl Ord for QueueEntry {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        other
            .cost
            .partial_cmp(&self.cost)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| other.lane.cmp(&self.lane))
    }
}

impl PartialOrd for QueueEntry {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

/// Build a fleet for a city.  Returns `None` when the network has no drivable
/// lane, so the renderer can skip the whole traffic layer.
pub fn simulate(
    network: &Network,
    signals: Vec<SignalRig>,
    seed: u32,
    count: usize,
) -> Option<TrafficSim> {
    let sim = TrafficSim::new(network, signals, seed, count);
    if sim.agent_count() == 0 {
        None
    } else {
        Some(sim)
    }
}

/// Initial fleet state at cycle time zero, for the renderer's first frame.
pub fn initial_state(sim: &TrafficSim) -> TrafficState {
    sim.snapshot()
}

/// Conservative entry permission from rest. No unsignalled right-turn
/// exemption is inferred without a dedicated head and conflict checks.
pub fn permits(aspect: u8, _movement: Movement) -> bool {
    aspect == 2
}

/// Convenience for tools that want a lane's identity from an agent's route.
pub fn route_lane_count(sim: &TrafficSim, index: usize) -> usize {
    sim.agents
        .get(index)
        .map(|agent| {
            agent
                .route
                .iter()
                .filter(|piece| matches!(piece.element, Element::Lane(_)))
                .count()
        })
        .unwrap_or(0)
}

#[cfg(test)]
mod audit;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::MeshBuilder;
    use crate::network::derive;
    use crate::spec::JunctionSpec;
    use crate::street::build;
    use urban::{ModernChinaSpec, generate_modern_chinese_city};

    fn city() -> (urban::ModernCity, Network, Vec<SignalRig>) {
        let city = generate_modern_chinese_city(ModernChinaSpec {
            seed: 42,
            radius_km: 0.5,
            block_size_metres: 110.0,
            ..ModernChinaSpec::default()
        });
        let network = derive(
            &city.nodes,
            &city.sd_roads,
            &city.hd_roads,
            city.frame,
            JunctionSpec::default(),
            city.seed,
        );
        let mut builder = MeshBuilder::new();
        let street = build(&network, &mut builder, city.seed);
        (city, network, street.signals)
    }

    #[test]
    fn a_pose_yaw_puts_the_nose_where_the_vehicle_is_going() {
        // The renderer writes `dummy.rotation.set(0, heading, 0)`, and three.js
        // maps a local `+X` axis to `(cos h, 0, -sin h)`.  If the payload's
        // heading were a plan bearing instead, a vehicle on a north-south street
        // would be drawn driving backwards.
        for (direction, expected_x, expected_z) in [
            (Vec2::new(1.0, 0.0), 1.0, 0.0),
            (Vec2::new(0.0, 1.0), 0.0, 1.0),
            (Vec2::new(0.0, -1.0), 0.0, -1.0),
            (Vec2::new(-1.0, 0.0), -1.0, 0.0),
        ] {
            let heading = heading_for(direction);
            // Reproduce three.js' Y-Euler on a local +X axis.
            let (sin, cos) = heading.sin_cos();
            let mapped = Vec2::new(cos, -sin);
            assert!(
                (mapped.x - expected_x).abs() < 1.0e-4 && (mapped.y - expected_z).abs() < 1.0e-4,
                "heading {heading} maps +X to {mapped:?}, expected ({expected_x}, {expected_z})"
            );
        }
    }

    #[test]
    fn a_city_gets_a_fleet_that_actually_moves() {
        let (city, network, signals) = city();
        let mut sim = simulate(&network, signals, city.seed, 40).expect("no fleet");
        assert!(sim.agent_count() >= 8, "only {} agents", sim.agent_count());
        let start = initial_state(&sim);
        assert!(sim.agents.iter().any(|agent| agent.s > 6.0));
        for (i, pose) in start.agents.iter().enumerate() {
            assert!(pose.plan().distance(sim.agents[i].pose.plan()) < 0.01);
            assert!(
                start.agents[..i]
                    .iter()
                    .all(|other| pose.plan().distance(other.plan()) >= 12.0)
            );
        }
        for _ in 0..240 {
            sim.step(1.0 / 30.0);
        }
        let later = sim.step(0.0);
        let moved = later
            .agents
            .iter()
            .zip(start.agents.iter())
            .filter(|(a, b)| (a.x - b.x).hypot(a.z - b.z) > 5.0)
            .count();
        assert!(
            moved > 3,
            "only {moved} of {} vehicles moved",
            later.agents.len()
        );
    }

    #[test]
    fn vehicles_never_teleport_through_a_junction() {
        let (city, network, signals) = city();
        let mut sim = simulate(&network, signals, city.seed, 30).unwrap();
        let mut previous = initial_state(&sim).agents;
        for _ in 0..900 {
            let state = sim.step(1.0 / 20.0);
            for (index, pose) in state.agents.iter().enumerate() {
                let previous_pose = &previous[index];
                let jump = (pose.x - previous_pose.x).hypot(pose.z - previous_pose.z);
                // At 20 Hz a 13 m/s vehicle covers 0.65 m.  6 m is a generous
                // bound that still catches a graph discontinuity — and it is the
                // assertion that failed before routes were rebuilt to include the
                // connector curves.
                assert!(
                    jump < 6.0,
                    "vehicle {index} jumped {jump:.2} m in one step from ({:.1},{:.1},{:.1}) to ({:.1},{:.1},{:.1})",
                    previous_pose.x,
                    previous_pose.y,
                    previous_pose.z,
                    pose.x,
                    pose.y,
                    pose.z
                );
            }
            previous = state.agents;
        }
    }

    #[test]
    fn routes_actually_traverse_the_connectors() {
        let (city, network, signals) = city();
        let sim = simulate(&network, signals, city.seed, 30).unwrap();
        // Every vehicle must be routed across junctions, not along a single
        // lane's centreline: a multi-leg route is what makes the intersection
        // geometry in `network.connectors` load-bearing.
        let multi = (0..sim.agent_count())
            .filter(|index| route_lane_count(&sim, *index) >= 3)
            .count();
        assert!(
            multi * 2 >= sim.agent_count(),
            "only {multi} of {} routes cross a junction",
            sim.agent_count()
        );
    }

    #[test]
    fn vehicles_stay_on_the_lane_or_connector_geometry() {
        let (city, network, signals) = city();
        let mut sim = simulate(&network, signals, city.seed, 24).unwrap();
        // Precompute the polyline of every drivable path once; the per-frame test
        // is a distance-to-polyline over hundreds of thousands of segments
        // otherwise.
        let polylines: Vec<Vec<Vec2>> = (0..network.lanes.len())
            .map(|index| {
                network.lanes[index]
                    .path
                    .points()
                    .iter()
                    .map(|v| Vec2::new(v.x, v.z))
                    .collect()
            })
            .chain(network.connectors.iter().map(|connector| {
                connector
                    .path
                    .points()
                    .iter()
                    .map(|v| Vec2::new(v.x, v.z))
                    .collect()
            }))
            .collect();
        for _ in 0..200 {
            let state = sim.step(1.0 / 20.0);
            for pose in &state.agents {
                let point = Vec2::new(pose.x, pose.z);
                let nearest = polylines
                    .iter()
                    .map(|plan| crate::math::distance_to_polyline(point, plan))
                    .fold(f32::MAX, f32::min);
                // A vehicle sits on a lane centre, so its body reaches half a
                // width either side; allow that plus a small numeric margin.
                assert!(
                    nearest < CAR_WIDTH * 0.5 + 0.4,
                    "a vehicle sits {nearest:.2} m from any driven path"
                );
            }
        }
    }

    #[test]
    fn the_signal_clock_gives_each_axis_a_real_green() {
        // A full amber and all-red clearance interval for each axis.
        assert_eq!(aspect_at(0.0, "ns"), 2);
        assert_eq!(aspect_at(29.9, "ns"), 2);
        assert_eq!(aspect_at(30.4, "ns"), 1);
        assert_eq!(aspect_at(33.5, "ns"), 0);
        assert_eq!(aspect_at(35.5, "ns"), 0);
        assert_eq!(aspect_at(36.0, "ew"), 2);
        assert_eq!(aspect_at(65.4, "ew"), 1);
        assert_eq!(aspect_at(68.5, "ew"), 0);
        for step in 0..1400 {
            let t = step as f32 * 0.1;
            assert!(
                !(aspect_at(t, "ns") == 2 && aspect_at(t, "ew") == 2),
                "both axes green at {t:.1}s"
            );
        }
    }

    #[test]
    fn downstream_red_stops_the_bumper_at_the_class_specific_line() {
        let (city, network, signals) = city();
        let mut sim = simulate(&network, signals, city.seed, 40).unwrap();
        // Exercise a real route beyond the first junction, where a local
        // station accidentally compared with a global distance misses reds.
        let (mut car, index, line) = sim
            .agents
            .iter()
            .find_map(|agent| {
                agent.route.iter().enumerate().find_map(|(index, p)| {
                    let Element::Lane(lane) = p.element else {
                        return None;
                    };
                    let road = network.road(network.lanes[lane].road)?;
                    if p.start_s < 30.0
                        || p.length < 30.0
                        || road.class == urban::ModernRoadClass::Local
                        || p.stop_line.is_none()
                    {
                        return None;
                    }
                    let line = p.start_s + p.length
                        - network.spec.stop_line_at(road.class)
                        - network.spec.stop_line_width * 0.5;
                    Some((agent.clone(), index, line))
                })
            })
            .expect("generated routes should include a second signal");
        car.piece = index;
        car.s = line - CAR_LENGTH * 0.5 - 5.0;
        car.speed = 5.0;
        let red = if car.route[index].axis == 0 {
            CYCLE_SECONDS * 0.5
        } else {
            0.0
        };
        sim.agents = vec![car];
        sim.time = red;
        for _ in 0..50 {
            sim.step(0.1);
            assert!(sim.agents[0].s + CAR_LENGTH * 0.5 <= line + 0.001);
        }
        assert_eq!(sim.agents[0].speed, 0.0);
        assert!(line - sim.agents[0].s - CAR_LENGTH * 0.5 < 0.5);
        sim.time = CYCLE_SECONDS * 0.5 - red;
        for _ in 0..15 {
            sim.step(0.1);
        }
        assert!(sim.agents[0].s + CAR_LENGTH * 0.5 > line);
    }

    #[test]
    fn a_vehicle_holds_at_a_red_and_releases_on_green() {
        let (city, network, signals) = city();
        let mut sim = simulate(&network, signals, city.seed, 40).unwrap();
        let mut saw_stop = false;
        let mut saw_moving = false;
        for _ in 0..900 {
            let state = sim.step(1.0 / 20.0);
            saw_stop |= state.agents.iter().any(|pose| pose.stopped);
            saw_moving |= state.agents.iter().any(|pose| pose.speed > 3.0);
        }
        assert!(saw_stop, "no vehicle ever stopped: signals are not binding");
        assert!(saw_moving, "the whole fleet is stopped");
        assert!(
            sim.step(0.0).stalled.is_empty(),
            "the fleet deadlocked, which means the graph has a trap"
        );
    }

    #[test]
    fn varied_frame_pacing_produces_the_same_route_station_and_pose() {
        let (city, network, signals) = city();
        let mut a = simulate(&network, signals, city.seed, 48).unwrap();
        a.start_moving();
        let mut b = a.clone();
        let mut c = a.clone();
        for _ in 0..360 {
            a.advance(1. / 60., |_| {});
        }
        for _ in 0..30 {
            for dt in [0.005, 0.015, 0.04, 0.14] {
                b.advance(dt, |_| {});
            }
        }
        for _ in 0..6 {
            c.advance(1., |_| {});
        }
        for ((a, b), c) in a.poses().zip(b.poses()).zip(c.poses()) {
            assert_eq!(a.odometer, b.odometer);
            assert_eq!(b.odometer, c.odometer);
            assert_eq!(a.plan(), c.plan());
            assert_eq!(a.speed, c.speed);
        }
    }

    #[test]
    fn yaw_interpolation_takes_the_short_arc_through_west() {
        let a = AgentPose {
            heading: 3.12,
            ..Default::default()
        };
        let b = AgentPose {
            heading: -3.12,
            ..Default::default()
        };
        let m = a.interpolate(b, 0.5);
        assert!((m.heading - std::f32::consts::PI).abs() < 1.0e-5);
    }

    #[test]
    fn moving_fleet_respects_tick_distance_and_keeps_ids_through_replans() {
        let (city, network, signals) = city();
        let mut sim = simulate(&network, signals, city.seed, 80).unwrap();
        sim.start_moving();
        let mut prev = sim.poses().copied().collect::<Vec<_>>();
        let mut worst: f32 = 0.;
        let mut harsh = 0;
        let mut replans = 0;
        let mut turns = 0;
        for _ in 0..3600 {
            let old: Vec<_> = sim.agents.iter().map(|a| a.rng).collect();
            sim.advance(TICK, |_| {});
            assert_eq!(sim.agent_count(), prev.len());
            for (i, (a, b)) in prev.iter_mut().zip(sim.poses()).enumerate() {
                let distance = b.plan().distance(a.plan());
                let integrated = (a.speed + b.speed) * 0.5 * TICK;
                let step = b.odometer - a.odometer;
                worst = worst.max((distance - integrated).abs());
                if b.speed - a.speed < -7. * TICK {
                    harsh += 1;
                }
                replans += usize::from(old[i] != sim.agents[i].rng);
                turns += usize::from(b.curvature.abs() > 0.08 && b.speed > 1.);
                assert_eq!(a.colour, b.colour);
                assert!(b.pitch.is_finite() && b.curvature.is_finite());
                assert!(
                    distance <= step + 0.006,
                    "car {i} moved {distance} m, odometer {step} m. Old {a:?} new {b:?}. {}",
                    sim.describe_route(i)
                );
                assert!(step >= 0. && step <= (a.speed + 2.5 * TICK) * TICK + 0.002);
                assert!(b.speed - a.speed < 2.5 * TICK + 0.001);
                *a = *b;
            }
        }
        eprintln!(
            "worst residual {worst} m, abrupt braking ticks {harsh}, replans {replans}, turning ticks {turns}"
        );
        assert!(turns > 0);
        assert!(replans > 0);
        assert_eq!(harsh, 0);
        assert!(worst < 0.003);
    }

    #[test]
    fn the_simulation_is_deterministic() {
        let (city, network, signals) = city();
        let run = || {
            let mut sim = simulate(&network, signals.clone(), city.seed, 20).unwrap();
            for _ in 0..120 {
                sim.step(1.0 / 30.0);
            }
            sim.step(0.0)
        };
        let first = run();
        let second = run();
        assert_eq!(first.agents.len(), second.agents.len());
        for (a, b) in first.agents.iter().zip(second.agents.iter()) {
            assert!((a.x - b.x).abs() < 1.0e-6 && (a.z - b.z).abs() < 1.0e-6);
        }
    }
}
