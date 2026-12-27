//! Metric reference plans. Source geometry, estimates and procedural infill
//! remain separately identifiable in every saved project.
use super::*;
use city_scene::math::{Vec2, point_in_ring, signed_area};
use std::collections::{BTreeMap, HashSet};
use urban::{BuildingRecipe, ExternalNode, ExternalRoad, ModernBuilding, ParcelUse, Point};

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Config {
    map: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    tree_survey: Option<SurveyInput>,
    seed: u32,
    radius_km: f32,
    density: f32,
    fill_missing: bool,
    #[serde(default)]
    climate: urban::SiteClimate,
    #[serde(default)]
    traffic: city_scene::traffic::TrafficProfile,
    view: View,
    #[serde(default)]
    recipes: BTreeMap<String, BuildingRecipe>,
    #[serde(default)]
    street_rules: Vec<StreetRule>,
    #[serde(default)]
    landmarks: Vec<Landmark>,
    #[serde(default)]
    open_spaces: Vec<Vec<[f32; 2]>>,
    rules: Vec<Rule>,
}

/// Source plans can share a survey file. Generated projects embed a snapshot
/// so re-import and edit/save still work after moving the project directory.
#[derive(Deserialize, Serialize)]
#[serde(untagged)]
enum SurveyInput {
    File(String),
    Inline(urban::TreeSurvey),
}

impl SurveyInput {
    fn load(self, config: Option<&Path>) -> Result<urban::TreeSurvey> {
        let survey = match self {
            Self::Inline(survey) => survey,
            Self::File(name) => match config {
                Some(path) => serde_json::from_slice(&fs::read(path.with_file_name(&name))?)?,
                None if name == "maps/kuitun-trees.json" => {
                    serde_json::from_slice(include_bytes!("../maps/kuitun-trees.json"))?
                }
                None => return Err(format!("unknown bundled tree survey '{name}'").into()),
            },
        };
        survey.validate()?;
        for tree in &survey.trees {
            if !city_scene::species::SPECIES
                .iter()
                .any(|s| s.key == tree.species)
            {
                return Err(
                    format!("unknown species '{}' for tree '{}'", tree.species, tree.id).into(),
                );
            }
        }
        Ok(survey)
    }
}
/// A section is assigned to a named way, to a list of source ids, or to an
/// individual arm between two named junctions. All dimensions are in metres.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct StreetRule {
    #[serde(default)]
    ids: Vec<u64>,
    name: Option<String>,
    section: StreetSection,
    line: Option<Vec<[f32; 2]>>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct StreetSection {
    lanes: u8,
    lane_width: f32,
    median: f32,
    sidewalk: f32,
    #[serde(default)]
    bike: f32,
    #[serde(default)]
    shoulder: f32,
    #[serde(default)]
    inner: f32,
}

/// The same facade generator serves imported footprints and visual estimates.
/// Keep estimates outside OSM data so their provenance survives a re-import.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Landmark {
    id: u64,
    kind: String,
    centre: [f32; 2],
    size: [f32; 2],
    yaw: f32,
    floors: u16,
    height: f32,
    recipe: Option<String>,
    source: String,
    #[serde(default)]
    chamfer: f32,
}
impl Landmark {
    fn footprint(&self) -> Result<Building> {
        let [x, z] = self.centre;
        let [a, b] = self.size.map(|v| v * 0.5);
        let d = self.chamfer;
        if a < 1.5 || b < 1.5 || !(0.0..a.min(b)).contains(&d) || self.source.trim().is_empty() {
            return Err(format!("invalid surveyed footprint {}", self.id).into());
        }
        let (s, c) = self.yaw.to_radians().sin_cos();
        let mut ring = vec![];
        for (u, v) in [
            (-a + d, -b),
            (a - d, -b),
            (a, -b + d),
            (a, b - d),
            (a - d, b),
            (-a + d, b),
            (-a, b - d),
            (-a, -b + d),
        ] {
            ring.push([x + c * u - s * v, z + s * u + c * v]);
        }
        ring.dedup();
        if ring.first() == ring.last() {
            ring.pop();
        }
        Ok(Building {
            osm: self.id,
            ring,
            kind: self.kind.clone(),
            floors: Some(self.floors),
            height: Some(self.height),
            recipe: self.recipe.clone(),
        })
    }
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Rule {
    #[serde(default)]
    kinds: Vec<String>,
    #[serde(rename = "use")]
    usage: ParcelUse,
    levels: [u16; 2],
    #[serde(default)]
    recipe: Option<String>,
}
#[derive(Deserialize)]
struct Plan {
    roads: Vec<Road>,
    #[serde(default)]
    roundabouts: Vec<Circle>,
    buildings: Vec<Building>,
    #[serde(default)]
    spaces: Vec<Space>,
    attribution: Option<String>,
    origin: Option<[f64; 2]>,
}
#[derive(Deserialize, Serialize)]
struct Circle {
    node: u64,
    centre: [f32; 2],
    radius: f32,
    osm: Option<u64>,
}
#[derive(Deserialize)]
struct Road {
    a: u64,
    b: u64,
    class: urban::ModernRoadClass,
    #[serde(default)]
    bridge: bool,
    line: Vec<[f32; 2]>,
    #[serde(default)]
    osm: Vec<u64>,
    #[serde(default)]
    name: String,
    oneway: Option<String>,
    lanes: Option<String>,
}

fn road_sections(cfg: &Config, plan: &mut Plan) -> Result<Vec<Option<urban::RoadCrossSection>>> {
    let mut matches = vec![0; cfg.street_rules.len()];
    let mut sections = Vec::with_capacity(plan.roads.len());
    for road in &mut plan.roads {
        let one = road.oneway.as_deref() == Some("yes");
        let mut s = urban::cross_section(road.class);
        let rule = cfg.street_rules.iter().enumerate().find(|(_, rule)| {
            (!rule.ids.is_empty() || rule.name.is_some())
                && rule.ids.iter().all(|id| road.osm.contains(id))
                && rule
                    .name
                    .as_ref()
                    .is_none_or(|name| !name.is_empty() && *name == road.name)
        });
        let lanes = road
            .lanes
            .as_ref()
            .and_then(|v| v.parse::<u8>().ok())
            .filter(|n| (1..=6).contains(n));
        if let Some((index, rule)) = rule {
            matches[index] += 1;
            let input = &rule.section;
            s.motor_lanes_per_direction = input.lanes;
            s.motor_lane_width = input.lane_width;
            s.median_metres = input.median;
            s.sidewalk_metres = input.sidewalk;
            s.bike_lane_width = input.bike;
            s.inner_shoulder = input.inner;
            s.shoulder_width = input.shoulder;
            if let Some(line) = &rule.line {
                if road.line.len() < 2 {
                    return Err("missing endpoints for surveyed road".into());
                }
                let mut interior = line.clone();
                if road.a > road.b {
                    interior.reverse();
                }
                road.line.splice(1..road.line.len() - 1, interior);
            }
        } else if one {
            s.motor_lanes_per_direction = lanes.unwrap_or(s.motor_lanes_per_direction);
            s.median_metres = 0.;
            s.bike_lane_width = 0.;
            s.inner_shoulder = 0.;
            s.shoulder_width = 0.45;
        } else if let Some(count) = lanes.filter(|_| road.oneway.as_deref() == Some("paired")) {
            s.motor_lanes_per_direction = count;
        } else {
            sections.push(None);
            continue;
        }
        s.single_carriageway = one;
        s.width_metres = s.derived_width();
        if !(1..=6).contains(&s.motor_lanes_per_direction)
            || !(2.5..=4.25).contains(&s.motor_lane_width)
            || !(0.0..=28.).contains(&s.median_metres)
            || !(0.0..=14.).contains(&s.sidewalk_metres)
            || [s.inner_shoulder, s.bike_lane_width, s.shoulder_width]
                .iter()
                .any(|v| !(0.0..=6.).contains(v))
            || one && (s.median_metres + s.inner_shoulder + s.bike_lane_width > 0.)
        {
            return Err(format!("invalid section for ways {:?}", road.osm).into());
        }
        sections.push(Some(s));
    }
    for (index, &n) in matches.iter().enumerate() {
        if n == 0 || n > 1 && cfg.street_rules[index].line.is_some() {
            return Err(format!("street rule {index} selected {n} roads").into());
        }
    }
    Ok(sections)
}
#[derive(Deserialize)]
struct Building {
    #[serde(alias = "id")]
    osm: u64,
    ring: Vec<[f32; 2]>,
    kind: String,
    floors: Option<u16>,
    height: Option<f32>,
    recipe: Option<String>,
}
#[derive(Deserialize)]
struct Space {
    ring: Vec<[f32; 2]>,
}

pub fn is_config(data: &[u8]) -> bool {
    #[derive(Deserialize)]
    struct Header {
        map: String,
    }
    serde_json::from_slice::<Header>(data).is_ok_and(|h| !h.map.is_empty())
}
fn point([x, z]: [f32; 2]) -> Point {
    Point {
        x_km: x / 1000.,
        y_km: z / 1000.,
    }
}

struct Polygon {
    ring: Vec<Vec2>,
    min: Vec2,
    max: Vec2,
}
impl Polygon {
    fn new(points: &[[f32; 2]]) -> Result<Self> {
        let mut ring: Vec<_> = points.iter().map(|&[x, z]| Vec2::new(x, z)).collect();
        ring.dedup();
        if ring.len() > 1 && ring.first() == ring.last() {
            ring.pop();
        }
        if ring.len() < 3
            || signed_area(&ring).abs() < 0.1
            || ring
                .iter()
                .any(|p| p.x.abs() > 100000. || p.y.abs() > 100000.)
        {
            return Err("invalid metric polygon".into());
        }
        let (mut min, mut max) = (ring[0], ring[0]);
        for p in &ring {
            min.x = min.x.min(p.x);
            min.y = min.y.min(p.y);
            max.x = max.x.max(p.x);
            max.y = max.y.max(p.y);
        }
        Ok(Self { ring, min, max })
    }
    fn edges(&self) -> impl Iterator<Item = (Vec2, Vec2)> + '_ {
        self.ring
            .iter()
            .copied()
            .zip(self.ring.iter().copied().cycle().skip(1))
    }
    fn conflicts(&self, other: &Self) -> bool {
        const GAP: f32 = 2.;
        if self.max.x + GAP < other.min.x
            || other.max.x + GAP < self.min.x
            || self.max.y + GAP < other.min.y
            || other.max.y + GAP < self.min.y
        {
            return false;
        }
        point_in_ring(self.ring[0], &other.ring)
            || point_in_ring(other.ring[0], &self.ring)
            || self.edges().any(|(a, b)| {
                other
                    .edges()
                    .any(|(c, d)| edit::clearance(a, b, c, d) < GAP)
            })
    }
}

fn streets(plan: &Plan) -> Result<urban::ExternalStreets> {
    let mut nodes = BTreeMap::new();
    let mut roads = Vec::new();
    for r in &plan.roads {
        if r.line.len() < 2
            || r.a == r.b
            || r.line.iter().flatten().any(|x| x.abs() > 100000.)
            || r.line.windows(2).any(|w| w[0] == w[1])
        {
            return Err(format!("invalid road {} to {}", r.a, r.b).into());
        }
        for (id, p) in [(r.a, r.line[0]), (r.b, *r.line.last().unwrap())] {
            if nodes.insert(id, p).is_some_and(|old| old != p) {
                return Err(format!("inconsistent junction {id}").into());
            }
        }
        roads.push(ExternalRoad {
            from: r.a,
            to: r.b,
            class: r.class,
            bridge: r.bridge,
            given: true,
            centreline: r.line.iter().copied().map(point).collect(),
        });
    }
    Ok(urban::ExternalStreets {
        nodes: nodes
            .into_iter()
            .map(|(id, p)| ExternalNode {
                id,
                point: point(p),
            })
            .collect(),
        roads,
        river: vec![],
        tributaries: vec![],
    })
}
fn build(cfg: &Config, plan: &mut Plan) -> Result<(ModernCity, Value)> {
    cfg.view.validate()?;
    cfg.traffic.validate()?;
    if !(0.2..=30.).contains(&cfg.radius_km) || !(0.0..=1.).contains(&cfg.density) {
        return Err("invalid radius or density".into());
    }
    for rule in &cfg.rules {
        let [lo, hi] = rule.levels;
        if lo == 0
            || hi > 80
            || hi < lo
            || rule
                .recipe
                .as_ref()
                .is_some_and(|k| !cfg.recipes.contains_key(k))
        {
            return Err("invalid levels or unknown recipe".into());
        }
    }
    let radius = cfg.radius_km;
    let spec = urban::ModernChinaSpec {
        radius_km: radius,
        seed: cfg.seed,
        density: cfg.density,
        river_width_metres: 0.,
        ..Default::default()
    };
    let fields = urban::ExternalFields {
        urbanness: Box::new(move |p| (1.18 - p.x_km.hypot(p.y_km) / radius).clamp(0., 1.)),
        intensity: Box::new(move |p| (0.40 - 0.45 * p.x_km.hypot(p.y_km) / radius).max(0.)),
    };
    let sections = road_sections(cfg, plan)?;
    let mut city = urban::modern::from_survey(spec, streets(plan)?, fields, &sections);
    for circle in &plan.roundabouts {
        let incident: Vec<_> = plan
            .roads
            .iter()
            .enumerate()
            .filter(|(_, r)| r.a == circle.node || r.b == circle.node)
            .collect();
        if !(3..=5).contains(&incident.len()) || !(15.0..=65.0).contains(&circle.radius) {
            return Err(format!("invalid roundabout {}", circle.node).into());
        }
        let (i, edge) = incident[0];
        let road = &city.sd_roads[i];
        let id = if edge.a == circle.node {
            road.from
        } else {
            road.to
        };
        let n = &mut city.nodes[id as usize];
        let [x, z] = city.frame.to_local(n.point);
        if (x - circle.centre[0]).hypot(z - circle.centre[1]) > 0.05
            || n.roundabout_radius_m.is_some()
        {
            return Err(format!("inconsistent or duplicate roundabout {}", circle.node).into());
        }
        n.role = urban::modern::roundabout::ROUNDABOUT_ROLE.into();
        n.roundabout_radius_m = Some(circle.radius);
    }
    city.climate = cfg.climate;
    city.street_mix = city_scene::trees::street_mix(&cfg.climate);
    let mut reserved = plan
        .spaces
        .iter()
        .map(|s| Polygon::new(&s.ring))
        .collect::<Result<Vec<_>>>()?;
    let mut records = vec![];
    for space in &cfg.open_spaces {
        reserved.push(Polygon::new(space)?);
    }
    for circle in &plan.roundabouts {
        let [x, z] = circle.centre;
        let ring: Vec<_> = (0..40)
            .map(|i| {
                let (s, c) = (std::f32::consts::TAU * i as f32 / 40.).sin_cos();
                [x + c * (circle.radius + 11.), z + s * (circle.radius + 11.)]
            })
            .collect();
        reserved.push(Polygon::new(&ring)?);
    }
    let mut mapped = vec![];
    let mut sources = HashSet::new();
    let visual = cfg
        .landmarks
        .iter()
        .map(Landmark::footprint)
        .collect::<Result<Vec<_>>>()?;
    for input in plan.buildings.iter().chain(&visual) {
        let key = input.osm;
        if !sources.insert(key) {
            return Err(format!("duplicate source building {key}").into());
        }
        let poly = Polygon::new(&input.ring).map_err(|e| format!("building {key}: {e}"))?;
        let (index, rule) = cfg
            .rules
            .iter()
            .enumerate()
            .find(|(_, r)| r.kinds.is_empty() || r.kinds.contains(&input.kind))
            .ok_or_else(|| format!("missing rule for {}", input.kind))?;
        let [lo, hi] = rule.levels;
        // Related buildings in the same neighbourhood share a height band.
        let c = (poly.min + poly.max) * 0.5;
        let roll = urban::hash_u32(
            cfg.seed,
            (c.x / 165.).floor() as i32,
            (c.y / 165.).floor() as i32,
        );
        let recipe = input.recipe.as_ref().or(rule.recipe.as_ref());
        let mut design = recipe
            .map(|k| {
                cfg.recipes
                    .get(k)
                    .cloned()
                    .ok_or_else(|| format!("unknown recipe {k}"))
            })
            .transpose()?;
        let storey = design.as_ref().map_or(3.05, |r| r.storey_metres);
        let floors = input.floors.unwrap_or_else(|| {
            input.height.map_or_else(
                || (lo + (roll * (hi + 1 - lo) as f32) as u16).min(hi),
                |h| (h / storey).round().max(1.) as u16,
            )
        });
        if !(1..=100).contains(&floors) || input.height.is_some_and(|h| !(2.5..=600.).contains(&h))
        {
            return Err(format!("invalid height or levels for {key}").into());
        }
        let height = input.height.unwrap_or(storey * floors as f32);
        if let Some(r) = design.as_mut() {
            r.storey_metres = height / floors as f32;
        }
        let footprint: Vec<_> = poly.ring.iter().map(|v| point([v.x, v.y])).collect();
        let id = 1_000_000 + mapped.len() as u32;
        let mut b = ModernBuilding {
            id,
            parcel_id: id,
            footprint,
            height_metres: height,
            floors,
            use_type: rule.usage,
            roof: urban::RoofStyle::Flat,
            facade: urban::BuildingFacade::PlasterResidential,
            podium_height_metres: 0.,
            window_bays: ((poly.max.x - poly.min.x) / 3.3).round().max(1.) as u16,
            balcony_bays: 0,
            entrance_count: 1,
            recipe: None,
        };
        if let Some(r) = design {
            b.configure(r).map_err(|e| format!("building {key}: {e}"))?;
        }
        mapped.push(b);
        let estimate = cfg.landmarks.iter().find(|b| b.id == key);
        records.push(json!({"id":id,"sourceId":key,"rule":index,"recipe":recipe,
            "source":estimate.map_or("map",|b|b.source.as_str()),"estimated":estimate.is_some(),
            "sourceFloors":input.floors,"sourceHeight":input.height}));
        reserved.push(poly);
    }
    let conflicts = |ring: &[Point]| {
        let pts: Vec<_> = ring
            .iter()
            .map(|p| [p.x_km * 1000., p.y_km * 1000.])
            .collect();
        Polygon::new(&pts).map_or(true, |p| reserved.iter().any(|q| q.conflicts(&p)))
    };
    city.buildings
        .retain(|b| cfg.fill_missing && !conflicts(&b.footprint));
    city.compounds
        .retain(|c| cfg.fill_missing && !conflicts(&c.boundary));
    city.fields
        .retain(|f| cfg.fill_missing && !conflicts(&f.ring));
    for list in [&mut city.trees, &mut city.shelterbelts] {
        list.retain(|t| {
            let p = Vec2::new(t.point.x_km * 1000., t.point.y_km * 1000.);
            !reserved.iter().any(|q| {
                p.x >= q.min.x
                    && p.x <= q.max.x
                    && p.y >= q.min.y
                    && p.y <= q.max.y
                    && point_in_ring(p, &q.ring)
            })
        })
    }
    let infill = city.buildings.len();
    for b in mapped {
        city.parcels.push(urban::Parcel {
            id: b.parcel_id,
            block_id: u32::MAX,
            ring: b.footprint.clone(),
            use_type: b.use_type,
            compound: false,
            gate_edge: 0,
        });
        city.buildings.push(b);
    }
    let roads: Vec<_> = plan
        .roads
        .iter()
        .enumerate()
        .map(|(id, r)| json!({"id":id,"sourceIds":r.osm,"name":r.name,"section":sections[id]}))
        .collect();
    Ok((
        city,
        json!({"origin":plan.origin,"attribution":plan.attribution,"buildings":records,"infill":infill,"roads":roads,"roundabouts":plan.roundabouts}),
    ))
}
pub fn generate(path: Option<&Path>, dir: &Path) -> Result<Value> {
    let (mut cfg, data) = if let Some(path) = path {
        let cfg: Config = serde_json::from_slice(&fs::read(path)?)?;
        let data = fs::read(path.with_file_name(&cfg.map))?;
        (cfg, data)
    } else {
        (
            serde_json::from_str(include_str!("../kuitun.json"))?,
            include_bytes!("../maps/kuitun.json").to_vec(),
        )
    };
    let mut plan: Plan = serde_json::from_slice(&data)?;
    let survey = cfg.tree_survey.take().map(|s| s.load(path)).transpose()?;
    let (mut city, mut sources) = build(&cfg, &mut plan)?;
    if let Some(survey) = survey {
        let frame = city.frame;
        for list in [&mut city.trees, &mut city.shelterbelts] {
            list.retain(|tree| !survey.covers(frame.to_local(tree.point)));
        }
        sources["treeSurvey"] = serde_json::to_value(&survey)?;
        cfg.tree_survey = Some(SurveyInput::Inline(survey.clone()));
        city.tree_survey = survey;
    }
    fs::create_dir(dir)?;
    cfg.map = "map.json".into();
    fs::write(dir.join("map.json"), data)?;
    fs::write(dir.join("config.json"), serde_json::to_vec_pretty(&cfg)?)?;
    fs::write(dir.join("view.json"), serde_json::to_vec_pretty(&cfg.view)?)?;
    fs::write(dir.join("provenance.json"), serde_json::to_vec(&sources)?)?;
    fs::write(dir.join("city.json"), serde_json::to_vec(&city)?)?;
    Ok(
        json!({"ok":true,"world":dir,"roads":city.hd_roads.len(),"mapped":plan.buildings.len(),"estimates":cfg.landmarks.len(),"surveyTrees":city.tree_survey.trees.len(),"infill":sources["infill"],"attribution":plan.attribution}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_kuitun_builds_the_authored_landmarks() -> Result<()> {
        let cfg: Config = serde_json::from_str(include_str!("../kuitun.json"))?;
        let mut plan: Plan = serde_json::from_slice(include_bytes!("../maps/kuitun.json"))?;
        let (city, _) = build(&cfg, &mut plan)?;
        for text in ["融昌 大厦", "新疆友好集团奎屯友好时尚购物中心"] {
            let b = city
                .buildings
                .iter()
                .find(|b| b.recipe.as_ref().is_some_and(|r| r.lettering == text))
                .expect("missing configured building");
            let recipe = b.recipe.as_ref().unwrap();
            assert!(recipe.valid(b.footprint.len()));
            assert!(
                text.chars()
                    .filter(|c| !c.is_whitespace())
                    .all(|ch| city_scene::facades::cn_signs::letter_uv(ch).is_some())
            );
            if recipe.retail {
                assert_eq!(recipe.poster_count, Some(4));
            }
        }
        Ok(())
    }

    fn bundled_survey() -> urban::TreeSurvey {
        let cfg: Config = serde_json::from_str(include_str!("../kuitun.json")).unwrap();
        cfg.tree_survey.unwrap().load(None).unwrap()
    }

    #[test]
    fn survey_snapshot_preserves_video_evidence_on_reload() -> Result<()> {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("kuitun.json");
        let mut cfg: Config = serde_json::from_slice(&fs::read(&path)?)?;
        let survey = cfg.tree_survey.take().unwrap().load(Some(&path))?;
        assert_eq!(survey, bundled_survey());
        assert_eq!(survey.trees.len(), 32);
        assert!(survey.trees.iter().all(|tree| {
            tree.source == urban::TreeSource::VideoEstimate
                && !tree.species_confirmed
                && tree.position_uncertainty_m.is_some()
                && !tree.evidence.is_empty()
        }));
        cfg.tree_survey = Some(SurveyInput::Inline(survey.clone()));
        let saved = serde_json::to_vec(&cfg)?;
        let reopened: Config = serde_json::from_slice(&saved)?;
        assert_eq!(reopened.tree_survey.unwrap().load(None)?, survey);
        Ok(())
    }

    #[test]
    fn survey_rejects_missing_evidence_duplicate_roots_and_unknown_species() {
        let mut survey = bundled_survey();
        survey.trees[0].evidence.clear();
        assert!(survey.validate().is_err());
        let mut survey = bundled_survey();
        survey.trees[0].position = survey.trees[1].position;
        assert!(survey.validate().is_err());
        let mut survey = bundled_survey();
        survey.trees[0].species = "unknown".into();
        assert!(SurveyInput::Inline(survey).load(None).is_err());
    }

    #[test]
    fn survey_replaces_only_covered_trees_and_respects_clearings() {
        let mut survey = bundled_survey();
        let frame = urban::CityFrameInfo {
            origin: point([0., 0.]),
            rotation_radians: 0.,
        };
        let belts = [[0., 50.], [105., 50.]].map(|p| urban::TreeInstance {
            id: 0,
            point: point(p),
            species: urban::TreeSpecies::Willow,
            variant: 0,
            height_metres: 8.,
            crown_radius_metres: 2.,
            trunk_radius_metres: 0.1,
        });
        let prototypes = city_scene::trees::prototype_set();
        let plant = |survey: &urban::TreeSurvey| {
            let mut builder = city_scene::MeshBuilder::new();
            city_scene::trees::plant_with_survey(
                &Default::default(),
                &[],
                &[],
                &[],
                &belts,
                None,
                0.,
                frame,
                &prototypes,
                &mut builder,
                17,
                urban::CityStyle::WesternMixed,
                &Default::default(),
                survey,
            );
            builder
                .build()
                .instances
                .into_iter()
                .flat_map(|group| group.instances)
                .collect::<Vec<_>>()
        };
        let planted = plant(&survey);
        assert_eq!(planted.len(), survey.trees.len() + 1);
        for tree in &survey.trees {
            assert!(
                planted
                    .iter()
                    .any(|i| [i.x, i.z] == tree.position && i.scale_y == tree.height_m)
            );
        }
        survey.trees.clear();
        let remaining = plant(&survey);
        assert_eq!(remaining.len(), 1);
        assert_eq!(remaining[0].x, 105.);
    }
}
