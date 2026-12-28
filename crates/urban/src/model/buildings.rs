use serde::{Deserialize, Serialize};

use super::core::{Point, RoofStyle};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ParcelUse {
    Residential,
    MixedUse,
    Commercial,
    Civic,
    Park,
    /// A detached house with its own garden: the suburban belt around a town.
    Villa,
    /// A farmhouse and its yard, standing alone beside a country road.
    Farmstead,
    /// 城中村: a village the city grew round, rebuilt plot by plot as five- to
    /// eight-storey self-built houses an arm's length apart (握手楼).
    Village,
    /// Factories and warehouses: portal-frame sheds, a yard, an office block at
    /// the gate.
    Industrial,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Parcel {
    pub id: u32,
    pub block_id: u32,
    pub ring: Vec<Point>,
    pub use_type: ParcelUse,
    pub compound: bool,
    /// Index into `ring` of the edge fronting the widest adjacent street —
    /// where a gated compound puts its entrance.
    pub gate_edge: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModernBuilding {
    pub id: u32,
    pub parcel_id: u32,
    pub footprint: Vec<Point>,
    pub height_metres: f32,
    pub floors: u16,
    pub use_type: ParcelUse,
    pub roof: RoofStyle,
    pub facade: BuildingFacade,
    pub podium_height_metres: f32,
    pub window_bays: u16,
    pub balcony_bays: u16,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recipe: Option<BuildingRecipe>,
    pub entrance_count: u8,
}

/// A measured or authored elevation. Dimensions are metres, colours linear RGB.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FacadeSkin {
    Grid,
    Curtain,
    Ribbon,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct BuildingRecipe {
    pub skin: FacadeSkin,
    pub storey_metres: f32,
    pub bay_metres: f32,
    pub cladding: [f32; 3],
    pub tint: [f32; 3],
    pub weather: f32,
    #[serde(default)]
    pub entrance_edge: Option<usize>,
    #[serde(default)]
    pub canopy_metres: f32,
    /// Paved parking depth measured outward from the entrance edge.
    #[serde(default)]
    pub forecourt_metres: f32,
    /// Height above the roof slab, independent of occupied floors.
    #[serde(default)]
    pub screen_metres: f32,
    /// Outward bow of a roof display on the selected frontage. Omitted
    /// for open louvres and freestanding roof letters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display_bow_metres: Option<f32>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub lettering: String,
    #[serde(default)]
    pub retail: bool,
    /// Continue glazed galleries along the long side walls of a mall.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub glazed_returns: bool,
    #[serde(default)]
    pub ribbed_fraction: f32,
    #[serde(default)]
    pub poster_count: Option<u8>,
    #[serde(default)]
    pub pier_fraction: Option<f32>,
    #[serde(default)]
    pub fin_depth: Option<f32>,
}
impl BuildingRecipe {
    pub fn valid(&self, edges: usize) -> bool {
        (2.5..=12.).contains(&self.storey_metres)
            && (1.2..=10.).contains(&self.bay_metres)
            && (0.0..=6.).contains(&self.canopy_metres)
            && (0.0..=100.).contains(&self.forecourt_metres)
            && (self.forecourt_metres == 0. || self.entrance_edge.is_some())
            && (0.0..=15.).contains(&self.screen_metres)
            && self.display_bow_metres.is_none_or(|d| {
                (0.0..=6.).contains(&d) && self.screen_metres >= 1.
                    && self.entrance_edge.is_some() && self.lettering.is_empty()
            })
            && self.lettering.chars().count() <= 48
            && (self.lettering.is_empty() || self.screen_metres >= 1.)
            && (0.0..=1.).contains(&self.ribbed_fraction)
            && self.poster_count.is_none_or(|n| n <= 32)
            && self.pier_fraction.is_none_or(|v| (0.05..=0.7).contains(&v))
            && self.fin_depth.is_none_or(|v| (0.0..=1.2).contains(&v))
            && self.entrance_edge.is_none_or(|e| e < edges)
            && self
                .cladding
                .iter()
                .chain(&self.tint)
                .chain([&self.weather])
                .all(|x| (0.0..=1.).contains(x))
    }
}
impl ModernBuilding {
    pub fn configure(&mut self, recipe: BuildingRecipe) -> Result<(), &'static str> {
        if !recipe.valid(self.footprint.len()) || !(1..=100).contains(&self.floors) {
            return Err("invalid facade dimensions, entrance edge, colours or floors");
        }
        self.facade = match recipe.skin {
            FacadeSkin::Grid => BuildingFacade::StoneCivic,
            FacadeSkin::Curtain => BuildingFacade::CurtainWall,
            FacadeSkin::Ribbon => BuildingFacade::ConcreteGlass,
        };
        self.height_metres = self.floors as f32 * recipe.storey_metres;
        self.podium_height_metres = 0.;
        self.roof = RoofStyle::Flat;
        self.balcony_bays = 0;
        self.entrance_count = 1;
        let mut widest = 0.0_f32;
        for (a, b) in self
            .footprint
            .iter()
            .zip(self.footprint.iter().cycle().skip(1))
        {
            widest = widest.max((a.x_km - b.x_km).hypot(a.y_km - b.y_km) * 1000.);
        }
        self.window_bays = (widest / recipe.bay_metres).round().max(1.) as u16;
        self.recipe = Some(recipe);
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum BuildingFacade {
    CurtainWall,
    ConcreteGlass,
    StoneCivic,
    BrickResidential,
    /// Rendered and painted plaster, with tile bands: the mainland's residential
    /// slab and tower, which is not brick.
    PlasterResidential,
    MetalIndustrial,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Compound {
    pub id: u32,
    pub parcel_id: u32,
    pub boundary: Vec<Point>,
    pub courtyard: Option<Vec<Point>>,
    pub gate_points: Vec<Point>,
    /// Internal drive loops (fire lane), drawn as light ribbons.
    pub paths: Vec<Vec<Point>>,
    pub road_width_metres: f32,
    pub fence_height_metres: f32,
    pub planted_ratio: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TreeSpecies {
    ChinesePlane,
    Ginkgo,
    Cedar,
    Bamboo,
    Willow,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TreeInstance {
    pub id: u32,
    pub point: Point,
    pub species: TreeSpecies,
    /// Which L-System prototype variant of the species this tree instances;
    /// the prototype geometry set is emitted once per generation request.
    pub variant: u16,
    pub height_metres: f32,
    pub crown_radius_metres: f32,
    pub trunk_radius_metres: f32,
}

/// What a field is sown with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CropKind {
    Wheat,
    Rice,
    Rapeseed,
    Corn,
    Vegetables,
    /// Ploughed and bare, or going over to weeds.
    Fallow,
    /// Fruit trees in rows; the trees are planted by the scene.
    Orchard,
}

/// A plot of farmland: one strip of a field system, long and narrow, its crop
/// running along it.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Field {
    pub id: u32,
    pub ring: Vec<Point>,
    pub crop: CropKind,
    /// Direction the rows run, radians in the city's local frame.
    pub row_angle: f32,
    /// Which of the crop's looks (stage of growth, variety) this plot has, 0..3.
    pub variant: u8,
    /// Cut as a terrace along the contour of a slope.
    #[serde(default)]
    pub terraced: bool,
}
