//! Tree inventories are expressed directly in the local metre frame used by
//! the renderer. Each footprint says exactly where the inventory supersedes
//! procedural trees. An empty footprint can therefore also record a clearing.

use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TreeSource {
    VideoEstimate,
    FieldSurvey,
    Lidar,
    Design,
}

/// Zero-based frame and pixel coordinates in the unscaled source. The mark
/// can be on a crown when foreground objects obscure the trunk.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TreeEvidence {
    pub video: String,
    pub frame: u32,
    pub pixel: [u32; 2],
    pub feature: TreeFeature,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TreeFeature {
    TrunkBase,
    Trunk,
    Crown,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SurveyTree {
    pub id: String,
    /// Root in local [x,z] metres.
    pub position: [f32; 2],
    pub height_m: f32,
    pub crown_diameter_m: f32,
    /// Species palette key. A visual proxy unless positively identified.
    pub species: String,
    #[serde(default)]
    pub species_confirmed: bool,
    pub source: TreeSource,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub position_uncertainty_m: Option<f32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub evidence: Vec<TreeEvidence>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TreeSurveyArea {
    pub id: String,
    pub polygon: Vec<[f32; 2]>,
}

impl TreeSurveyArea {
    /// Closed boundary. Shared edges of adjacent areas clear a tree only once.
    pub fn contains(&self, [x, z]: [f32; 2]) -> bool {
        if self.polygon.len() < 3 {
            return false;
        }
        let mut inside = false;
        let [mut ax, mut az] = *self.polygon.last().unwrap();
        for &[bx, bz] in &self.polygon {
            let cross = (bx - ax) * (z - az) - (bz - az) * (x - ax);
            if cross.abs() <= 0.00001 * (bx - ax).hypot(bz - az)
                && x >= ax.min(bx) && x <= ax.max(bx)
                && z >= az.min(bz) && z <= az.max(bz)
            {
                return true;
            }
            if (az > z) != (bz > z) && (cross > 0.) == (bz > az) {
                inside = !inside;
            }
            (ax, az) = (bx, bz);
        }
        inside
    }
}

#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TreeSurvey {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub notes: String,
    /// A partial canopy inventory still allows the street planner to fill
    /// vacant kerb sites. Complete surveys and surveyed clearings opt out.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub fill_street_gaps: bool,
    pub areas: Vec<TreeSurveyArea>,
    pub trees: Vec<SurveyTree>,
}

impl TreeSurvey {
    pub fn is_empty(&self) -> bool {
        !self.fill_street_gaps && self.areas.is_empty() && self.trees.is_empty() && self.notes.is_empty()
    }

    pub fn covers(&self, point: [f32; 2]) -> bool {
        self.areas.iter().any(|area| area.contains(point))
    }

    pub fn validate(&self) -> Result<(), String> {
        let mut ids = HashSet::new();
        for area in &self.areas {
            if area.id.trim().is_empty() || !ids.insert(&area.id) {
                return Err(format!("missing or duplicate tree survey area id '{}'", area.id));
            }
            let p = &area.polygon;
            let twice_area: f64 = p.iter().zip(p.iter().cycle().skip(1))
                .map(|(&[x, z], &[u, v])| x as f64 * v as f64 - z as f64 * u as f64)
                .sum();
            if p.len() < 3 || !twice_area.is_finite() || twice_area.abs() < 0.0001 {
                return Err(format!("invalid tree survey polygon '{}'", area.id));
            }
        }
        ids.clear();
        let mut roots = HashSet::new();
        for tree in &self.trees {
            if tree.id.trim().is_empty() || !ids.insert(&tree.id) {
                return Err(format!("missing or duplicate tree id '{}'", tree.id));
            }
            if !(tree.height_m > 0. && tree.height_m.is_finite()
                && tree.crown_diameter_m > 0. && tree.crown_diameter_m.is_finite())
                || tree.species.trim().is_empty()
                || tree.position_uncertainty_m.is_some_and(|m| m < 0. || !m.is_finite())
            {
                return Err(format!("invalid tree dimensions, species or uncertainty '{}'", tree.id));
            }
            if !tree.position.iter().all(|v| v.is_finite()) || !self.covers(tree.position) {
                return Err(format!("tree '{}' outside survey polygons", tree.id));
            }
            if !roots.insert(tree.position.map(|v| if v == 0. { 0 } else { v.to_bits() })) {
                return Err(format!("duplicate tree position '{}'", tree.id));
            }
            if (tree.source == TreeSource::VideoEstimate && tree.evidence.is_empty())
                || tree.evidence.iter().any(|f| f.video.trim().is_empty())
            {
                return Err(format!("missing video evidence for tree '{}'", tree.id));
            }
        }
        Ok(())
    }

    pub(super) fn retain_window(&mut self, min: [f32; 2], max: [f32; 2]) {
        // Preserve complete polygons, including those crossing the window
        // without a single vertex or an observed trunk inside it.
        self.areas.retain(|area| (0..2).all(|axis| {
            area.polygon.iter().any(|p| p[axis] >= min[axis])
                && area.polygon.iter().any(|p| p[axis] <= max[axis])
        }));
    }
}
