//! Resolve uncertain crown observations against the same kerbs as the street
//! mesh. Only the instance moves. The input survey and evidence stay intact.
use crate::audit::geom::{Grid, bounds, distance_to_ring};
use crate::math::{Vec2, point_in_ring};
use crate::network::Network;
use crate::street::Carriageway;
use urban::{CityFrameInfo, ModernBuilding, SurveyTree, TreeFeature, TreeSource, TreeSurvey};

#[derive(Debug, Clone, Default, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SurveyPlacementStats {
    pub original: usize,
    pub unchanged: usize,
    pub corrected: usize,
    pub no_valid_root: usize,
    pub fixed_conflicts: usize,
    pub missing_prototype: usize,
    pub over_budget: usize,
    /// Observation ID, original and rendered [x,z] in metres.
    pub corrections: Vec<(String, [f32; 2], [f32; 2])>,
    /// ID and reason. The complete observation remains in the survey.
    pub skipped_ids: Vec<(String, &'static str)>,
}

impl SurveyPlacementStats {
    pub(super) fn skip(&mut self, tree: &SurveyTree, reason: &'static str) {
        self.skipped_ids.push((tree.id.clone(), reason));
    }
}

struct Obstacle {
    ring: Vec<Vec2>,
    island: Option<(Vec2, f32)>,
}

fn outside(p: Vec2, ring: &[Vec2]) -> f32 {
    let d = distance_to_ring(p, ring);
    if point_in_ring(p, ring) { -d } else { d }
}

impl Obstacle {
    fn clearance(&self, p: Vec2) -> f32 {
        let d = outside(p, &self.ring);
        match self.island {
            Some((centre, radius)) => d.max(radius - p.distance(centre)),
            None => d,
        }
    }
}

pub(super) struct Sites {
    obstacles: Vec<Obstacle>,
    grid: Grid,
}

impl Sites {
    pub(super) fn new(
        network: &Network,
        buildings: &[ModernBuilding],
        frame: CityFrameInfo,
    ) -> Self {
        let mut sites = Self {
            obstacles: vec![],
            grid: Grid::new(32.),
        };
        let mut add = |ring: Vec<Vec2>, island| {
            if ring.len() < 3 {
                return;
            }
            let (lo, hi) = bounds(&ring);
            sites.grid.insert(sites.obstacles.len() as u32, lo, hi);
            sites.obstacles.push(Obstacle { ring, island });
        };
        for b in buildings {
            add(crate::buildings::ring_of(&b.footprint, frame), None);
        }
        for j in &network.junctions {
            add(j.ring.clone(), j.roundabout.then_some((j.centre, j.island)));
        }
        for road in &network.roads {
            let surface = Carriageway::for_road(road, &network.spec);
            let len = surface.length;
            // The actual offsets include approach widening and the mitres
            // around bends. Close the median again at each crossing nose.
            let mut band = |a: f32, b: f32, left: f32, right: f32| {
                if b <= a {
                    return;
                }
                let stations = surface.stations(a, b, crate::math::MAX_RESAMPLE_METRES);
                let at = |s, offset| {
                    let v = surface.point(s, offset, 0.);
                    Vec2::new(v.x, v.z)
                };
                let mut ring: Vec<_> = stations.iter().map(|&s| at(s, left)).collect();
                ring.extend(stations.iter().rev().map(|&s| at(s, right)));
                add(ring, None);
            };
            let half = surface.half;
            let planted = road.section.median_metres * 0.5 - 0.12;
            let nose = network.spec.crosswalk_centre(road.class)
                + network.spec.crosswalk_depth(road.class) * 0.5
                + 0.4;
            let from = if road.crossing_start || road.walk_start {
                nose
            } else {
                0.
            };
            let to = len
                - if road.crossing_end || road.walk_end {
                    nose
                } else {
                    0.
                };
            if road.layer == 0 && road.section.has_median() && planted > 0. && to - from >= 1. {
                band(0., from, -half, half);
                band(from, to, -half, -planted);
                band(from, to, planted, half);
                band(to, len, -half, half);
            } else {
                band(0., len, -half, half);
            }
        }
        sites
    }

    pub(super) fn clear(&self, p: Vec2, margin: f32) -> bool {
        let pad = Vec2::new(margin, margin);
        self.grid.query(p - pad, p + pad).into_iter()
            .all(|i| self.obstacles[i as usize].clearance(p) >= margin)
    }

    pub(super) fn resolve(
        &self,
        tree: &SurveyTree,
        trunk: f32,
        survey: &TreeSurvey,
        stats: &mut SurveyPlacementStats,
    ) -> Option<Vec2> {
        let p = Vec2::new(tree.position[0], tree.position[1]);
        let radius = tree.position_uncertainty_m.unwrap_or_default();
        let movable = tree.source == TreeSource::VideoEstimate
            && radius > 0.
            && radius.is_finite()
            && !tree.evidence.is_empty()
            && tree
                .evidence
                .iter()
                .all(|e| e.feature == TreeFeature::Crown);
        // A survey records an existing trunk, possibly in a continuous bed.
        // Prefer space for a standard 1.25 m pit, allowing a narrower site
        // when the full physical trunk still fits outside the traffic area.
        let margin = trunk.max(0.625);
        let reach = margin + if movable { radius } else { 0. };
        let delta = Vec2::new(reach, reach);
        let nearby: Vec<_> = if reach < 500. {
            self.grid
                .query(p - delta, p + delta)
                .into_iter()
                .map(|i| &self.obstacles[i as usize])
                .collect()
        } else {
            self.obstacles.iter().collect()
        };
        let clearance = |q| {
            nearby
                .iter()
                .map(|o| o.clearance(q))
                .fold(f32::INFINITY, f32::min)
        };
        if clearance(p) >= trunk {
            stats.unchanged += 1;
            return Some(p);
        }
        if !movable {
            stats.fixed_conflicts += 1;
            stats.skip(tree, "fixedConflict");
            return None;
        }
        // A correction must remain in one of this observation's own survey areas.
        let areas: Vec<_> = survey
            .areas
            .iter()
            .filter(|a| a.contains(tree.position))
            .map(|a| {
                a.polygon
                    .iter()
                    .map(|&[x, z]| Vec2::new(x, z))
                    .collect::<Vec<_>>()
            })
            .collect();
        let free = |q: Vec2, space: f32| {
            let inside = areas
                .iter()
                .map(|area| -outside(q, area))
                .fold(f32::NEG_INFINITY, f32::max);
            (clearance(q) - space).min(inside)
        };
        let limit = areas
            .iter()
            .flatten()
            .map(|v| v.distance(p))
            .fold(0., f32::max)
            .min(radius);
        let fit = |space| nearest(p, limit, |q| free(q, space));
        if let Some(q) = fit(margin).or_else(|| fit(trunk)) {
            stats.corrected += 1;
            stats
                .corrections
                .push((tree.id.clone(), tree.position, [q.x, q.y]));
            Some(q)
        } else {
            stats.no_valid_root += 1;
            stats.skip(tree, "noValidRoot");
            None
        }
    }
}

/// Search nearest first. Signed distance changes by at most the distance
/// travelled, so a square farther inside pavement than its half diagonal
/// cannot contain a valid root. Only subdivide ambiguous cells to 1 cm.
fn nearest(p: Vec2, radius: f32, free: impl Fn(Vec2) -> f32) -> Option<Vec2> {
    let mut best = None;
    let mut limit = radius;
    let mut stack = vec![(p, radius)];
    while let Some((q, h)) = stack.pop() {
        let distance = p.distance(q);
        let reach = h * std::f32::consts::SQRT_2;
        if distance - reach >= limit {
            continue;
        }
        let gap = free(q);
        if gap < -reach {
            continue;
        }
        if gap >= 0. && distance <= limit {
            best = Some(q);
            limit = distance;
        }
        if h <= 0.005 {
            continue;
        }
        let d = h * 0.5;
        let mut children = [
            Vec2::new(-d, d),
            Vec2::new(d, d),
            Vec2::new(d, -d),
            Vec2::new(-d, -d),
        ]
        .map(|v| q + v);
        children.sort_by(|a, b| b.distance_squared(p).total_cmp(&a.distance_squared(p)));
        stack.extend(children.into_iter().map(|c| (c, d)));
    }
    best
}
