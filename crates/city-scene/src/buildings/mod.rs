//! Buildings, blocks, parcels and Chinese residential compounds.
//!
//! The massing here is deliberately *not* the massing a western city generator
//! produces, because the target is a Chinese one and the two do not look alike
//! even in silhouette.  Four forms carry a Chinese district, and a generator
//! that emits only the first reads as a bar chart:
//!
//! * **板楼** — a long slab block, six to eighteen storeys, one structural bay
//!   deep, with a stair core at one end and the whole south face given over to
//!   balconies.  A share of them is carved into L, U (twin prongs) and H plan
//!   variants, and a share carries a taller stair-tower step at one end,
//!   because a district of pure rectangles is a trading estate.
//! * **塔楼 with 裙房** — a podium of two to five retail storeys, a shaft of
//!   twenty to forty, and a crown that is a *different colour and a different
//!   shape*, set back in two or three steps.  A *residential* tower has no
//!   crown at all: it is a plain prism to a flat roof with one stair/lift core.
//! * **多层** — five to seven storeys of walk-up with a pitched or parapeted
//!   tile roof, which is most of the older city.
//! * **perimeter block** around a compound, behind a wall, with a gate.
//!
//! # The dimension rules (asserted, not eyeballed)
//!
//! Everything the geometry builds is derived from the dimensioned facade
//! designs (`facades::designs`) plus the rule constants in [`rule`] below, and
//! the tests hold both to the Chinese code band: 层高 2.8–3.0 m residential,
//! 开间 3.3/3.6/3.9 m, 窗台 0.9 m, 窗高 1.4–1.5 m, 阳台进深 1.2–1.5 m with
//! 栏杆 1.05 m (≤6 层) rising to 1.10 m (≥7 层, GB 50352's two guard bands),
//! 空调机位 0.6–0.8 m, 飘窗凸出 0.4–0.6 m on the 2000s tile-clad stock.
//!
//! Three things carry the realism on top of that, in order of contribution:
//!
//! 1. **The storey rhythm.**  Every wall is UV'd in metres against a tile that
//!    covers four real storeys, and the tile's `V` origin is the *base of the
//!    shaft*, not the world origin.  That is the whole difference between a
//!    window grid aligned to the building and a window grid that happens to
//!    line up on one wall of one building.
//! 2. **The ground floor.**  Street-level credibility is a continuous retail
//!    band — stall riser, piers, fascia, roller shutters, projecting sign
//!    boxes, awnings — not a row of doors.
//! 3. **The roofscape.**  Parapets and copings, water tanks on legs, stair head
//!    houses, lift overruns, antenna masts, satellite dishes, clothes poles and
//!    the occasional PV array.  A city of boxes with blank lids reads as a
//!    blockout no matter how good the walls are.

pub(crate) mod cn_commercial;
mod cn_crowns;
mod cn_kit;
mod forecourt;
mod frontage;
pub(crate) mod cn_residential;
mod cn_shopsigns;
pub(crate) mod details;
pub mod far;
pub(crate) mod house;
mod industrial;
mod parking;
pub mod plan;
pub(crate) mod roofscape;
mod shell;

use urban::{
    CityFrameInfo, CityStyle, Compound, ModernBuilding, Parcel, ParcelUse, Point, UrbanBlock,
};

use crate::facades::cn_grammar::FacadeTable;
use crate::facades::{GROUND_STOREY_M, design};
use crate::math::{Vec2, Vec3, signed_area};
use crate::mesh::{GroupStyle, MeshBuilder};
use crate::spec::FACADE_TILES;

mod river;
pub use river::{build_water, drop_depth, water_level};

pub(crate) use shell::building_shell;

/// Ground levels, against the sidewalk datum.
pub mod level {
    /// Sidewalk / parcel surface.
    pub const GROUND: f32 = 0.150;
    /// Skirt below the ground floor, so a building on a slope never shows a gap
    /// between its base and the terrain.
    pub const PLINTH: f32 = -1.60;
    /// A plot's ground: a step under the footway, as a lawn or a forecourt is.
    /// Its edge runs on under the footway (`PLATE_UNDER_PAVING`), and two
    /// surfaces over one point need a depth step between them that holds as
    /// the camera zooms out: 25 mm is that step at a kilometre.
    pub const PARCEL: f32 = GROUND - 0.025;
    /// The block plate under the plots, a step below them again.
    pub const BLOCK: f32 = PARCEL - 0.025;
}

/// The dimensioned rules the geometry is built from.  Each constant sits inside
/// its code band and the tests assert the band, so an edit that drifts a
/// dimension out of construction reality fails rather than shipping.
pub mod rule {
    use super::Massing;
    /// 阳台进深 — balcony slab depth.  GB practice is 1.2 – 1.5 m; 1.4 m is the
    /// common 生活阳台 that still fits a floor-standing rack.
    pub const BALCONY_DEPTH_M: f32 = 1.4;
    /// 空调机位 — the reserved condenser berth width.  Code asks 0.6 – 0.8 m so
    /// a split unit plus its service clearance fits.
    pub const AC_BERTH_W_M: f32 = 0.76;
    /// 飘窗凸出 — how far the bay-window sill and head courses of the 2000s
    /// tile-clad stock project.  0.4 – 0.6 m; 0.45 m is the standard 混凝土
    /// 挑板 with a glazing line between.
    pub const BAY_WINDOW_PROJECTION_M: f32 = 0.45;
    /// 阳台栏杆高 — guard height above the balcony slab: 1.05 m up to six
    /// storeys, 1.10 m from seven up (the two-band GB 50352 rule for low and
    /// high railings).
    pub fn balcony_rail_m(floors: u16) -> f32 {
        if floors >= 7 { 1.10 } else { 1.05 }
    }
    /// Whether a building class carries balconies at all: everything
    /// residential does — 板楼, 点式塔楼, 多层 walk-up — and nothing clad in
    /// curtain wall does, because a glass office has no 生活阳台.
    pub(crate) fn has_balconies(massing: Massing, glass: bool) -> bool {
        !glass && massing != Massing::CurtainTower
    }
}

/// A well-mixed per-building hash in `[0, 1)`.  (The `urban` hash only mixes the
/// parity of a small id into its top bits, so every building of one parity got
/// the same "random" draw — the reason a district read as copies.)
pub(crate) fn hash_u32(seed: u32, a: i32, b: i32) -> f32 {
    let mut v = seed.wrapping_mul(0x9e37_79b1)
        ^ (a as u32).wrapping_mul(0x85eb_ca6b)
        ^ (b as u32).wrapping_mul(0xc2b2_ae35).rotate_left(11);
    v ^= v >> 16;
    v = v.wrapping_mul(0x7feb_352d);
    v ^= v >> 15;
    v = v.wrapping_mul(0x846c_a68b);
    v ^= v >> 16;
    (v >> 8) as f32 / (1u32 << 24) as f32
}

/// Per-building jitter, derived from the building id so a city is identical for
/// a seed and a single building can be re-derived without the others.
pub(crate) struct Jitter {
    pub value: f32,
    pub mirror: bool,
}

/// A per-building colour shift for the facade tile: lightness from weathered to
/// clean, and a warm, neutral or cool cast. Two towers that share a tile are still
/// two different buildings, which is most of what stops a district reading as one
/// copied block.
pub(crate) fn building_tint(id: u32) -> [f32; 3] {
    let lightness = 0.74 + hash_u32(id, 11, 41) * 0.26;
    let cast = hash_u32(id, 13, 43);
    let (r, g, b) = if cast < 0.34 {
        (1.0, 0.93, 0.83) // warm
    } else if cast < 0.67 {
        (0.97, 0.97, 0.96) // neutral
    } else {
        (0.88, 0.94, 1.0) // cool
    };
    [r * lightness, g * lightness, b * lightness]
}

/// Curtain-wall glass tint per building: blue, green, bronze or grey.  The
/// renderer multiplies the glass' sky-tone emission by this colour, so the hue
/// carries even though the tile albedo of glass is (correctly) dark.
pub(crate) fn glass_tint(id: u32) -> [f32; 3] {
    let family = hash_u32(id, 107, 43);
    let l = 0.82 + hash_u32(id, 109, 43) * 0.18;
    let (r, g, b) = if family < 0.36 {
        (0.55, 0.80, 1.0) // blue
    } else if family < 0.56 {
        (0.55, 1.0, 0.80) // green
    } else if family < 0.78 {
        (1.0, 0.72, 0.42) // bronze
    } else {
        (0.80, 0.84, 0.90) // grey
    };
    [r * l, g * l, b * l]
}

pub(crate) fn jitter_for(id: u32) -> Jitter {
    let value = 0.82 + hash_u32(id, 3, 17) * 0.36;
    Jitter {
        value,
        mirror: hash_u32(id, 5, 23) < 0.15,
    }
}

/// Which of the massing forms this building is.  Derived from the plan, but the
/// *geometry* is what this drives, so it is worth naming.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Massing {
    /// 塔楼: podium, shaft, stepped crown — the glass half of them.
    CurtainTower,
    /// 塔楼: podium, shaft, stepped crown — the masonry half.
    Tower,
    /// 板楼: a long slab.
    Slab,
    /// 多层: a low walk-up.
    LowRise,
}

/// A long slab is long: its footprint's longest side is at least three times its
/// shortest, and it is not deep enough to be a perimeter block.
fn is_slab(ring: &[Vec2]) -> bool {
    let mut longest = 0.0_f32;
    let mut shortest = f32::MAX;
    for index in 0..ring.len() {
        let a = ring[index];
        let b = ring[(index + 1) % ring.len()];
        let length = a.distance(b);
        longest = longest.max(length);
        shortest = shortest.min(length);
    }
    longest > shortest * 2.4 && longest > 24.0 && shortest < 22.0
}

pub(crate) fn massing_of(
    building: &ModernBuilding,
    ring: &[Vec2],
    area: f32,
    style: CityStyle,
) -> Massing {
    // A tower is twenty storeys and up, whatever the plan says about its podium:
    // a thirty-storey building with a two-storey base is still a 塔楼, and
    // classifying it as a slab is how a skyline ends up without one.
    if building.floors >= 20 {
        let shaft = facade_tile_for(building, Massing::Tower, style);
        if design(shaft).cladding.is_glass() {
            return Massing::CurtainTower;
        }
        return Massing::Tower;
    }
    if building.floors <= 7 && area < 2400.0 {
        return Massing::LowRise;
    }
    if is_slab(ring) {
        return Massing::Slab;
    }
    if building.floors <= 7 {
        Massing::LowRise
    } else {
        Massing::Slab
    }
}

/// The 裙房: how many storeys of retail podium a tower stands on.  Every tower
/// gets one, because a Chinese tower without a podium is a western one, and the
/// plan's `podium_height_metres` is rounded to a whole number of storeys so the
/// podium's own shopfront band lands on a floor.
fn podium_storeys(building: &ModernBuilding) -> f32 {
    if building.podium_height_metres > GROUND_STOREY_M + 1.0 {
        // The plan's podium height is a retail volume; the podium is built as a
        // whole number of 公建 storeys (3.0 – 3.3 m) so its shopfront band and
        // its deck land on floors.  Two to four retail storeys is the Chinese
        // norm; five only on the biggest plots.
        (building.podium_height_metres / 3.3)
            .round()
            .clamp(2.0, 4.0)
    } else {
        2.0
    }
}

/// The facade tile for a building.
///
/// The art direction is the reference skyline, not an even spread: a Chinese
/// residential district is **mostly warm beige and buff**, with grey and
/// tile-clad slabs behind it and glass towers as a minority.  Spreading the
/// palette evenly is what produces a city that looks like a paint chart.
///
/// * 板楼 and 多层 — masonry only.  A residential block is not clad in glass,
///   and a district of them is not a western one.
/// * 塔楼 — glass for a third of them, because a glass tower is what makes a
///   cluster read as a skyline, and masonry for the rest.
///
/// **The draw-call trade is explicit.**  A tile in use is a draw call, and the
/// whole scene has a hard budget, so this table reaches for sixteen of the
/// twenty-four rather than all of them: six warm 板楼 variants, two grey and
/// pale slabs, two tile-clad, two brick, one cream podium tile, one mid-grey
/// panel, and four glass.  A 4 000-building city reaches every tile anyway
/// because the podium and crown functions compose new combinations; a 136-building
/// one does not, and it should not pay for tiles it never draws.
///
/// **`ChineseModern` has its own table** and the arms below it are the
/// `WesternMixed` vocabulary, unchanged, so that style's output is bit-identical.
/// The Chinese table draws no brick (22, 23) and almost no glass: a 塔楼 is pale
/// plaster and tile, and about one in eight is the pale commercial glass tile.
fn facade_tile_for(building: &ModernBuilding, massing: Massing, style: CityStyle) -> usize {
    let id = building.id as usize;
    if style == CityStyle::ChineseModern {
        return match massing {
            // Slot 7 is the one glass tile in eight: `curtain-pale-fins`, the
            // pale commercial tower.  Its crown is 13 or 14, never itself.
            Massing::CurtainTower | Massing::Tower => [6usize, 16, 17, 6, 18, 17, 0, 9][id % 8],
            // Warm plaster, cream, tile and concrete panel.
            Massing::Slab => [0usize, 0, 1, 2, 4, 6, 0, 5, 16, 17, 18, 20][id % 12],
            Massing::LowRise => [0usize, 4, 5, 7, 18, 21, 6, 0][id % 8],
        };
    }
    match massing {
        Massing::CurtainTower | Massing::Tower => {
            // 8..12 is the first half of the curtain-wall block; the second half
            // (12..16) is reserved for crowns and for large districts.
            if id.is_multiple_of(2) {
                8 + (id * 5 + 2) % 4
            } else {
                [6usize, 17, 20, 20][id % 4]
            }
        }
        // The warm end leads: 0, 1, 2, 4, 5 are beige, buff and ochre, and they
        // take six of the ten slots.  Grey, pale and tile-clad slabs fill the rest.
        Massing::Slab => [0usize, 0, 1, 2, 4, 0, 5, 6, 18, 17][id % 10],
        Massing::LowRise => {
            // Low-rise is where brick, dark tile and the small-tile stock lives.
            [22usize, 22, 17, 2, 1, 23, 16, 20][id % 8]
        }
    }
}

/// A **different** tile for the podium, because a 裙房 is clad differently from
/// the shaft above it and that difference is most of what tells a tower apart
/// from a slab at four hundred metres.  Every podium is the cream mosaic tile:
/// small ceramic tile on a podium base is what a Chinese 裙房 *is*, whatever the
/// shaft above it wears.
pub(crate) fn podium_tile_for(_shaft: usize) -> usize {
    17
}

/// A **crown of a different colour and material**, set back and often in a
/// different family from the shaft.  A crown that matches its shaft is a lid.
pub(crate) fn crown_tile_for(shaft: usize, id: u32) -> usize {
    if design(shaft).cladding.is_glass() {
        // A glass tower's crown is a pale stone cap — or, on every other block,
        // the mint-green glazing of the 2010s, which is the single most
        // recognisable residential-tower crown in the country.
        if id.is_multiple_of(2) { 13 } else { 14 }
    } else {
        16
    }
}

fn ground_floor_material(building: &ModernBuilding, tile_index: usize) -> &'static str {
    match building.use_type {
        // A retail podium and a mixed-use block both get the shopfront band.
        ParcelUse::MixedUse | ParcelUse::Commercial => "ground/shop",
        // A glass tower gets a stone portal, not a shopfront, unless it has a
        // retail podium — which it does, which is the point of a 裙房.
        _ if (8..=15).contains(&tile_index) => "ground/lobby",
        // A civic building gets a portal too.
        _ if building.use_type == ParcelUse::Civic => "ground/lobby",
        _ => "ground/home",
    }
}

/// Roof and trim reflectances, as linear values, for the vertex tints the
/// building layer writes.
///
/// **The building layer writes no vertex colours at all**, and that is a
/// decision rather than an omission.  The renderer binds every building material
/// without `vertexColors`, so a per-vertex tint is provably dead payload: it
/// costs four bytes a vertex across the whole layer, and — worse — a group whose
/// colour buffer is only partly populated is *worse* than one with none, because
/// a renderer that later turns `vertexColors` on would read a truncated buffer.
/// Colour variation in this layer therefore comes from the twenty-four baked
/// tiles and the fourteen materials, which is where it can actually be seen.
fn declare(builder: &mut MeshBuilder) {
    let wall = GroupStyle {
        cast_shadow: true,
        receive_shadow: true,
        alpha_cutout: false,
        dynamic: false,
    };
    let ground = GroupStyle {
        cast_shadow: false,
        receive_shadow: true,
        alpha_cutout: false,
        dynamic: false,
    };
    for index in 0..FACADE_TILES.len() {
        builder.style(&format!("facade/{index:02}"), wall);
    }
    for kind in ["ground/shop", "ground/lobby", "ground/home"] {
        builder.style(kind, wall);
    }
    builder.style("roof", wall);
    for covering in crate::facades::RoofCovering::ALL {
        builder.style(covering.key(), wall);
    }
    builder.style("sign/shop", wall);
    builder.style("trim.light", wall);
    builder.style("trim.dark", wall);
    builder.style("balcony.slab", wall);
    builder.style("metal.ac", wall);
    builder.style("awning", wall);
    builder.style("wall.render", wall);
    builder.style(crate::facades::cn_grammar::FACADE, wall);
    builder.style(crate::facades::cn_shopfront::SHOPFRONT, wall);
    builder.style(cn_kit::PAINT, wall);
    builder.style(cn_kit::TRIM, wall);
    builder.style(cn_kit::RAIL_GLASS, wall);
    builder.style("solar.tubes", wall);
    for crop in crate::crops::ALL_CROPS {
        for variant in 0..3 {
            builder.style(&crate::crops::crop_key(crop, variant), ground);
        }
    }
    builder.style("field.ridge", wall);
    builder.style("block.ground", ground);
    builder.style("parcel.paving", ground);
    builder.style("parcel.green", ground);
    // Large hard-standing by use: a concrete yard, an asphalt lot, a car park.
    builder.style("parcel.yard", ground);
    builder.style("parcel.lot", ground);
    builder.style("parcel.parking", ground);
}

/// Ring of a building, in city-local metres, wound consistently outward-facing.
pub(crate) fn ring_of(footprint: &[Point], frame: CityFrameInfo) -> Vec<Vec2> {
    footprint
        .iter()
        .map(|point| {
            let [x, z] = frame.to_local(*point);
            Vec2::new(x, z)
        })
        .collect()
}

/// `plate` with the streets' ground cut out of it ([`crate::street::footprints`]),
/// as rings without holes, ready to triangulate.  The plate is grown first,
/// so the cut and nothing else decides where it meets a street: the plan's
/// plate can stop a metre short of a footway that bows off the line its
/// block was cut along, and terrain would show in the seam.
pub fn cut_streets(plate: Vec<Vec2>, streets: &[Vec<Vec2>]) -> Vec<Vec<Vec2>> {
    use i_overlay::mesh::float::outline::offset::OutlineOffset;
    use i_overlay::mesh::float::style::{LineJoin, OutlineStyle};
    if streets.is_empty() {
        return vec![plate];
    }
    let subject: Vec<[f32; 2]> = plate.iter().map(|p| [p.x, p.y]).collect();
    // Mitred, so a block's corner grows into the corner of the junction it
    // faces instead of being bevelled off and leaving a wedge behind the
    // corner paving; past a 29 degree point it is bevelled after all, and what
    // reaches into the junction the cut takes away.
    let style = OutlineStyle::new(PLATE_GROWTH).line_join(LineJoin::Miter(0.5));
    let grown = vec![subject].outline(&style);
    let outer = match grown
        .into_iter()
        .next()
        .and_then(|shape| shape.into_iter().next())
    {
        Some(ring) if ring.len() >= 3 => ring.iter().map(|p| Vec2::new(p[0], p[1])).collect(),
        _ => plate,
    };
    cut_away(outer, streets)
}

/// The region a ring encloses, counting every lobe of a ring that crosses
/// itself (non-zero), as rings without holes: what the same ring encloses
/// when it is used to cut ([`cut_away`]).
pub fn normalise(ring: &[Vec2]) -> Vec<Vec<Vec2>> {
    use i_overlay::core::fill_rule::FillRule;
    use i_overlay::core::overlay_rule::OverlayRule;
    use i_overlay::float::single::SingleFloatOverlay;
    if ring.len() < 3 {
        return Vec::new();
    }
    let subject: Vec<[f32; 2]> = ring.iter().map(|p| [p.x, p.y]).collect();
    let none: Vec<[f32; 2]> = Vec::new();
    let mut out = Vec::new();
    for shape in vec![subject].overlay(&none, OverlayRule::Subject, FillRule::NonZero) {
        hole_free(shape, 0, &mut out);
    }
    out
}

/// `subject` with every ring of `clips` that reaches it cut out, as rings
/// without holes.
fn area_of(pieces: &[Vec<Vec2>]) -> f32 {
    pieces.iter().map(|p| signed_area(p).abs()).sum()
}

/// Does `ring` take more than half a square metre of a street's footprint? A
/// building or a compound fence there would stand on the road.
pub(crate) fn on_a_street(ring: &[Vec2], streets: &[Vec<Vec2>]) -> bool {
    let whole = signed_area(ring).abs();
    area_of(&cut_away(ring.to_vec(), streets)) < whole - 0.5
}

pub fn cut_away(subject: Vec<Vec2>, clips: &[Vec<Vec2>]) -> Vec<Vec<Vec2>> {
    use i_overlay::core::fill_rule::FillRule;
    use i_overlay::core::overlay_rule::OverlayRule;
    use i_overlay::float::single::SingleFloatOverlay;
    let bounds = |ring: &[Vec2]| {
        ring.iter().fold(
            (f32::MAX, f32::MAX, f32::MIN, f32::MIN),
            |(x0, z0, x1, z1), p| (x0.min(p.x), z0.min(p.y), x1.max(p.x), z1.max(p.y)),
        )
    };
    let (x0, z0, x1, z1) = bounds(&subject);
    // One ring at a time: a ring that crosses itself (a footway outline
    // pulled in round a tight corner) has lobes wound both ways, and cut in
    // one pass with its neighbours a lobe would cancel the ring it overlaps.
    // On its own, every lobe counts as inside.
    let mut shapes: Vec<Vec<Vec<[f32; 2]>>> =
        vec![vec![subject.iter().map(|p| [p.x, p.y]).collect()]];
    for ring in clips.iter().filter(|ring| {
        let (a0, b0, a1, b1) = bounds(ring);
        ring.len() >= 3 && a0 <= x1 && a1 >= x0 && b0 <= z1 && b1 >= z0
    }) {
        let clip: Vec<[f32; 2]> = ring.iter().map(|p| [p.x, p.y]).collect();
        shapes = shapes
            .into_iter()
            .flat_map(|shape| shape.overlay(&clip, OverlayRule::Difference, FillRule::NonZero))
            .collect();
        if shapes.is_empty() {
            break;
        }
    }
    let mut out = Vec::new();
    for shape in shapes {
        hole_free(shape, 0, &mut out);
    }
    out
}

/// A compound's internal drives as short quads along them, for cutting out of
/// the ground they are laid level with.
fn drive_pieces(compound: &Compound, frame: CityFrameInfo) -> Vec<Vec<Vec2>> {
    use i_overlay::core::fill_rule::FillRule;
    use i_overlay::core::overlay_rule::OverlayRule;
    use i_overlay::float::single::SingleFloatOverlay;
    let half = compound.road_width_metres * 0.5;
    let mut quads: Vec<Vec<[f32; 2]>> = Vec::new();
    for path in &compound.paths {
        let line: Vec<Vec2> = path.iter().map(|point| gate_point(*point, frame)).collect();
        if line.len() < 2 {
            continue;
        }
        let drive = crate::math::Path::flat(line);
        let length = drive.length();
        let steps = ((length / 2.0).ceil() as usize).max(1);
        let at = |s: f32, side: f32| {
            let p = drive.offset_at(s.clamp(0.0, length), side * half, 0.0);
            Vec2::new(p.x, p.z)
        };
        for k in 0..steps {
            // Each a little longer than its step, so neighbours overlap.
            let (s0, s1) = (
                length * k as f32 / steps as f32 - 0.05,
                length * (k + 1) as f32 / steps as f32 + 0.05,
            );
            // On a tight bend the inner corners swap and the quad twists into
            // a bow-tie, whose two triangles overlap; its hull never does.
            let quad = hull(&[at(s0, -1.0), at(s1, -1.0), at(s1, 1.0), at(s0, 1.0)]);
            quads.push(quad.iter().map(|p| [p.x, p.y]).collect());
        }
    }
    if quads.is_empty() {
        return Vec::new();
    }
    // One outline for the whole drive: cutting the ground by a hundred
    // overlapping quads one at a time leaves slivers along their seams.
    let none: Vec<Vec<[f32; 2]>> = Vec::new();
    let mut out = Vec::new();
    for shape in quads.overlay(&none, OverlayRule::Subject, FillRule::NonZero) {
        hole_free(shape, 0, &mut out);
    }
    out
}

/// The convex hull of a few points, anticlockwise (monotone chain).
fn hull(points: &[Vec2]) -> Vec<Vec2> {
    let mut p = points.to_vec();
    p.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    let turn = |o: Vec2, a: Vec2, b: Vec2| (a - o).cross(b - o);
    let mut lower: Vec<Vec2> = Vec::new();
    for &q in &p {
        while lower.len() >= 2 && turn(lower[lower.len() - 2], lower[lower.len() - 1], q) <= 0.0 {
            lower.pop();
        }
        lower.push(q);
    }
    let mut upper: Vec<Vec2> = Vec::new();
    for &q in p.iter().rev() {
        while upper.len() >= 2 && turn(upper[upper.len() - 2], upper[upper.len() - 1], q) <= 0.0 {
            upper.pop();
        }
        upper.push(q);
    }
    lower.pop();
    upper.pop();
    lower.extend(upper);
    lower
}

/// The parts of `subject` inside `within`, as rings without holes.
pub fn clip_to(subject: &[Vec2], within: &[Vec2]) -> Vec<Vec<Vec2>> {
    use i_overlay::core::fill_rule::FillRule;
    use i_overlay::core::overlay_rule::OverlayRule;
    use i_overlay::float::single::SingleFloatOverlay;
    let a: Vec<[f32; 2]> = subject.iter().map(|p| [p.x, p.y]).collect();
    let b: Vec<[f32; 2]> = within.iter().map(|p| [p.x, p.y]).collect();
    let mut out = Vec::new();
    for shape in a.overlay(&b, OverlayRule::Intersect, FillRule::NonZero) {
        hole_free(shape, 0, &mut out);
    }
    out
}

/// A shape (outer contour and holes) as rings without holes: a shape with a
/// hole is cut in two through the hole, and each half again, until none has.
fn hole_free(shape: Vec<Vec<[f32; 2]>>, depth: usize, out: &mut Vec<Vec<Vec2>>) {
    use i_overlay::core::fill_rule::FillRule;
    use i_overlay::core::overlay_rule::OverlayRule;
    use i_overlay::float::single::SingleFloatOverlay;
    let ring = |c: &Vec<[f32; 2]>| {
        c.iter()
            .map(|p| Vec2::new(p[0], p[1]))
            .collect::<Vec<Vec2>>()
    };
    if shape.len() <= 1 || depth > 8 {
        if let Some(outer) = shape.first() {
            out.push(ring(outer));
        }
        return;
    }
    let hole = &shape[1];
    let cx = hole.iter().map(|p| p[0]).sum::<f32>() / hole.len() as f32;
    let (lo, hi) = shape[0]
        .iter()
        .fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(p[1]), b.max(p[1])));
    let (left, right) = shape[0]
        .iter()
        .fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(p[0]), b.max(p[0])));
    for (a, b) in [(left - 1.0, cx), (cx, right + 1.0)] {
        let half = vec![[a, lo - 1.0], [b, lo - 1.0], [b, hi + 1.0], [a, hi + 1.0]];
        for piece in shape.overlay(&[half], OverlayRule::Intersect, FillRule::NonZero) {
            hole_free(piece, depth + 1, out);
        }
    }
}

/// The surface of a parcel's open hard-standing, by use. Industrial lots are a
/// jointed concrete yard or an asphalt lot; commercial and mixed-use lots are
/// mostly car parks with painted bays; the rest keep the footway paving. The
/// far form (`cityMass.ts`, `groundOf`) makes the same choice by the same rule,
/// `id * 7919 mod 100`, so a lot does not change surface as its detail loads.
fn hard_standing(use_type: ParcelUse, id: u32) -> &'static str {
    let pick = id.wrapping_mul(7919) % 100;
    match use_type {
        ParcelUse::Industrial if pick < 55 => "parcel.yard",
        ParcelUse::Industrial => "parcel.lot",
        ParcelUse::Commercial | ParcelUse::MixedUse if pick < 70 => "parcel.parking",
        _ => "parcel.paving",
    }
}

/// Build every static surface of a city that stands on the ground.
pub fn build(
    blocks: &[UrbanBlock],
    parcels: &[Parcel],
    buildings: &[ModernBuilding],
    compounds: &[Compound],
    fields: &[urban::Field],
    frame: CityFrameInfo,
    style: CityStyle,
    builder: &mut MeshBuilder,
) -> FacadeTable {
    build_among(
        blocks,
        parcels,
        buildings,
        compounds,
        fields,
        frame,
        style,
        &[],
        builder,
    )
}

/// How far a block plate runs on under the footway beside it: far enough that
/// no seam opens where they meet, not so far that it reaches the dropped-kerb
/// ramp at a crossing (it would show through the slope).  The narrowest
/// footway is 2 m and a ramp 1.35 m deep, so half a metre.
pub const PLATE_UNDER_PAVING: f32 = 0.5;
/// How far a plate is grown before the streets are cut out of it, so it
/// reaches every footway beside it (`cut_streets`).  Less than the 4 m a
/// block keeps from a river bank, so it never reaches the water.
const PLATE_GROWTH: f32 = 3.8;

/// [`build`], with the ground the streets take ([`crate::street::footprints`]):
/// each block plate has it cut out.  The plate sits above the carriageway, so
/// a plate left over a street shows as lawn on the road.
#[allow(clippy::too_many_arguments)]
pub fn build_among(
    blocks: &[UrbanBlock],
    parcels: &[Parcel],
    buildings: &[ModernBuilding],
    compounds: &[Compound],
    fields: &[urban::Field],
    frame: CityFrameInfo,
    style: CityStyle,
    streets: &[Vec<Vec2>],
    builder: &mut MeshBuilder,
) -> FacadeTable {
    declare(builder);
    let mut table = FacadeTable::new();
    for block in blocks {
        let ring = ring_of(&block.boundary, frame);
        if ring.len() < 3 {
            continue;
        }
        // The block plate sits just under the sidewalk so a paved parcel and a
        // lawn meet the kerb without a step, and no bare terrain shows through.
        let mut plate = ring.clone();
        if signed_area(&plate) < 0.0 {
            plate.reverse();
        }
        for piece in cut_streets(plate, streets) {
            if piece.len() >= 3 && signed_area(&piece).abs() > 1.0 {
                builder.ground_uv("block.ground", &piece, level::BLOCK, None);
            }
        }
    }
    let mut on_parcel: std::collections::HashMap<u32, Vec<&ModernBuilding>> =
        std::collections::HashMap::new();
    for building in buildings {
        on_parcel
            .entry(building.parcel_id)
            .or_default()
            .push(building);
    }
    // A compound's drive is cut out of its plot's ground and laid level with
    // it, as every ground layer is: one surface over each point.
    let mut drives: std::collections::BTreeMap<u32, Vec<Vec<Vec2>>> =
        std::collections::BTreeMap::new();
    for compound in compounds {
        drives
            .entry(compound.parcel_id)
            .or_default()
            .extend(drive_pieces(compound, frame));
    }
    let courts = forecourt::build(buildings, frame, streets, &drives, builder);
    for parcel in parcels {
        let ring = ring_of(&parcel.ring, frame);
        if ring.len() < 3 {
            continue;
        }
        // Keep one ground surface under streets, forecourts and drives.
        let cuts: Vec<Vec<Vec2>> = streets
            .iter()
            .chain(&courts)
            .cloned()
            .chain(drives.get(&parcel.id).into_iter().flatten().cloned())
            .collect();
        let standing = on_parcel.get(&parcel.id).map(Vec::as_slice).unwrap_or(&[]);
        // A parcel the plan laid over a street (a dead-end spur no block was
        // cut by) keeps only its ground off the street: the street wins.
        let off_street = cut_away(ring.clone(), streets);
        let crossed = area_of(&off_street) < signed_area(&ring).abs() - 0.5;
        if !crossed
            && style == CityStyle::ChineseModern
            && parcel.use_type == ParcelUse::Residential
            && compound_ground(&ring, standing, frame, builder, &cuts)
        {
            continue;
        }
        // Residential compounds are landscaped (lawn, hedges, paths); only
        // commercial, mixed and civic plots are hard-paved forecourts.
        let material = if matches!(
            parcel.use_type,
            ParcelUse::Park | ParcelUse::Residential | ParcelUse::Villa | ParcelUse::Farmstead
        ) {
            "parcel.green"
        } else {
            hard_standing(parcel.use_type, parcel.id)
        };
        // Cut however little it crosses: a sliver over the footway 4 mm under
        // the paving flickers through it.
        let pieces: Vec<Vec<Vec2>> = cut_away(ring, &cuts)
            .iter()
            .flat_map(|p| normalise(p))
            .collect();
        for piece in &pieces {
            builder.ground_uv(material, piece, level::PARCEL, None);
        }
        if material == "parcel.parking" {
            // Painted bays and real cars, laid out to the lot's own edges.
            let rings: Vec<Vec<Vec2>> = standing
                .iter()
                .map(|b| ring_of(&b.footprint, frame))
                .collect();
            parking::lay(&pieces, &rings, parcel.id, builder);
        }
    }
    for field in fields {
        let ring = ring_of(&field.ring, frame);
        if ring.len() < 3 {
            continue;
        }
        draw_field(field, &ring, builder);
    }
    // Measure only shells that will be drawn. A large shop may cross the
    // footway even when the narrower tower on its roof is clear of it.
    let standing: Vec<_> = buildings
        .iter()
        .filter_map(|building| {
            let ring = ring_of(&building.footprint, frame);
            (ring.len() >= 3 && !on_a_street(&ring, streets)).then_some((building, ring))
        })
        .collect();
    // Measuring procedural podiums allocates facade rows. Keep those temporary
    // rows separate when authored elevations need first use of vertex alpha.
    let authored = standing.iter().any(|(b, _)| b.recipe.is_some());
    let mut measures = FacadeTable::new();
    let podiums = podiums_of(
        &standing,
        style,
        if authored { &mut measures } else { &mut table },
    );
    for ((building, ring), &podium) in standing.iter().zip(&podiums) {
        if let Some(recipe) = &building.recipe {
            builder.ambient_tint = Some(building_tint(building.id));
            cn_commercial::configured_shell(building, ring, recipe, podium, &mut table, builder);
            builder.ambient_tint = None;
        }
    }
    for ((building, ring), podium) in standing.into_iter().zip(podiums) {
        if building.recipe.is_some() {
            continue;
        }
        builder.ambient_tint = Some(building_tint(building.id));
        if matches!(building.use_type, ParcelUse::Villa | ParcelUse::Farmstead) {
            house::house_volume(building, &ring, style, builder);
            builder.ambient_tint = None;
            continue;
        }
        if industrial::applies(building) {
            industrial::shell(building, &ring, builder);
            builder.ambient_tint = None;
            continue;
        }
        if style == CityStyle::ChineseModern && cn_residential::applies(building) {
            cn_residential::shell(building, &ring, podium, &mut table, builder);
        } else if style == CityStyle::ChineseModern && cn_commercial::applies(building) {
            cn_commercial::shell(building, &ring, podium, &mut table, builder);
        } else {
            building_shell(building, &ring, style, builder);
        }
        builder.ambient_tint = None;
    }
    for compound in compounds {
        let ring = ring_of(&compound.boundary, frame);
        if ring.len() < 3 || on_a_street(&ring, streets) {
            continue;
        }
        compound_shell(compound, &ring, frame, builder);
    }
    table
}

/// 消防车道 — the fire lane a compound runs inside its fence.  GB 50016 asks
/// at least 4 m clear; it is also the compound's only road.
const FIRE_LANE_M: f32 = 4.0;
/// The footway between the fence and the lane.
const LANE_SETBACK_M: f32 = 2.5;
/// The paved apron round each block: its entrances, bins and bicycles.
const APRON_M: f32 = 3.0;

/// The ground of a residential plot: paved, with a fire lane inside the fence
/// on a plot large enough for one, lawn inside that, and a paved apron round
/// each block.
///
/// Drawn as one lawn, the plots read as a golf course between towers.  GB 50180
/// asks a new compound for a green-space ratio of 30 – 35 %; the rest is lanes,
/// parking, courts and the aprons the blocks stand in.  Each layer is cut out
/// of the one under it, so no two overlap.  Returns false when the plot is too
/// thin for even the footway, and the caller draws it plain.
fn compound_ground(
    ring: &[Vec2],
    buildings: &[&ModernBuilding],
    frame: CityFrameInfo,
    builder: &mut MeshBuilder,
    cuts: &[Vec<Vec2>],
) -> bool {
    let mut outer = ring.to_vec();
    if signed_area(&outer) < 0.0 {
        outer.reverse();
    }
    let area = signed_area(&outer);
    // An inset that flipped or collapsed means the plot is thinner than it.
    let keeps = |inner: &[Vec2], share: f32| {
        let a = signed_area(inner);
        a > 0.0 && a < area && a > area * share
    };
    // An inset of a concave plot can cross itself; its loops lie over the
    // layer outside it, two surfaces at one height. Such a ring is no ring.
    let simple = |inner: &[Vec2]| {
        let pieces = normalise(inner);
        pieces.len() == 1 && (area_of(&pieces) - signed_area(inner).abs()).abs() < 0.5
    };
    let lane = crate::math::inset_ring(&outer, LANE_SETBACK_M);
    if !keeps(&lane, 0.4) || !simple(&lane) {
        return false;
    }
    let aprons: Vec<Vec<Vec2>> = buildings
        .iter()
        .filter_map(|building| {
            let mut footprint = ring_of(&building.footprint, frame);
            if footprint.len() < 3 {
                return None;
            }
            if signed_area(&footprint) < 0.0 {
                footprint.reverse();
            }
            let apron = crate::math::inset_ring(&footprint, -APRON_M);
            // Inside the plot: past its edge an apron lay over the footway.
            (signed_area(&apron) > signed_area(&footprint)).then(|| clip_to(&apron, &outer))
        })
        .flatten()
        .filter(|piece| piece.len() >= 3)
        .collect();
    // Each layer is the part of its ring no layer above it covers, all at one
    // height: stacked a fraction of a millimetre apart they took turns in the
    // depth buffer as the camera zoomed, and the lawn and the fire lane
    // flickered through one another.
    let y = level::PARCEL;
    let mut lay = |material: &str, ring: Vec<Vec2>, mut above: Vec<Vec<Vec2>>| {
        above.extend(cuts.iter().cloned());
        for piece in cut_away(ring, &above).iter().flat_map(|p| normalise(p)) {
            if piece.len() >= 3 && signed_area(&piece).abs() > 0.05 {
                builder.ground_uv(material, &piece, y, None);
            }
        }
    };
    // Each inner ring kept inside the plot: an inset of a concave plot can
    // cross itself, and its loops would reach out over the layer outside.
    let lane_pieces = clip_to(&lane, &outer);
    let lawn = crate::math::inset_ring(&outer, LANE_SETBACK_M + FIRE_LANE_M);
    let big = area >= 2500.0 && keeps(&lawn, 0.3) && simple(&lawn);
    let lawn_pieces: Vec<Vec<Vec2>> = if big {
        clip_to(&lawn, &outer)
            .iter()
            .flat_map(|piece| lane_pieces.iter().flat_map(move |l| clip_to(piece, l)))
            .collect()
    } else {
        Vec::new()
    };
    let above = |layers: &[&[Vec<Vec2>]]| -> Vec<Vec<Vec2>> {
        layers
            .iter()
            .flat_map(|l| l.iter().cloned())
            .chain(aprons.iter().cloned())
            .collect()
    };
    lay(
        "parcel.paving",
        outer.clone(),
        above(&[&lane_pieces, &lawn_pieces]),
    );
    if big {
        for piece in &lane_pieces {
            lay("asphalt", piece.clone(), above(&[&lawn_pieces]));
        }
        for piece in &lawn_pieces {
            lay("parcel.green", piece.clone(), above(&[]));
        }
    } else {
        // A single block's plot: a footway inside the fence, the rest planted.
        for piece in &lane_pieces {
            lay("parcel.green", piece.clone(), above(&[]));
        }
    }
    // Where two aprons overlap they are one paving, the same texture at the
    // same height, so nothing shows.
    for apron in &aprons {
        for piece in cut_away(apron.clone(), cuts)
            .iter()
            .flat_map(|p| normalise(p))
        {
            builder.ground_uv("parcel.paving", &piece, y, None);
        }
    }
    true
}

/// For each building, the podium it stands on: the roof height and storey
/// count of a larger, lower building whose footprint contains its centre.
///
/// The plan emits a 商住楼 as two buildings on one plot — the shop podium and
/// the tower over it — and a shell that started the tower at the pavement
/// buried its ground floor, its entrances and its lowest balconies inside the
/// podium.  Only the Chinese shells read this; a podium they cannot measure (one
/// the generic shell builds) is ignored.
fn podiums_of(
    buildings: &[(&ModernBuilding, Vec<Vec2>)],
    style: CityStyle,
    table: &mut FacadeTable,
) -> Vec<Option<(f32, u16)>> {
    if style != CityStyle::ChineseModern {
        return vec![None; buildings.len()];
    }
    let extents: Vec<Option<[f32; 4]>> = buildings
        .iter()
        .map(|(_, ring)| roofscape::ring_extent(ring))
        .collect();
    let areas: Vec<f32> = buildings
        .iter()
        .map(|(_, ring)| signed_area(ring).abs())
        .collect();
    let mut podiums = Vec::with_capacity(buildings.len());
    for (index, (building, ring)) in buildings.iter().enumerate() {
        let centre = crate::math::ring_centroid(ring);
        let mut best: Option<(f32, u16)> = None;
        for (other, (under, footprint)) in buildings.iter().enumerate() {
            let contains = other != index
                && under.floors < building.floors
                && areas[other] > areas[index] * 1.15
                && extents[other].is_some_and(|e| {
                    centre.x >= e[0] && centre.x <= e[2] && centre.y >= e[1] && centre.y <= e[3]
                })
                && crate::math::point_in_ring(centre, footprint);
            if !contains {
                continue;
            }
            let top = if under.recipe.is_some() { level::GROUND + under.height_metres } else if cn_residential::applies(under) {
                cn_residential::roof_height(under, table)
            } else if cn_commercial::applies(under) {
                cn_commercial::roof_height(under, footprint, table)
            } else {
                continue;
            };
            if best.is_none_or(|(y, _)| top > y) {
                best = Some((top, under.floors));
            }
        }
        podiums.push(best);
    }
    podiums
}

/// A wall, UV'd so that the tile's storey lines land on floors.
///
/// This is the single most important function in the crate and it exists because
/// `wall_uv` could not do it.  Two things are wrong with using world `Y` as the
/// tile's `V`:
///
/// * **Direction.**  The renderer uploads row 0 of a texture at `V = 0`, so `V`
///   must *increase downwards* for the image to appear the right way up.  World
///   `Y` increases upwards, which turns every facade upside down — invisible
///   while a storey band is painted symmetrically at both ends of the tile, and
///   glaring the moment a window has a sill.
/// * **Phase.**  A wall's storey lines are the floors of the building, and the
///   building's floors are `GROUND_STOREY_M + n * storey_m` above the pavement.
///   If `V` is world `Y`, whether a window head lands on a head depends on where
///   the building happens to sit relative to the texture's origin, and it stops
///   landing the moment the ground storey height changes with land use.
///
/// So `V` is measured from the *top of the wall downwards* and `V = 0` is put at
/// the top of the last storey, which makes every floor line land on `V` a
/// multiple of `1 / STOREYS_PER_TILE` — exactly on a floor, on every wall of
/// every building, at any height.  `storeys` is a whole number of the design's
/// own 层高, which is what keeps the painting and the geometry in phase.
pub(crate) fn facade_wall(
    builder: &mut MeshBuilder,
    material: &str,
    a: Vec2,
    b: Vec2,
    base: f32,
    top: f32,
    storeys: f32,
    mirror: bool,
    tint: Option<[f32; 3]>,
) {
    let length = a.distance(b);
    if length <= 1.0e-3 || top - base <= 1.0e-3 {
        return;
    }
    // `V` counts down from the wall's head, in tile heights. Whole storeys and
    // whole bays: a wall is stretched by a few percent so that it starts and ends
    // on a bay boundary and carries an integer number of floors, otherwise the
    // window grid is cut through at every corner and misaligns between walls.
    let v_base = storeys.round().max(1.0) / 4.0;
    let bay = material
        .strip_prefix("facade/")
        .and_then(|index| index.parse::<usize>().ok())
        .map(|index| crate::facades::design(index).bay_m)
        .filter(|bay| *bay > 0.5)
        .unwrap_or(3.6);
    let snapped = (length / bay).round().max(1.0) * bay;
    let u1 = if mirror { -snapped } else { snapped };
    builder.quad_uv(
        material,
        Vec3::from_plan(a, base),
        Vec3::from_plan(b, base),
        Vec3::from_plan(b, top),
        Vec3::from_plan(a, top),
        [(0.0, v_base), (u1, v_base), (u1, 0.0), (0.0, 0.0)],
        tint,
    );
}

// ---------------------------------------------------------------------------
// compounds (小区)
// ---------------------------------------------------------------------------

/// A walled residential compound: boundary wall, a gate portal on the street
/// front, an internal fire lane and a lawn.
fn compound_shell(
    compound: &Compound,
    ring: &[Vec2],
    frame: CityFrameInfo,
    builder: &mut MeshBuilder,
) {
    // Clockwise in plan, so wall quads face outward (see `building_shell`).
    let mut outward = ring.to_vec();
    if signed_area(&outward) > 0.0 {
        outward.reverse();
    }
    let height = compound.fence_height_metres;
    // A capping course every 1.8 m of wall, and a plinth at its foot: a
    // rendered compound wall is never a bare extrusion.
    for index in 0..outward.len() {
        let a = outward[index];
        let b = outward[(index + 1) % outward.len()];
        builder.wall(
            "wall.render",
            a,
            b,
            level::GROUND,
            level::GROUND + height,
            None,
        );
        builder.wall(
            "trim.light",
            a,
            b,
            level::GROUND + height,
            level::GROUND + height + 0.14,
            None,
        );
        builder.wall("trim.dark", a, b, level::GROUND, level::GROUND + 0.35, None);
        if a.distance(b) > 1.8 {
            builder.wall(
                "trim.light",
                a,
                b,
                level::GROUND + height - 0.55,
                level::GROUND + height - 0.45,
                None,
            );
        }
    }
    if compound.gate_points.len() >= 2 {
        let a = gate_point(compound.gate_points[0], frame);
        let b = gate_point(compound.gate_points[1], frame);
        for point in [a, b] {
            crate::mesh::box_at(
                builder,
                "wall.render",
                point,
                level::GROUND + 2.1,
                0.9,
                4.2,
                0.9,
                0.0,
            );
            crate::mesh::box_at(
                builder,
                "trim.dark",
                point,
                level::GROUND + 4.32,
                1.2,
                0.24,
                1.2,
                0.0,
            );
        }
        let span = b - a;
        let bearing = Vec2::new(span.x, span.y).angle();
        crate::mesh::box_at(
            builder,
            "trim.light",
            (a + b) * 0.5,
            level::GROUND + 4.0,
            a.distance(b) + 1.2,
            1.15,
            1.4,
            -bearing,
        );
        // A sliding gate leaf, half open, which is what every compound gate is.
        let mid = (a + b) * 0.5;
        let dir = if a.distance(b) > 0.1 {
            (b - a).normalize()
        } else {
            Vec2::new(1.0, 0.0)
        };
        crate::mesh::box_at(
            builder,
            "trim.dark",
            mid + dir * (a.distance(b) * 0.18),
            level::GROUND + 1.05,
            a.distance(b) * 0.36,
            2.1,
            0.10,
            -bearing,
        );
    }
    // Internal loop drive: the very pieces cut out of the plot's ground, laid
    // level with it (`drive_pieces`). `ground_uv` gives the textured paving
    // its world-metre UVs.
    for piece in drive_pieces(compound, frame) {
        builder.ground_uv("parcel.paving", &piece, level::PARCEL, None);
    }
}

fn gate_point(point: Point, frame: CityFrameInfo) -> Vec2 {
    let [x, z] = frame.to_local(point);
    Vec2::new(x, z)
}

/// One plot of farmland: the crop's texture laid on the ground with its rows along the
/// plot, and a low bund (田埂) round the edge.
fn draw_field(field: &urban::Field, ring: &[Vec2], builder: &mut MeshBuilder) {
    let mut plot = ring.to_vec();
    if signed_area(&plot) < 0.0 {
        plot.reverse();
    }
    let material = crate::crops::crop_key(field.crop, field.variant);
    // UVs in metres along and across the rows.
    let (sin, cos) = field.row_angle.sin_cos();
    let uv = |p: Vec2| (p.x * cos + p.y * sin, -p.x * sin + p.y * cos);
    // Between the block plate and the plots.
    let y = level::PARCEL - 0.012;
    for [a, b, c] in crate::math::triangulate(&plot) {
        let (pa, pb, pc) = (plot[a], plot[b], plot[c]);
        // `triangulate` returns counter-clockwise indices, which face down: flip.
        builder.tri_uv(
            &material,
            Vec3::from_plan(pa, y),
            Vec3::from_plan(pc, y),
            Vec3::from_plan(pb, y),
            [uv(pa), uv(pc), uv(pb)],
            None,
        );
    }
    // The bund: a low earth ridge, 0.3 m wide and 0.15 m high.
    for index in 0..plot.len() {
        let a = plot[index];
        let b = plot[(index + 1) % plot.len()];
        if a.distance(b) < 1.0 {
            continue;
        }
        let along = (b - a).normalize();
        let out = Vec2::new(along.y, -along.x);
        let (a_out, b_out) = (a + out * 0.30, b + out * 0.30);
        builder.quad(
            "field.ridge",
            Vec3::from_plan(a, y + 0.14),
            Vec3::from_plan(b, y + 0.14),
            Vec3::from_plan(b_out, y),
            Vec3::from_plan(a_out, y),
            None,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::facades::{FACADE_TILE_H, FACADE_TILE_W};
    use crate::math::{point_in_ring, ring_centroid};
    use urban::{ModernChinaSpec, generate_modern_chinese_city};

    /// A town big enough to hold every kind of building the layer draws: at
    /// 0.5 km the ring expressway's interchange took the land of its one civic
    /// building, and the tests below had nothing of theirs to look at.
    fn city() -> urban::ModernCity {
        generate_modern_chinese_city(ModernChinaSpec {
            seed: 42,
            radius_km: 0.6,
            block_size_metres: 110.0,
            ..ModernChinaSpec::default()
        })
    }

    /// Facade triangles must be front-facing from *outside*.  The renderer culls
    /// back faces, so a wall wound inward is invisible from the street and the
    /// viewer sees the far walls' inner sides instead: a building that looks
    /// hollow.  Asserted on the emitted index winding, not on the stored normals.
    #[test]
    fn facade_walls_face_away_from_the_building() {
        let city = city();
        let mut checked = 0;
        let mut outward = 0;
        for building in city.buildings.iter().take(40) {
            let ring = ring_of(&building.footprint, city.frame);
            if ring.len() < 3 {
                continue;
            }
            let centre = ring_centroid(&ring);
            let mut builder = MeshBuilder::new();
            shell::building_shell(
                building,
                &ring,
                urban::CityStyle::ChineseModern,
                &mut builder,
            );
            for group in builder
                .build()
                .meshes
                .iter()
                .filter(|g| g.material.starts_with("facade/"))
            {
                let p = |i: u32| {
                    let i = i as usize * 3;
                    Vec3::new(
                        group.positions[i],
                        group.positions[i + 1],
                        group.positions[i + 2],
                    )
                };
                for tri in group.indices.chunks_exact(3) {
                    let (a, b, c) = (p(tri[0]), p(tri[1]), p(tri[2]));
                    let n = (b - a).cross(c - a);
                    if n.y.abs() > 0.5 * n.length() || n.length() < 1.0e-6 {
                        continue; // not a wall
                    }
                    let mid = Vec2::new((a.x + b.x + c.x) / 3.0, (a.z + b.z + c.z) / 3.0);
                    let out = Vec2::new(mid.x - centre.x, mid.y - centre.y);
                    // A concave footprint (courtyard, carved slab) and a stepped
                    // tower have genuine wall faces that point toward the centroid
                    // (the inner wall of a notch, the wall of an upper tier over a
                    // podium), so count rather than assert per triangle.
                    if n.x * out.x + n.z * out.y > 0.0 {
                        outward += 1;
                    }
                    checked += 1;
                }
            }
        }
        assert!(checked > 50, "only {checked} wall triangles checked");
        assert!(
            outward as f32 >= checked as f32 * 0.88,
            "only {outward} of {checked} facade triangles face outward"
        );
    }

    fn built() -> crate::mesh::SceneGeometry {
        let city = city();
        let mut builder = MeshBuilder::new();
        build(
            &city.blocks,
            &city.parcels,
            &city.buildings,
            &city.compounds,
            &city.fields,
            city.frame,
            urban::CityStyle::ChineseModern,
            &mut builder,
        );
        builder.build()
    }

    /// Every vertex of the groups the building layer owns, as `(x, y, z)`.
    #[allow(dead_code)]
    fn building_vertices(groups: &[crate::mesh::MeshGroup]) -> Vec<(f32, f32, f32, String)> {
        let mut out = Vec::new();
        for group in groups {
            if !is_building_material(&group.material) {
                continue;
            }
            for chunk in group.positions.chunks_exact(3) {
                out.push((chunk[0], chunk[1], chunk[2], group.material.clone()));
            }
        }
        out
    }

    pub(super) fn is_building_material(material: &str) -> bool {
        material.starts_with("facade/")
            || material.starts_with("ground/")
            || matches!(
                material,
                "roof"
                    | "trim.light"
                    | "trim.dark"
                    | "balcony.slab"
                    | "metal.ac"
                    | "awning"
                    | "wall.render"
                    | "sign/shop"
                    | "sign/board"
                    | "sign/vert"
                    | "sign/crown"
                    | "sign/pole"
                    | "block.ground"
                    | "parcel.paving"
                    | "parcel.green"
                    | "parcel.yard"
                    | "parcel.lot"
                    | "parcel.parking"
            )
    }

    /// The dimensioned rules are inside their construction bands.  These are the
    /// numbers every balcony, condenser berth and bay course is *built* from, so
    /// a drift out of the band is a building nobody could get approved.
    #[test]
    fn the_geometry_rules_sit_inside_the_construction_bands() {
        assert!(
            (1.2..=1.5).contains(&rule::BALCONY_DEPTH_M),
            "阳台进深 {} m is outside 1.2-1.5",
            rule::BALCONY_DEPTH_M
        );
        assert_eq!(rule::balcony_rail_m(6), 1.05, "≤6 层 guard is 1.05");
        assert_eq!(rule::balcony_rail_m(7), 1.10, "≥7 层 guard is 1.10");
        assert!(
            (0.6..=0.8).contains(&rule::AC_BERTH_W_M),
            "空调机位 {} m is outside 0.6-0.8",
            rule::AC_BERTH_W_M
        );
        assert!(
            (0.4..=0.6).contains(&rule::BAY_WINDOW_PROJECTION_M),
            "飘窗凸出 {} m is outside 0.4-0.6",
            rule::BAY_WINDOW_PROJECTION_M
        );
        // And the standard module constants quote the standard design.
        assert!((FACADE_TILE_H - design(0).storey_m * 4.0).abs() < 1.0e-6);
        assert!((FACADE_TILE_W - design(0).bay_m).abs() < 1.0e-6);
    }

    /// Balcony presence is a per-class rule, not a per-building whim: every
    /// residential form has them and curtain wall never does.
    #[test]
    fn balcony_presence_is_a_class_rule() {
        assert!(rule::has_balconies(Massing::Slab, false));
        assert!(rule::has_balconies(Massing::LowRise, false));
        assert!(rule::has_balconies(Massing::Tower, false));
        assert!(!rule::has_balconies(Massing::CurtainTower, true));
        assert!(!rule::has_balconies(Massing::Slab, true));
    }

    #[test]
    fn every_building_emits_a_facade_with_metre_uvs() {
        let groups = built().meshes;
        let facades: Vec<_> = groups
            .iter()
            .filter(|g| g.material.starts_with("facade/"))
            .collect();
        assert!(!facades.is_empty());
        for group in facades {
            let uvs = group.uvs.as_ref().expect("facades need metre UVs");
            assert_eq!(uvs.len(), group.positions.len() / 3 * 2);
            // UVs are metres, so they must span more than a tile somewhere or the
            // wall sampled a single texel — the artefact this port removes.
            let span = uvs.iter().fold(0.0_f32, |acc, value| acc.max(value.abs()));
            assert!(
                span > 3.0,
                "{} has degenerate UVs (max {span})",
                group.material
            );
        }
    }

    /// The storey alignment, asserted on the geometry rather than on the
    /// constant.  A facade wall's `V` runs from `storeys / 4` at its base to `0`
    /// at its head, so **every wall's floor lines are exact multiples of a
    /// quarter tile** — which is what "aligned to the geometry" means.
    #[test]
    fn every_facade_wall_lands_its_floor_lines_on_floors() {
        let groups = built().meshes;
        let mut checked = 0;
        for group in groups.iter().filter(|g| g.material.starts_with("facade/")) {
            let uvs = group.uvs.as_ref().unwrap();
            for pair in uvs.chunks_exact(2) {
                let v = pair[1];
                // The two ends of every wall quad: one is a floor line.
                let floor_line = v * 4.0;
                assert!(
                    (floor_line - floor_line.round()).abs() < 1.0e-3,
                    "{} has a floor line at {v:.4} tile heights, which is {:.3} \
                     of a storey out of phase",
                    group.material,
                    floor_line - floor_line.round()
                );
                checked += 1;
            }
        }
        assert!(checked > 500, "only {checked} facade corners checked");
    }

    /// `roof`, `parcel.paving` and `sign/shop` are **textured** materials: every
    /// vertex in those groups must carry a UV, or the renderer's optional UV
    /// layer desyncs from the vertex count and the payload fails to load.
    #[test]
    fn every_textured_building_group_carries_uvs_on_every_vertex() {
        let groups = built().meshes;
        for group in &groups {
            if !matches!(
                group.material.as_str(),
                "roof"
                    | "parcel.paving"
                    | "parcel.green"
                    | "parcel.yard"
                    | "parcel.lot"
                    | "parcel.parking"
                    | "block.ground"
                    | "sign/shop"
            ) {
                continue;
            }
            let uvs = group.uvs.as_ref().unwrap_or_else(|| {
                panic!(
                    "{} is texture-bound and needs UVs on every vertex",
                    group.material
                )
            });
            assert_eq!(
                uvs.len(),
                group.positions.len() / 3 * 2,
                "{} has a partly populated UV layer",
                group.material
            );
        }
    }

    /// The massing has to actually vary, and the way to know is to measure the
    /// geometry that was built rather than to read the plan's claims.
    #[test]
    fn the_massing_contains_slabs_towers_and_low_rise_at_genuinely_different_heights() {
        let city = city();
        let groups = built().meshes;
        // Assign every shell vertex to the building whose footprint contains it,
        // then take each building's real top.
        let mut footprints: Vec<([f32; 4], Vec<Vec2>)> = Vec::new();
        for building in &city.buildings {
            let ring = ring_of(&building.footprint, city.frame);
            if ring.len() < 3 {
                continue;
            }
            let Some(extent) = roofscape::ring_extent(&ring) else {
                continue;
            };
            footprints.push((extent, ring));
        }
        let mut tops: Vec<f32> = vec![f32::MIN; footprints.len()];
        for group in &groups {
            if !["facade/", "ground/", "cnfacade", "cnshop/"]
                .iter()
                .any(|prefix| group.material.starts_with(prefix))
            {
                continue;
            }
            for chunk in group.positions.chunks_exact(3) {
                let point = Vec2::new(chunk[0], chunk[2]);
                // A small tolerance: a balcony or a sign box projects past the
                // wall, and the shell vertices themselves sit on the ring.
                for (index, (extent, ring)) in footprints.iter().enumerate() {
                    if point.x < extent[0] - 0.6
                        || point.x > extent[2] + 0.6
                        || point.y < extent[1] - 0.6
                        || point.y > extent[3] + 0.6
                    {
                        continue;
                    }
                    if point_in_ring(point, ring) {
                        tops[index] = tops[index].max(chunk[1]);
                        break;
                    }
                }
            }
        }
        let measured: Vec<f32> = tops
            .iter()
            .copied()
            .filter(|top| top.is_finite() && *top > 1.0)
            .collect();
        assert!(
            measured.len() > city.buildings.len() / 2,
            "only {} of {} buildings produced a measurable shell",
            measured.len(),
            city.buildings.len()
        );
        // Low rise, mid rise and a real skyline.  The thresholds are the Chinese
        // storey bands, not round numbers: a 多层 walk-up tops out below 26 m, a
        // 板楼 sits in the middle, and a 塔楼 clears twenty storeys.
        let low = measured.iter().filter(|h| **h < 26.0).count();
        let mid = measured
            .iter()
            .filter(|h| (26.0..58.0).contains(*h))
            .count();
        let tall = measured.iter().filter(|h| **h >= 58.0).count();
        assert!(
            low > 3,
            "only {low} low-rise buildings; a city of towers is not a city"
        );
        assert!(
            mid > 3,
            "only {mid} mid-rise buildings; the 板楼 band is missing"
        );
        assert!(tall > 0, "nothing above 58 m: there is no skyline");
        // And the heights must genuinely vary, not cluster.
        let mut sorted = measured.clone();
        sorted.sort_by(|a, b| a.total_cmp(b));
        let range = sorted[sorted.len() - 1] - sorted[0];
        assert!(range > 45.0, "the whole city spans {range:.0} m of height");
        let mut buckets = [0usize; 8];
        for top in &measured {
            let bucket = (((*top - sorted[0]) / range.max(1.0)) * 8.0).clamp(0.0, 7.0) as usize;
            buckets[bucket] += 1;
        }
        assert!(
            buckets.iter().filter(|count| **count > 0).count() >= 5,
            "the height distribution is lumpy: {buckets:?}"
        );
    }

    /// The slab family must not be a family of rectangles: carved L, U and H
    /// plans and stepped end blocks have to exist in the built geometry, and the
    /// way to know is to count facade walls per slab — a carved slab has more
    /// than four.
    #[test]
    fn slab_massing_is_carved_and_stepped_not_only_rectangular() {
        let city = city();
        let mut carved = 0;
        let mut slabs = 0;
        for building in &city.buildings {
            let ring = ring_of(&building.footprint, city.frame);
            if ring.len() < 3 {
                continue;
            }
            let area = signed_area(&ring).abs();
            if massing_of(building, &ring, area, urban::CityStyle::ChineseModern) != Massing::Slab {
                continue;
            }
            slabs += 1;
            if shell::slab_variant(building.id) != shell::SlabVariant::Rectangle {
                carved += 1;
            }
        }
        assert!(slabs > 5, "only {slabs} slabs in the city");
        assert!(
            carved * 4 > slabs,
            "only {carved} of {slabs} slabs are carved or stepped; a district of pure rectangles is a trading estate"
        );
    }

    fn configured_block(frame: CityFrameInfo, id: u32, half: f32, floors: u16) -> ModernBuilding {
        let mut building: ModernBuilding = serde_json::from_value(serde_json::json!({
            "id":id,"parcelId":1,"footprint":[],"heightMetres":3.5 * f32::from(floors),
            "floors":floors,"useType":"commercial","roof":"flat","facade":"stoneCivic",
            "podiumHeightMetres":0.,"windowBays":3,"balconyBays":0,"entranceCount":1,
            "recipe":{"skin":"grid","storeyMetres":3.5,"bayMetres":3.,
            "cladding":[0.8,0.8,0.8],"tint":[0.2,0.2,0.2],"weather":0.1}
        })).unwrap();
        building.footprint = vec![
            frame.to_world(-half, -half),
            frame.to_world(-half, half),
            frame.to_world(half, half),
            frame.to_world(half, -half),
        ];
        building
    }

    #[test]
    fn skipped_podium_leaves_tower_walls_on_the_ground() {
        let frame = CityFrameInfo {
            origin: Point { x_km: 0., y_km: 0. },
            rotation_radians: 0.,
        };
        let tower = configured_block(frame, 1, 6., 12);
        let podium = configured_block(frame, 2, 12., 2);
        let buildings = [tower, podium];
        let street = vec![
            Vec2::new(10., -20.), Vec2::new(15., -20.),
            Vec2::new(15., 20.), Vec2::new(10., 20.),
        ];
        let base = |streets: &[Vec<Vec2>]| {
            let mut builder = MeshBuilder::new();
            build_among(&[], &[], &buildings, &[], &[], frame, CityStyle::ChineseModern,
                streets, &mut builder);
            let scene = builder.build();
            let walls = scene.meshes.iter().find(|m| m.material == "cnfacade").unwrap();
            walls.positions.chunks_exact(3)
                .filter(|p| p[0].abs().max(p[2].abs()) < 7.)
                .map(|p| p[1]).reduce(f32::min).unwrap()
        };
        assert_eq!(base(&[]), level::GROUND + buildings[1].height_metres);
        assert_eq!(base(&[street]), level::GROUND);
    }

    #[test]
    fn configured_facade_overflow_keeps_its_bays_and_roof_height() {
        use crate::facades::cn_grammar::{MAX_ROWS, OfficeSkin};
        let frame = CityFrameInfo {
            origin: Point { x_km: 0., y_km: 0. },
            rotation_radians: 0.,
        };
        let building = configured_block(frame, 1, 6., 3);
        let ring = ring_of(&building.footprint, frame);
        let recipe = building.recipe.as_ref().unwrap();
        let mut table = FacadeTable::new();
        let mut other = recipe.clone();
        for i in 0..MAX_ROWS {
            other.bay_metres = 4. + i as f32 * 0.01;
            assert_eq!(table.configured(&other, OfficeSkin::Grid).1, Some(i as u8));
        }
        assert_eq!(table.configured(&other, OfficeSkin::Grid).1, Some(255));
        assert_eq!(table.configured(recipe, OfficeSkin::Grid).1, None);
        let mut builder = MeshBuilder::new();
        cn_commercial::configured_shell(&building, &ring, recipe, None, &mut table, &mut builder);
        assert_eq!(builder.index_count("cnfacade"), 0);
        assert_eq!(table.len(), MAX_ROWS);
        let scene = builder.build();
        let glass = scene.meshes.iter().find(|m| m.material == "cnres.glass").unwrap();
        // Four bays on each of four edges, for each of three storeys.
        for floor in 0..building.floors {
            let base = level::GROUND + f32::from(floor) * recipe.storey_metres;
            for y in [base + 0.76, base + recipe.storey_metres - 0.44] {
                let corners = glass.positions.chunks_exact(3)
                    .filter(|p| (p[1] - y).abs() < 0.001)
                    .count();
                assert_eq!(corners, 4 * 4 * 2);
            }
        }
    }

    /// A tower over a shop podium (商住楼) starts on the podium's roof: the plan
    /// emits the pair as two buildings, and the tower is found standing on the
    /// podium rather than rising through it from the pavement.
    #[test]
    fn towers_on_podiums_start_at_the_podium_roof() {
        let city = city();
        let buildings: Vec<_> = city.buildings.iter()
            .map(|b| (b, ring_of(&b.footprint, city.frame))).collect();
        let podiums = podiums_of(
            &buildings,
            urban::CityStyle::ChineseModern,
            &mut FacadeTable::new(),
        );
        let stacked: Vec<_> = podiums.iter().flatten().collect();
        assert!(
            !stacked.is_empty(),
            "no tower stands on a podium in the city"
        );
        for (top, floors) in stacked {
            assert!(*floors >= 2, "a one-storey podium is not a podium");
            assert!(
                *top > level::GROUND + crate::facades::GROUND_STOREY_M,
                "podium roof at {top} is below the shop storey"
            );
        }
    }

    /// A city has shop storeys and non-shop ground floors. In the Chinese
    /// style the shop storey is the `cnshop/` run and a residential block's
    /// raised ground floor is its own elevation, so either family counts.
    #[test]
    fn every_building_gets_a_ground_floor() {
        let groups = built().meshes;
        let has = |names: &[&str]| {
            groups
                .iter()
                .any(|g| names.iter().any(|name| g.material.starts_with(name)))
        };
        assert!(
            has(&["ground/shop", "cnshop/"]),
            "no shop storey in the city"
        );
        assert!(
            has(&["ground/lobby", "ground/home", "cnres/"]),
            "no non-shop ground floor in the city"
        );
    }

    #[test]
    fn the_facade_palette_is_actually_drawn_from() {
        let city = city();
        let mut builder = MeshBuilder::new();
        let table = build(
            &city.blocks,
            &city.parcels,
            &city.buildings,
            &city.compounds,
            &city.fields,
            city.frame,
            urban::CityStyle::ChineseModern,
            &mut builder,
        );
        let groups = builder.build().meshes;
        let mut used: Vec<&str> = groups
            .iter()
            .filter(|g| g.material.starts_with("facade/"))
            .map(|g| g.material.as_str())
            .collect();
        used.sort_unstable();
        used.dedup();
        // A skyline of two or three facade variants is what the previous port
        // produced, and it is a large part of why it read as a blockout.  The
        // Chinese style draws its elevations from the grammar, one row each.
        let variants = used.len() + table.len();
        assert!(variants >= 30, "only {variants} facade variants used");
    }

    /// The palette is not only *available* — it is *reachable*.  A glass tile that
    /// no building can ever pick is a tile that was baked for nothing.
    #[test]
    fn both_facade_families_reach_the_city() {
        // A city big enough to have a downtown: whether a few dozen buildings
        // include a curtain wall is luck of the seed, not a property of the code.
        let city = generate_modern_chinese_city(ModernChinaSpec {
            seed: 42,
            radius_km: 1.0,
            block_size_metres: 110.0,
            ..ModernChinaSpec::default()
        });
        let mut builder = MeshBuilder::new();
        let table = build(
            &city.blocks,
            &city.parcels,
            &city.buildings,
            &city.compounds,
            &city.fields,
            city.frame,
            urban::CityStyle::ChineseModern,
            &mut builder,
        );
        let groups = builder.build().meshes;
        let (mut glazed, mut masonry) = table.glass_census();
        for group in &groups {
            let Some(index) = group.material.strip_prefix("facade/") else {
                continue;
            };
            let index: usize = index.parse().unwrap();
            if FACADE_TILES[index].glass {
                glazed += 1;
            } else {
                masonry += 1;
            }
        }
        assert!(masonry > 0, "no masonry in the city");
        assert!(
            glazed > 0,
            "no curtain wall in the city: it is not a Chinese skyline"
        );
    }

    #[test]
    fn building_geometry_never_nans() {
        for group in built().meshes {
            assert!(
                group.positions.iter().all(|value| value.is_finite()),
                "{} has a non-finite position",
                group.material
            );
            if let Some(uvs) = &group.uvs {
                assert!(uvs.iter().all(|value| value.is_finite()));
            }
            if let Some(colors) = &group.colors {
                // Either a group has no vertex colours or it has four bytes per
                // vertex.  A *partly* populated colour buffer is worse than none,
                // because a renderer that turns `vertexColors` on would read it
                // as a shorter array and misalign every vertex after the first
                // untinted one.
                assert_eq!(
                    colors.len(),
                    group.positions.len() / 3 * 4,
                    "{} has a partly populated colour buffer",
                    group.material
                );
            }
        }
    }

    /// The massing classifier has to agree with the geometry it produces, or the
    /// four forms are just four names.
    #[test]
    fn the_four_massing_forms_are_distinguishable() {
        let city = city();
        let mut tall = 0;
        let mut low = 0;
        let mut slabs = 0;
        for building in &city.buildings {
            let ring = ring_of(&building.footprint, city.frame);
            if ring.len() < 3 {
                continue;
            }
            let area = signed_area(&ring).abs();
            match massing_of(building, &ring, area, urban::CityStyle::ChineseModern) {
                Massing::CurtainTower | Massing::Tower => tall += 1,
                Massing::Slab => slabs += 1,
                Massing::LowRise => low += 1,
            }
        }
        assert!(tall > 0, "no 塔楼 in a Chinese city");
        assert!(slabs > 0, "no 板楼 in a Chinese city");
        assert!(low > 0, "no 多层 in a Chinese city");
        assert!(tall + slabs + low == city.buildings.len());
    }

    /// The Chinese shaft table draws no brick and a real palette: no building
    /// shaft in the fixture city is brick, and at least six distinct shaft tiles
    /// appear.  House walls are a separate path (`house.rs`), not a shaft.
    #[test]
    fn chinese_modern_shafts_are_never_brick_and_are_varied() {
        let style = urban::CityStyle::ChineseModern;
        let city = city();
        let mut shafts = std::collections::BTreeSet::new();
        for building in &city.buildings {
            if matches!(building.use_type, ParcelUse::Villa | ParcelUse::Farmstead) {
                continue;
            }
            let ring = ring_of(&building.footprint, city.frame);
            if ring.len() < 3 {
                continue;
            }
            let area = signed_area(&ring).abs();
            let massing = massing_of(building, &ring, area, style);
            let shaft = facade_tile_for(building, massing, style);
            assert!(
                !matches!(shaft, 22 | 23),
                "building {} has a brick shaft (tile {shaft})",
                building.id
            );
            shafts.insert(shaft);
        }
        assert!(
            shafts.len() >= 6,
            "only {} distinct shaft tiles: {shafts:?}",
            shafts.len()
        );
    }

    /// A byte-wise FNV-1a.  Spelled out rather than taken from `DefaultHasher`,
    /// whose algorithm is not promised across toolchains: a pinned hash has to
    /// mean the same thing on every machine that builds the crate.
    struct Fnv(u64);

    impl Fnv {
        fn new() -> Self {
            Self(0xcbf2_9ce4_8422_2325)
        }
        fn bytes(&mut self, bytes: &[u8]) {
            for byte in bytes {
                self.0 ^= u64::from(*byte);
                self.0 = self.0.wrapping_mul(0x0000_0100_0000_01b3);
            }
        }
        fn floats(&mut self, values: &[f32]) {
            self.bytes(&(values.len() as u64).to_le_bytes());
            for value in values {
                self.bytes(&value.to_bits().to_le_bytes());
            }
        }
    }

    /// Everything the building layer hands the renderer, hashed: each mesh group's
    /// material, flags, positions, normals, colours, UVs and indices, then each
    /// instance group.
    fn geometry_hash(geometry: &crate::mesh::SceneGeometry) -> u64 {
        let mut fnv = Fnv::new();
        for group in &geometry.meshes {
            fnv.bytes(group.material.as_bytes());
            fnv.bytes(&[
                u8::from(group.cast_shadow),
                u8::from(group.receive_shadow),
                u8::from(group.alpha_cutout),
                u8::from(group.dynamic),
            ]);
            fnv.floats(&group.positions);
            fnv.floats(&group.normals);
            match &group.colors {
                Some(colors) => {
                    fnv.bytes(&[1]);
                    fnv.bytes(&(colors.len() as u64).to_le_bytes());
                    fnv.bytes(colors);
                }
                None => fnv.bytes(&[0]),
            }
            match &group.uvs {
                Some(uvs) => {
                    fnv.bytes(&[1]);
                    fnv.floats(uvs);
                }
                None => fnv.bytes(&[0]),
            }
            for index in &group.indices {
                fnv.bytes(&index.to_le_bytes());
            }
        }
        for group in &geometry.instances {
            fnv.bytes(group.key.as_bytes());
            for instance in &group.instances {
                fnv.floats(&[
                    instance.x,
                    instance.y,
                    instance.z,
                    instance.rotation_y,
                    instance.scale_x,
                    instance.scale_y,
                    instance.scale_z,
                    instance.tint_r,
                    instance.tint_g,
                    instance.tint_b,
                ]);
            }
        }
        fnv.0
    }

    /// The pinned hash of the `WesternMixed` building layer for the fixture below.
    /// Pinned so that any change to the western geometry is noticed: a single moved
    /// vertex of a western building fails this test.  It was re-pinned when the
    /// facade designs were retuned for ChineseModern.  The designs are shared by
    /// both styles (`WesternMixed` draws the same 24 designs by index), so their
    /// window and pier fields moved the western walls too.  Splitting the two
    /// design tables would restore the old western geometry exactly.  It was
    /// re-pinned again when expressways got interchanges: the fixture's ring
    /// road now has a diamond, whose ramps take land and whose verges are left
    /// unbuilt, so the plan under the buildings changed, not the buildings.
    /// And again when the block plates were cut back along each street as
    /// drawn (mitred, so a block whose outline bends inward keeps its plate)
    /// and a street's own bends were rounded before the blocks are cut: the
    /// plates and the land they leave changed, not the buildings' rules.
    /// And again when the plates were grown and then cut by the streets'
    /// own footprints (junctions, kerb returns and closed dead ends
    /// included), so no plate edge is left showing over a footway or road.
    /// And again when the ground layers stopped lying one over another: the
    /// plots a step under the footway and the block plate a step under them,
    /// each plot's layers cut out of one another, so nothing z-fights.
    /// And again when an interchange's landings stopped leaving the local
    /// streets they close as dead ends: those are taken back to their
    /// junctions, and the blocks round them changed.
    /// And again when car parks gained real bays, paint and parked cars
    /// (`parking.rs`).
    /// And again when the cars became a fleet of generated designs, each with
    /// more parts and its own share of the street (`car/`).
    /// Updated for the shared roof planner. The western towers now place
    /// equipment on the exposed terraces and the final crown only.
    /// The revised fleet mix and saloon design changed the parked car
    /// instances included in this layer. Restoring the old fleet reproduced
    /// the previous hash with the same building geometry.
    const WESTERN_MIXED_LAYER_HASH: u64 = 12_741_608_237_024_651_077;

    #[test]
    fn western_mixed_building_layer_is_bit_identical() {
        let city = generate_modern_chinese_city(ModernChinaSpec {
            seed: 42,
            radius_km: 1.0,
            block_size_metres: 110.0,
            style: CityStyle::WesternMixed,
            ..ModernChinaSpec::default()
        });
        let mut builder = MeshBuilder::new();
        build(
            &city.blocks,
            &city.parcels,
            &city.buildings,
            &city.compounds,
            &city.fields,
            city.frame,
            CityStyle::WesternMixed,
            &mut builder,
        );
        let hash = geometry_hash(&builder.build());
        assert_eq!(
            hash, WESTERN_MIXED_LAYER_HASH,
            "the WesternMixed building layer changed"
        );
    }
}
