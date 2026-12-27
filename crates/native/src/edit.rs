//! Project edits shared by the inspector and the headless patch command.
use super::*;
use city_scene::math::{Vec2, point_in_ring, point_segment_distance};
use urban::{ModernRoadClass as Class, Point};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type", rename_all = "camelCase", deny_unknown_fields)]
pub enum Edit {
    Building {
        id: u32,
        floors: u16,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        recipe: Option<urban::BuildingRecipe>,
    },
    Road {
        id: u32,
        class: Class,
    },
}

pub fn local(city: &ModernCity, p: Point) -> Vec2 {
    let [x, z] = city.frame.to_local(p);
    Vec2::new(x, z)
}

pub(crate) fn clearance(a: Vec2, b: Vec2, c: Vec2, d: Vec2) -> f32 {
    let ab = b - a;
    let cd = d - c;
    if ab.cross(c - a) * ab.cross(d - a) < 0. && cd.cross(a - c) * cd.cross(b - c) < 0. {
        return 0.;
    }
    point_segment_distance(a, c, d)
        .min(point_segment_distance(b, c, d))
        .min(point_segment_distance(c, a, b))
        .min(point_segment_distance(d, a, b))
}

fn check_widening(city: &ModernCity, road: &urban::HdRoad, width: f32) -> Result<()> {
    if width <= road.width_metres {
        return Ok(());
    }
    let line: Vec<_> = road.centreline.iter().map(|p| local(city, *p)).collect();
    for b in &city.buildings {
        let ring: Vec<_> = b.footprint.iter().map(|p| local(city, *p)).collect();
        for s in line.windows(2) {
            if point_in_ring(s[0], &ring)
                || (0..ring.len()).any(|i| {
                    clearance(s[0], s[1], ring[i], ring[(i + 1) % ring.len()]) < width * 0.5
                })
            {
                return Err(format!("拓宽后与建筑 #{} 重叠", b.id).into());
            }
        }
    }
    Ok(())
}

impl Edit {
    pub fn apply(self, city: &mut ModernCity) -> Result<()> {
        match self {
            Self::Building { id, floors, recipe } => {
                let b = city
                    .buildings
                    .iter_mut()
                    .find(|b| b.id == id)
                    .ok_or("找不到建筑")?;
                if !(1..=80).contains(&floors) || b.floors == 0 {
                    return Err("层数范围为 1 到 80".into());
                }
                if let Some(r) = recipe.or_else(|| b.recipe.clone()) {
                    let mut changed = b.clone();
                    changed.floors = floors;
                    changed.configure(r)?;
                    *b = changed;
                    return Ok(());
                }
                let height = b.height_metres / b.floors as f32 * floors as f32;
                if !height.is_finite() || height <= b.podium_height_metres {
                    return Err("楼高必须超过裙房".into());
                }
                b.height_metres = height;
                b.floors = floors;
            }
            Self::Road { id, class } => {
                let i = city
                    .hd_roads
                    .iter()
                    .position(|r| r.id == id)
                    .ok_or("找不到道路")?;
                let r = &city.hd_roads[i];
                if r.oneway
                    || r.bridge
                    || r.layer != 0
                    || [class, r.class].contains(&Class::Expressway)
                {
                    return Err("仅支持普通地面双向道路".into());
                }
                if city.hd_roads.iter().any(|other| {
                    other
                        .connectors
                        .iter()
                        .any(|c| c.from_road == id || c.to_road == id)
                        || other.id != id && other.sd_road == r.sd_road
                }) {
                    return Err("此路段有自定义连接或共享路段".into());
                }
                let section = urban::cross_section(class);
                check_widening(city, r, section.width_metres)?;
                let sd = city
                    .sd_roads
                    .iter_mut()
                    .find(|s| s.id == r.sd_road)
                    .ok_or("道路拓扑不完整")?;
                let rules =
                    urban::TrafficRules::for_jurisdiction(match city.jurisdiction.as_str() {
                        "ChinaMainland" | "chinaMainland" => urban::JurisdictionId::ChinaMainland,
                        name => name.parse()?,
                    });
                sd.class = class;
                let r = &mut city.hd_roads[i];
                r.class = class;
                r.survey = None;
                r.width_metres = section.width_metres;
                r.median_metres = section.median_metres;
                r.lanes = urban::modern::lanes_for_modern_road(id, class, &rules);
            }
        }
        Ok(())
    }
}

pub fn save(
    city: &ModernCity,
    source: &Path,
    view: &View,
    dir: &Path,
    edits: &[Edit],
) -> Result<()> {
    view.validate()?;
    fs::create_dir(dir)?;
    for name in [
        "height.f32",
        "terrain.png",
        "config.json",
        "map.json",
        "provenance.json",
    ] {
        let p = source.with_file_name(name);
        if p.is_file() {
            fs::copy(p, dir.join(name))?;
        }
    }
    fs::write(dir.join("view.json"), serde_json::to_vec_pretty(view)?)?;
    fs::write(dir.join("edits.json"), serde_json::to_vec_pretty(edits)?)?;
    fs::write(dir.join("city.json"), serde_json::to_vec(city)?)?;
    Ok(())
}

pub fn run(source: &Path, patch: &Path, dir: &Path) -> Result<Value> {
    let mut city: ModernCity = serde_json::from_slice(&fs::read(source)?)?;
    let view: View = serde_json::from_slice(&fs::read(source.with_file_name("view.json"))?)?;
    let edits: Vec<Edit> = serde_json::from_slice(&fs::read(patch)?)?;
    for edit in &edits {
        edit.clone().apply(&mut city)?;
    }
    save(&city, source, &view, dir, &edits)?;
    Ok(json!({"ok":true,"world":dir,"changes":edits.len()}))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn road_edit_updates_both_graphs_and_guards_footprints() {
        let mut city = urban::generate_modern_chinese_city(urban::ModernChinaSpec::default());
        let r = city
            .hd_roads
            .iter()
            .find(|r| !r.bridge && r.class == Class::Collector && r.layer == 0)
            .unwrap();
        let (id, sd, p) = (r.id, r.sd_road, r.centreline[0]);
        Edit::Road {
            id,
            class: Class::Local,
        }
        .apply(&mut city)
        .unwrap();
        let road = city.hd_roads.iter().find(|r| r.id == id).unwrap();
        assert_eq!(road.class, Class::Local);
        assert_eq!(road.width_metres, road.cross_section().width_metres);
        assert_eq!(
            road.lanes
                .iter()
                .filter(|l| l.use_type != urban::LaneUse::Bike)
                .count(),
            2
        );
        assert_eq!(
            city.sd_roads.iter().find(|r| r.id == sd).unwrap().class,
            Class::Local
        );
        city.buildings[0].footprint[0] = p;
        assert!(
            Edit::Road {
                id,
                class: Class::Arterial
            }
            .apply(&mut city)
            .is_err()
        );
        assert_eq!(
            city.hd_roads.iter().find(|r| r.id == id).unwrap().class,
            Class::Local
        );
        let id = city.buildings[0].id;
        assert!(
            Edit::Building {
                id,
                floors: 0,
                recipe: None
            }
            .apply(&mut city)
            .is_err()
        );
        Edit::Building {
            id,
            floors: 12,
            recipe: None,
        }
        .apply(&mut city)
        .unwrap();
        assert_eq!(city.buildings[0].floors, 12);
    }
}
