//! The building shell: plinth, ground floor, podium, shaft, crown, roof.
//!
//! The shell is assembled from the dimensioned facade designs — the shaft's
//! storey height *is* its design's 层高, the podium's is the podium tile's, the
//! crown's is the crown tile's — so the painted floor lines and the built floor
//! lines are the same lines by construction, and the whole elevation reads as a
//! tripartite composition: an articulated base, a shaft with strict rhythm, and
//! a stepped crown over a parapet with a coping.
//!
//! Two UV rules are load-bearing here:
//!
//! * facade walls go through [`super::facade_wall`], whose `V` datum puts a
//!   floor line on every quarter tile;
//! * `roof` is a **textured** material, so every wall and deck emitted into it
//!   carries metre UVs (`wall_uv` / `quad_uv` / `ground_uv`).  A bare quad into
//!   a textured group desyncs the optional UV layer from the vertex count and
//!   the payload fails to load.

use urban::{CityStyle, ModernBuilding, ParcelUse, RoofStyle};

use super::details;
use super::roofscape::{self, ring_extent};
use super::{
    Jitter, Massing, crown_tile_for, facade_tile_for, ground_floor_material, jitter_for,
    massing_of, podium_storeys, podium_tile_for, rule,
};
use super::{facade_wall, hash_u32, level};
use crate::facades::{GROUND_STOREY_M, design};
use crate::math::{Vec2, Vec3, inset_ring, ring_centroid, signed_area};
use crate::mesh::MeshBuilder;

/// How a slab's plan departs from a pure rectangle.  A district of pure
/// rectangles is a trading estate; a Chinese 板楼 district is L-shaped ends,
/// twin prongs and H plans, with the odd stair-tower step thrown in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SlabVariant {
    /// The plain rectangle — still the majority.
    Rectangle,
    /// One end notched away: the L-plan slab.
    CarvedL,
    /// A mid notch: two prongs on a shared base, the connected pair.
    CarvedU,
    /// A notch from each end: the H plan.
    CarvedH,
    /// The rectangle kept, but the last bays rise two to three extra storeys —
    /// 板塔结合, a point block grown out of the slab's end.
    Stepped,
}

/// Whether a building is a Chinese residential block: a 板楼 or a 点式 tower of a
/// compound or a street wall.  Its silhouette is plain, a flat roof with a low
/// parapet and one stair/lift core, so it carries none of the stepped crown,
/// cornice, string course or core bump that the western vocabulary builds.
/// Commercial and civic towers are not residential and keep theirs.
pub(crate) fn is_residential(building: &ModernBuilding, style: CityStyle) -> bool {
    style == CityStyle::ChineseModern && building.use_type == ParcelUse::Residential
}

/// The slab variant for a building id.  Roughly 60% of slabs depart from the
/// rectangle, in a fixed blend so any seed shows all of them.
pub(crate) fn slab_variant(id: u32) -> SlabVariant {
    let roll = hash_u32(id, 19, 43);
    if roll < 0.16 {
        SlabVariant::CarvedL
    } else if roll < 0.30 {
        SlabVariant::CarvedU
    } else if roll < 0.42 {
        SlabVariant::CarvedH
    } else if roll < 0.60 {
        SlabVariant::Stepped
    } else {
        SlabVariant::Rectangle
    }
}

/// Carve rectangular notches out of one long side of an (axis-aligned)
/// rectangle, as fractions of the long side, keeping the winding.
///
/// The plan generator emits exact rectangles, so the carve is built from the
/// bounding box and is guaranteed to stay inside the footprint — which is what
/// lets every placement test keep reasoning about the plan's ring.
fn carved_ring(ring: &[Vec2], notches: &[(f32, f32, f32)]) -> Vec<Vec2> {
    let Some([min_x, min_y, max_x, max_y]) = ring_extent(ring) else {
        return ring.to_vec();
    };
    let w = max_x - min_x;
    let d = max_y - min_y;
    let mut out: Vec<Vec2> = Vec::with_capacity(4 + notches.len() * 4);
    if w >= d {
        // Long axis along X: the notch cuts into the +Y side.
        let along = w;
        out.push(Vec2::new(min_x, min_y));
        out.push(Vec2::new(max_x, min_y));
        out.push(Vec2::new(max_x, max_y));
        for (t0, t1, depth) in notches.iter().rev() {
            let x1 = min_x + along * t1;
            let x0 = min_x + along * t0;
            let y_notch = max_y - d * depth;
            out.push(Vec2::new(x1, max_y));
            out.push(Vec2::new(x1, y_notch));
            out.push(Vec2::new(x0, y_notch));
            out.push(Vec2::new(x0, max_y));
        }
        out.push(Vec2::new(min_x, max_y));
    } else {
        // Long axis along Y: the notch cuts into the +X side.
        let along = d;
        out.push(Vec2::new(min_x, min_y));
        out.push(Vec2::new(max_x, min_y));
        for (t0, t1, depth) in notches {
            let y0 = min_y + along * t0;
            let y1 = min_y + along * t1;
            let x_notch = max_x - w * depth;
            out.push(Vec2::new(max_x, y0));
            out.push(Vec2::new(x_notch, y0));
            out.push(Vec2::new(x_notch, y1));
            out.push(Vec2::new(max_x, y1));
        }
        out.push(Vec2::new(max_x, max_y));
        out.push(Vec2::new(min_x, max_y));
    }
    // A carve that would fold the ring over (a notch deeper than the depth, or
    // notches that meet) produces an invalid polygon; fall back to the
    // rectangle rather than emit an inside-out building.
    if signed_area(&out).abs() < signed_area(ring).abs() * 0.45 {
        return ring.to_vec();
    }
    out
}

/// The plan a building's shell is built on, clockwise in plan.  That is its
/// footprint, or for a slab the footprint after its plan variant is carved: a
/// carved slab builds everything (plinth, ground band, shaft, parapet, roofscape,
/// balconies) on the carved ring, so the notch is a real notch and not a decal.
///
/// The ring is clockwise because every wall primitive emits `(a, b)` as a quad
/// whose face normal is the *left* of travel, and in plan `(x, z)` the left of a
/// counter-clockwise ring is its interior.  A counter-clockwise ring renders as a
/// hollow building whose near walls are culled.  `inset_ring` accepts either.
pub(crate) fn shell_outline(
    building: &ModernBuilding,
    ring: &[Vec2],
    style: CityStyle,
) -> Vec<Vec2> {
    let mut outward = ring.to_vec();
    if signed_area(&outward) > 0.0 {
        outward.reverse();
    }
    if massing_of(building, ring, signed_area(ring).abs(), style) == Massing::Slab {
        let residential = is_residential(building, style);
        let carved = carve_for(
            slab_variant(building.id),
            &outward,
            building.id,
            residential,
        );
        if carved.len() != outward.len() {
            outward = carved;
            // The carve is emitted counter-clockwise; walls need clockwise.
            if signed_area(&outward) > 0.0 {
                outward.reverse();
            }
        }
    }
    outward
}

fn carve_for(variant: SlabVariant, ring: &[Vec2], id: u32, residential: bool) -> Vec<Vec2> {
    // A notch needs a long side to cut into and enough depth to remain a slab
    // on both sides of the cut; small or awkward plans stay rectangles.
    let Some([min_x, min_y, max_x, max_y]) = ring_extent(ring) else {
        return ring.to_vec();
    };
    let (w, d) = (max_x - min_x, max_y - min_y);
    let (long, short) = if w >= d { (w, d) } else { (d, w) };
    let carvable = long > 30.0 && short > 10.0;
    match variant {
        SlabVariant::CarvedL if carvable => carved_ring(ring, &[(0.0, 0.30, 0.52)]),
        SlabVariant::CarvedU if carvable => carved_ring(ring, &[(0.36, 0.64, 0.55)]),
        SlabVariant::CarvedH if carvable => {
            carved_ring(ring, &[(0.05, 0.27, 0.50), (0.73, 0.95, 0.50)])
        }
        // A residential slab's stepped variant is a recess at one end rather than a
        // crown: the end bay steps back on one side, which takes a bay off that end.
        SlabVariant::Stepped if residential && carvable => {
            let (t0, t1) = if id.is_multiple_of(2) {
                (0.0, 0.16)
            } else {
                (0.84, 1.0)
            };
            carved_ring(ring, &[(t0, t1, 0.30)])
        }
        _ => ring.to_vec(),
    }
}

/// Build the shell of one building and return the height of its top floor, which
/// is the deck its roof sits on.  Nothing of a residential shell stands above it.
pub(crate) fn building_shell(
    building: &ModernBuilding,
    ring: &[Vec2],
    style: CityStyle,
    builder: &mut MeshBuilder,
) -> f32 {
    let centre = ring_centroid(ring);
    let area = signed_area(ring).abs();
    let perimeter: f32 = ring
        .iter()
        .enumerate()
        .map(|(index, point)| point.distance(ring[(index + 1) % ring.len()]))
        .sum();
    let mut massing = massing_of(building, ring, area, style);
    let Jitter {
        mirror,
        value: jitter_value,
    } = jitter_for(building.id);
    // Colour variation comes from the baked tiles and the material table; see
    // the note on vertex tints in `super` for why this layer writes no colours.
    let tint: Option<[f32; 3]> = None;

    let outward = shell_outline(building, ring, style);

    let shaft_index = facade_tile_for(building, massing, style);
    let shaft_material = format!("facade/{shaft_index:02}");
    let shaft_design = design(shaft_index);
    let storey = shaft_design.storey_m;
    let glass = shaft_design.cladding.is_glass();
    let residential = is_residential(building, style);
    if glass && massing == Massing::Tower {
        massing = Massing::CurtainTower;
    }
    let pitched = building.roof == RoofStyle::Terracotta
        || (building.roof == RoofStyle::Mansard && building.floors <= 6);

    // The storey arithmetic.  A ground storey of `GROUND_STOREY_M` and a whole
    // number of the shaft design's 层高 above it, so the parapet lands on a
    // floor and the tile never has to stretch.
    let upper_storeys = (building.floors as f32 - 1.0).max(1.0);
    let shaft_base = level::GROUND + GROUND_STOREY_M;
    let mut top = shaft_base + upper_storeys * storey;

    // Plinth: a skirt below the ground floor so the building meets the terrain
    // on a slope instead of hovering over it.
    for index in 0..outward.len() {
        let a = outward[index];
        let b = outward[(index + 1) % outward.len()];
        builder.wall("trim.dark", a, b, level::PLINTH, level::GROUND, None);
    }

    // --- the ground floor, as a continuous band ---------------------------
    let ground_material = ground_floor_material(building, shaft_index);
    // The shopfront band.  Its own storey height, and its own UV datum: `V` runs
    // from zero at the *head* of the ground storey downwards, so the tile — which
    // is authored as one 4.2 m bay by one 4.5 m storey at true scale — is drawn
    // exactly once with no vertical repeat.  A door in the bake is 2.1 m tall and
    // it is 2.1 m tall on the wall.
    let ground_h = GROUND_STOREY_M;
    for index in 0..outward.len() {
        let a = outward[index];
        let b = outward[(index + 1) % outward.len()];
        let length = a.distance(b);
        if length <= 1.0e-3 {
            continue;
        }
        let u1 = if mirror { -length } else { length };
        builder.quad_uv(
            ground_material,
            Vec3::from_plan(a, level::GROUND),
            Vec3::from_plan(b, level::GROUND),
            Vec3::from_plan(b, level::GROUND + ground_h),
            Vec3::from_plan(a, level::GROUND + ground_h),
            [(0.0, 1.0), (u1, 1.0), (u1, 0.0), (0.0, 0.0)],
            None,
        );
    }
    let retail = ground_material == "ground/shop";
    if area > 60.0 {
        details::retail_band(&outward, centre, building, retail, builder);
    }
    // A stone portal at the entrance of a lobby building: two piers and a head,
    // which is what makes a tower door read as an address and not as a gap.
    if ground_material == "ground/lobby" && area > 90.0 {
        entrance_portal(&outward, builder);
    }

    // --- the shaft ---------------------------------------------------------
    let tower = matches!(massing, Massing::Tower | Massing::CurtainTower);
    // A tower's shaft steps back from its podium; a slab's does not, because a
    // 板楼 with a setback is a different building.
    let podium_ring = if tower {
        inset_ring(&outward, 2.2 + (building.floors as f32 * 0.08).min(3.0))
    } else {
        outward.clone()
    };
    let mut shaft_ring = podium_ring.clone();
    // Chamfered plan: a glass tower with its corners cut is a different
    // silhouette from a box and catches a second face of light.
    if tower
        && glass
        && !residential
        && hash_u32(building.id, 71, 5) < 0.35
        && let Some(cut) = chamfer_ring(&shaft_ring, 1.8 + hash_u32(building.id, 73, 5) * 1.6)
    {
        shaft_ring = cut;
    }
    // Crown family, seeded per building: stepped ziggurat, tapered spire,
    // wide mechanical penthouse, or a blunt flat top with a heavy parapet.
    let crown_kind = {
        let roll = hash_u32(building.id, 61, 7);
        if !tower || roll < 0.32 {
            0
        } else if roll < 0.55 {
            1
        } else if roll < 0.80 {
            2
        } else {
            3
        }
    };
    let crown_stages = match crown_kind {
        // A residential tower has no crown: its shaft runs to the roof.
        _ if residential => 0.0,
        0 => {
            if tower && building.floors >= 30 {
                3.0_f32
            } else if tower {
                2.0
            } else {
                0.0
            }
        }
        1 => 4.0,
        2 => 2.0,
        _ => 1.0,
    };
    let crown_insets: &[f32] = match crown_kind {
        0 => &[1.1, 1.4, 1.1],
        1 => &[0.8, 0.9, 0.9, 0.9],
        2 => &[2.6, 2.4],
        _ => &[0.5],
    };
    let crown_index = if tower {
        crown_tile_for(shaft_index, building.id)
    } else {
        shaft_index
    };
    let crown_storey = design(crown_index).storey_m;

    // The podium: a 裙房 of two to four retail storeys, in its own material, with
    // its own shopfront band at the pavement and a deck where the shaft lands.
    let mut shaft_base_local = shaft_base;
    let mut shaft_top = top;
    if tower {
        let podium_index = podium_tile_for(shaft_index);
        let podium_storey = design(podium_index).storey_m;
        let storeys = podium_storeys(building);
        let podium_top = shaft_base + storeys * podium_storey;
        for index in 0..podium_ring.len() {
            let a = podium_ring[index];
            let b = podium_ring[(index + 1) % podium_ring.len()];
            facade_wall(
                builder,
                &format!("facade/{podium_index:02}"),
                a,
                b,
                shaft_base,
                podium_top,
                storeys,
                mirror,
                tint,
            );
        }
        // Pier relief on the podium too: a tile-clad podium with shadowed
        // pilasters is the base a glass tower needs to not float.
        details::wall_relief(
            builder,
            &format!("facade/{podium_index:02}"),
            &podium_ring,
            shaft_base,
            podium_top,
            storeys,
            mirror,
            design(podium_index),
        );
        podium_deck(&outward, &podium_ring, podium_top, builder);
        builder.ground_uv("roof", &podium_ring, podium_top, None);
        parapet(&outward, podium_top, 0.55, builder);
        // Podium roofs are working roofs: plant and a greening patch, not a lid.
        roofscape::podium_deck_props(building, &outward, &shaft_ring, podium_top, builder);

        // The shaft starts on the deck and ends a whole number of storeys below
        // the plan top, leaving the crown stages out of the shaft's count.
        shaft_base_local = podium_top;
        let total = ((top - podium_top) / storey)
            .round()
            .max(crown_stages + 3.0);
        shaft_top = podium_top + (total - crown_stages) * storey;
        top = podium_top + total * storey;
    }

    let shaft_storeys = (shaft_top - shaft_base_local) / storey;
    // Mid-shaft setback: the shaft steps in part-way up, leaving a terrace deck.
    // Only where no balconies ride the shaft ring (glass and big masonry towers).
    let mut sections: Vec<(Vec<Vec2>, f32, f32, f32)> = Vec::new();
    let mut stepped_shaft = false;
    if tower
        && !residential
        && shaft_storeys >= 14.0
        && (glass || perimeter >= 150.0)
        && hash_u32(building.id, 79, 5) < 0.55
    {
        let k = (shaft_storeys * (0.5 + hash_u32(building.id, 83, 5) * 0.25)).round();
        let upper = inset_ring(&shaft_ring, 2.0 + hash_u32(building.id, 89, 5) * 2.5);
        if k >= 6.0 && shaft_storeys - k >= 5.0 && ring_shrinks_sanely(&shaft_ring, &upper) {
            let y_mid = shaft_base_local + k * storey;
            sections.push((shaft_ring.clone(), shaft_base_local, y_mid, k));
            sections.push((upper.clone(), y_mid, shaft_top, shaft_storeys - k));
            podium_deck(&shaft_ring, &upper, y_mid, builder);
            parapet(&shaft_ring, y_mid, 1.0, builder);
            stepped_shaft = true;
        }
    }
    if !stepped_shaft {
        sections.push((
            shaft_ring.clone(),
            shaft_base_local,
            shaft_top,
            shaft_storeys,
        ));
    }
    let base_tint = builder.ambient_tint;
    if glass {
        builder.ambient_tint = Some(super::glass_tint(building.id));
    }
    for (ring_s, y0, y1, n) in &sections {
        for index in 0..ring_s.len() {
            let a = ring_s[index];
            let b = ring_s[(index + 1) % ring_s.len()];
            facade_wall(builder, &shaft_material, a, b, *y0, *y1, *n, mirror, tint);
        }
        // Real relief on the shaft walls: projecting pier strips on masonry, a
        // cluster of full-height fins on curtain wall.
        if glass {
            details::curtain_fins(
                builder,
                &shaft_material,
                ring_s,
                *y0,
                *y1,
                *n,
                mirror,
                shaft_design,
            );
        } else {
            details::wall_relief(
                builder,
                &shaft_material,
                ring_s,
                *y0,
                *y1,
                *n,
                mirror,
                shaft_design,
            );
            details::sill_courses(builder, ring_s, *y0, *y1, shaft_design);
        }
        if massing != Massing::LowRise && *n >= 8.0 && !residential {
            string_courses(ring_s, *y0, *y1, 4.0, storey, builder);
        }
    }
    builder.ambient_tint = base_tint;
    let top_ring: Vec<Vec2> = sections
        .last()
        .map(|s| s.0.clone())
        .unwrap_or_else(|| shaft_ring.clone());

    // Cornice and plinth course on masonry: the two horizontals that make a
    // wall a composed elevation instead of an extrusion.
    if !glass && !pitched {
        if !residential {
            cornice(&top_ring, shaft_top, builder);
        }
        if !tower {
            plinth_course(&outward, shaft_base, builder);
        }
    }
    // Stair/lift core bump on the back of a slab or walk-up.  A residential block
    // takes its one core on the roof instead, in the roofscape.
    if matches!(massing, Massing::Slab | Massing::LowRise)
        && !pitched
        && !residential
        && hash_u32(building.id, 97, 5) < 0.65
    {
        core_bump(
            building.id,
            &outward,
            shaft_base,
            shaft_top,
            shaft_storeys,
            &shaft_material,
            mirror,
            builder,
        );
    }

    // --- the roof ----------------------------------------------------------
    let cap_ring = top_ring.clone();
    builder.ground_uv("roof", &cap_ring, shaft_top, None);
    // A residential parapet is low and varies from building to building (0.42 to
    // 0.90 m), where the western one is a fixed course.
    let parapet_height = if residential {
        0.42 + hash_u32(building.id, 109, 5) * 0.48
    } else {
        0.55 + jitter_value * 0.2
    };
    parapet(&cap_ring, shaft_top, parapet_height, builder);
    if area > 90.0 && !pitched && (!tower || residential) {
        roofscape::roofscape(building, residential, &cap_ring, shaft_top, builder);
    }

    // --- the crown ---------------------------------------------------------
    // A residential tower is a prism to its roof, so there is no crown to build:
    // its roof props were placed on the cap above.
    if tower && !residential {
        // Setbacks and a crown in its own material.  A tower with one flat
        // top is a box; a tower with a stepped top is a skyline.
        let crown_material = format!("facade/{crown_index:02}");
        let mut stage = top_ring.clone();
        let mut stage_deck = shaft_top;
        for stage_number in 0..crown_stages as usize {
            let next = inset_ring(
                &stage,
                crown_insets[stage_number.min(crown_insets.len() - 1)],
            );
            if !ring_shrinks_sanely(&stage, &next) {
                break;
            }
            for index in 0..stage.len() {
                let a = stage[index];
                let b = stage[(index + 1) % stage.len()];
                facade_wall(
                    builder,
                    &crown_material,
                    a,
                    b,
                    stage_deck,
                    stage_deck + crown_storey,
                    1.0,
                    mirror,
                    tint,
                );
            }
            stage_deck += crown_storey;
            // The step's own deck and its shadowed fascia, so the setback reads
            // as a step rather than as a hole.
            podium_deck(&stage, &next, stage_deck, builder);
            builder.ground_uv("roof", &next, stage_deck, None);
            parapet(
                &next,
                stage_deck,
                if crown_kind == 3 { 1.1 } else { 0.62 },
                builder,
            );
            stage = next;
        }
        if crown_kind == 1 || (crown_kind == 0 && crown_stages >= 3.0) {
            // The topmost step is small, so it carries a mast and a condenser
            // rather than a full roofscape.
            roofscape::crown_mast(building.id, &stage, stage_deck, builder);
        } else {
            roofscape::roofscape(building, residential, &stage, stage_deck, builder);
        }
    }

    // --- the stepped slab end ----------------------------------------------
    // A residential slab's stepped variant is a plan recess (see `carve_for`), so
    // no block is grown above the roofline for it.
    if massing == Massing::Slab && !residential && slab_variant(building.id) == SlabVariant::Stepped
    {
        stepped_end(
            building,
            &outward,
            shaft_base,
            shaft_top,
            storey,
            &shaft_material,
            builder,
        );
    }

    // --- the balconies, the condensers and the rainwater --------------------
    let balcony_ring = if tower {
        shaft_ring.clone()
    } else {
        outward.clone()
    };
    let balcony_base = shaft_base_local;
    let has_balconies = rule::has_balconies(massing, glass) && !pitched;
    if has_balconies && perimeter < 150.0 && residential {
        // A residential block gives both long faces, the street and the courtyard,
        // to balconies, one per bay.  The condensers and the laundry are placed
        // per balcony inside that pass; the blank wall ends take the wall units.
        let fronts = front_edges(&balcony_ring, 2);
        details::residential_balconies(
            &balcony_ring,
            &fronts,
            building,
            balcony_base,
            shaft_top,
            storey,
            builder,
        );
        details::wall_ac_units(
            &balcony_ring,
            &fronts,
            building,
            balcony_base,
            shaft_top,
            storey,
            builder,
        );
    } else if has_balconies && perimeter < 150.0 {
        // **One** frontage on a slab, two on a compact tower.  A 板楼 gives its
        // whole south face over to balconies and leaves its ends blank, which is
        // both what it looks like and half the geometry: the balcony stack is
        // the single most expensive element in this module.
        let fronts = front_edges(&balcony_ring, if tower { 2 } else { 1 });
        details::balconies(
            &balcony_ring,
            &fronts,
            building,
            balcony_base,
            shaft_top,
            storey,
            builder,
        );
        // Every balcony on a Chinese residential block carries a condenser unit,
        // and the faces without balconies carry wall-mounted units on a sparser
        // rhythm.  They are what stops a slab from reading as a stack of
        // stripes, and from a distance they are most of the texture of the wall.
        details::condensers(
            &balcony_ring,
            &fronts,
            building,
            balcony_base,
            shaft_top,
            storey,
            builder,
        );
        details::wall_ac_units(
            &balcony_ring,
            &fronts,
            building,
            balcony_base,
            shaft_top,
            storey,
            builder,
        );
        // 晾衣杆 and the odd drying cage on the balcony line: half the year the
        // balcony is a laundry.
        details::drying_cages(
            &balcony_ring,
            &fronts,
            building,
            balcony_base,
            shaft_top,
            storey,
            builder,
        );
    } else if !glass && !pitched && perimeter < 150.0 {
        // Masonry without balconies still grows condensers on a wall rhythm.
        details::wall_ac_units(
            &balcony_ring,
            &[],
            building,
            balcony_base,
            shaft_top,
            storey,
            builder,
        );
    }
    // A drainpipe down one corner.  It is a single tube, and it is on every
    // building in China.
    if perimeter > 18.0 {
        details::downpipe(&outward, level::GROUND, top, building.id, builder);
    }
    if building.entrance_count > 0 && area > 90.0 {
        details::entrance_canopy(&outward, building, builder);
    }

    // --- the pitched roof, on a fully built shell ---------------------------
    // The old code returned before any wall existed, which left the pitched
    // walk-ups of the legacy city as floating pyramids.  They now get the whole
    // shell — plinth, ground band, shaft, balconies — and the roof on top.
    if pitched {
        pitched_roof(&outward, top, builder);
    }
    shaft_top
}

/// The two longest edges of a ring, which is where a Chinese block puts its
/// balconies and its entrance: the frontage, not the flanks.
pub(crate) fn front_edges(ring: &[Vec2], count: usize) -> Vec<usize> {
    let mut order: Vec<(usize, f32)> = (0..ring.len())
        .map(|index| {
            let a = ring[index];
            let b = ring[(index + 1) % ring.len()];
            (index, a.distance(b))
        })
        .collect();
    order.sort_by(|a, b| b.1.total_cmp(&a.1));
    let mut edges: Vec<usize> = order.iter().take(count).map(|(index, _)| *index).collect();
    edges.sort_unstable();
    edges
}

fn podium_deck(outer: &[Vec2], inner: &[Vec2], y: f32, builder: &mut MeshBuilder) {
    if outer.len() != inner.len() {
        return;
    }
    for index in 0..outer.len() {
        let a = outer[index];
        let b = outer[(index + 1) % outer.len()];
        let c = inner[(index + 1) % inner.len()];
        let d = inner[index];
        // The deck is `roof` — a textured material — so the quad carries the
        // world-space metre UVs `ground_uv` would give it.
        builder.quad_uv(
            "roof",
            Vec3::from_plan(a, y),
            Vec3::from_plan(d, y),
            Vec3::from_plan(c, y),
            Vec3::from_plan(b, y),
            [(a.x, a.y), (d.x, d.y), (c.x, c.y), (b.x, b.y)],
            None,
        );
        // The vertical face of the step itself.
        builder.wall("trim.dark", d, c, y - 0.20, y + 0.05, None);
    }
}

/// A projecting band at every `every`-th storey: a string course, a drip edge and
/// the shadow under it.  Cheap, and it is the one detail that gives a tall slab
/// a horizontal scale.
fn string_courses(
    ring: &[Vec2],
    base: f32,
    top: f32,
    every: f32,
    storey: f32,
    builder: &mut MeshBuilder,
) {
    let centre = ring_centroid(ring);
    let mut count = every;
    while base + count * storey < top - 1.0 {
        let y = base + count * storey;
        for index in 0..ring.len() {
            let a = ring[index];
            let b = ring[(index + 1) % ring.len()];
            if a.distance(b) < 1.5 {
                continue;
            }
            let outward = ((a + b) * 0.5 - centre).normalize();
            // A 220 mm projection: enough to throw a shadow line, not enough to
            // read as a ledge.
            let d = 0.22;
            let a_out = a + outward * d;
            let b_out = b + outward * d;
            // Top face, front face, and the shadowed underside of the overhang.
            builder.quad(
                "trim.light",
                Vec3::from_plan(a, y + 0.26),
                Vec3::from_plan(b, y + 0.26),
                Vec3::from_plan(b_out, y + 0.26),
                Vec3::from_plan(a_out, y + 0.26),
                None,
            );
            builder.wall("trim.light", b_out, a_out, y, y + 0.26, None);
            builder.wall("trim.dark", a, b, y - 0.10, y, None);
        }
        count += every;
    }
}

/// A parapet: one wall per roof edge, with a capping band on top and the shadow
/// its overhang throws on the roof deck.  The parapet walls are `roof` — a
/// textured material — so they carry metre UVs.
pub(crate) fn parapet(ring: &[Vec2], deck: f32, height: f32, builder: &mut MeshBuilder) {
    let centre = ring_centroid(ring);
    for index in 0..ring.len() {
        let a = ring[index];
        let b = ring[(index + 1) % ring.len()];
        builder.wall_uv("roof", a, b, deck, deck + height, false, None);
        // A coping that projects: 60 mm, and a drip under it.  A flush parapet
        // reads as a cut edge; an overhanging coping reads as a built one.
        let outward = ((a + b) * 0.5 - centre).normalize();
        let a_out = a + outward * 0.06;
        let b_out = b + outward * 0.06;
        builder.quad(
            "trim.light",
            Vec3::from_plan(a, deck + height),
            Vec3::from_plan(b, deck + height),
            Vec3::from_plan(b_out, deck + height),
            Vec3::from_plan(a_out, deck + height),
            None,
        );
        builder.wall(
            "trim.light",
            b_out,
            a_out,
            deck + height,
            deck + height + 0.09,
            None,
        );
        builder.wall("trim.dark", a, b, deck, deck + 0.05, None);
    }
}

fn pitched_roof(ring: &[Vec2], top: f32, builder: &mut MeshBuilder) {
    let centre = ring_centroid(ring);
    let eaves = 0.55_f32;
    // An eave overhang first: a tiled roof that stops flush with the wall has no
    // shadow line under it and reads as a paper cone.
    let eave_ring: Vec<Vec2> = ring
        .iter()
        .map(|p| centre + (*p - centre) * (1.0 + eaves / 40.0))
        .collect();
    for index in 0..ring.len() {
        let a = eave_ring[index];
        let b = eave_ring[(index + 1) % ring.len()];
        // The soffit.
        builder.quad(
            "trim.light",
            Vec3::from_plan(ring[index], top),
            Vec3::from_plan(ring[(index + 1) % ring.len()], top),
            Vec3::from_plan(b, top - 0.10),
            Vec3::from_plan(a, top - 0.10),
            None,
        );
        builder.wall("trim.light", b, a, top - 0.22, top - 0.10, None);
    }
    let rise = 1.6_f32 + 0.7;
    let apex = Vec3::new(centre.x, top + rise, centre.y);
    for index in 0..ring.len() {
        let a = eave_ring[index];
        let b = eave_ring[(index + 1) % ring.len()];
        builder.tri_flat(
            "roof",
            Vec3::from_plan(a, top - 0.10),
            Vec3::from_plan(b, top - 0.10),
            apex,
            None,
        );
    }
    // A ridge tile along the top, which is what actually catches the light on a
    // pitched roof and stops it reading as a fold.
    for index in 0..ring.len() {
        let a = ring[index];
        let b = ring[(index + 1) % ring.len()];
        let mid = (a + b) * 0.5;
        let along = (b - a).normalize();
        let half = a.distance(b) * 0.5 + 0.12;
        let r0 = mid - along * half;
        let r1 = mid + along * half;
        builder.tube(
            "trim.dark",
            Vec3::new(r0.x, top + rise - 0.06, r0.y),
            Vec3::new(r1.x, top + rise - 0.06, r1.y),
            0.14,
            0.14,
            4,
            None,
        );
    }
}

/// A stair-tower step grown out of one end of a slab: the last bays rise two to
/// three storeys above the roofline, with their own parapet, deck and tank —
/// 板塔结合, and the roofline variation that keeps a slab district from being a
/// bar chart.  The block is inset a joint's width from the slab face so the two
/// shells never z-fight where they meet.
fn stepped_end(
    building: &ModernBuilding,
    ring: &[Vec2],
    base: f32,
    slab_top: f32,
    storey: f32,
    material: &str,
    builder: &mut MeshBuilder,
) {
    let Some([min_x, min_y, max_x, max_y]) = ring_extent(ring) else {
        return;
    };
    let (w, d) = (max_x - min_x, max_y - min_y);
    if w < 30.0 || d < 8.0 {
        return;
    }
    let along_x = w >= d;
    let extra = 2.0 + (building.id % 2) as f32;
    let top = slab_top + extra * storey;
    let frac = 0.24;
    let block: Vec<Vec2> = if along_x {
        // Alternate which end grows, so steps stagger down a street.
        let (x0, x1) = if building.id % 4 < 2 {
            (min_x, min_x + w * frac)
        } else {
            (max_x - w * frac, max_x)
        };
        vec![
            Vec2::new(x0, min_y),
            Vec2::new(x1, min_y),
            Vec2::new(x1, max_y),
            Vec2::new(x0, max_y),
        ]
    } else {
        let (y0, y1) = if building.id % 4 < 2 {
            (min_y, min_y + d * frac)
        } else {
            (max_y - d * frac, max_y)
        };
        vec![
            Vec2::new(min_x, y0),
            Vec2::new(max_x, y0),
            Vec2::new(max_x, y1),
            Vec2::new(min_x, y1),
        ]
    };
    let block = inset_ring(&block, 0.07);
    let storeys = (top - base) / storey;
    for index in 0..block.len() {
        let a = block[index];
        let b = block[(index + 1) % block.len()];
        facade_wall(builder, material, a, b, base, top, storeys, false, None);
    }
    builder.ground_uv("roof", &block, top, None);
    parapet(&block, top, 0.6, builder);
    // A stepped slab end is only ever built for a building that is not residential
    // (see the caller), so its roof is not a residential one.
    roofscape::roofscape(building, false, &block, top, builder);
}

/// A stone portal at a lobby entrance: two piers and a head, placed on the
/// middle of the longest edge.  The ground bake paints the deep portal shadow;
/// this gives the shadow something to be about.
fn entrance_portal(ring: &[Vec2], builder: &mut MeshBuilder) {
    let centre = ring_centroid(ring);
    let Some(edge) = front_edges(ring, 1).first().copied() else {
        return;
    };
    let a = ring[edge];
    let b = ring[(edge + 1) % ring.len()];
    if a.distance(b) < 8.0 {
        return;
    }
    let outward = ((a + b) * 0.5 - centre).normalize();
    let along = (b - a).normalize();
    let mid = (a + b) * 0.5;
    let height = 4.3;
    let yaw = along.angle();
    // Two piers 0.7 m square, 4.5 m apart, and the head beam over them.
    for side in [-2.25_f32, 2.25] {
        let pier = mid + along * side + outward * 0.18;
        crate::mesh::box_at(
            builder,
            "trim.light",
            pier,
            level::GROUND + height * 0.5,
            0.7,
            height,
            0.55,
            yaw,
        );
    }
    let head_centre = mid + outward * 0.18;
    crate::mesh::box_at(
        builder,
        "trim.light",
        head_centre,
        level::GROUND + height + 0.30,
        5.9,
        0.60,
        0.65,
        yaw,
    );
    // The address band over the portal, in the shop-sign material so it reads as
    // the building's name board.
    let sign_y = level::GROUND + height + 0.72;
    let half = 2.6_f32;
    let s0 = head_centre - along * half;
    let s1 = head_centre + along * half;
    let so0 = s0 + outward * 0.10;
    let so1 = s1 + outward * 0.10;
    builder.quad_uv(
        "sign/shop",
        Vec3::from_plan(s0, sign_y),
        Vec3::from_plan(s1, sign_y),
        Vec3::from_plan(s1, sign_y + 0.75),
        Vec3::from_plan(s0, sign_y + 0.75),
        [
            (0.0, 0.0),
            (2.0 * half, 0.0),
            (2.0 * half, 0.75),
            (0.0, 0.75),
        ],
        None,
    );
    builder.quad(
        "trim.dark",
        Vec3::from_plan(so0, sign_y + 0.75),
        Vec3::from_plan(so1, sign_y + 0.75),
        Vec3::from_plan(so1, sign_y),
        Vec3::from_plan(so0, sign_y),
        None,
    );
}

/// Whether `inner` is a plausible inset of `outer`: same winding, still a
/// polygon with real area, and not a runaway miter.
fn ring_shrinks_sanely(outer: &[Vec2], inner: &[Vec2]) -> bool {
    if inner.len() < 3 || inner.iter().any(|p| !p.x.is_finite() || !p.y.is_finite()) {
        return false;
    }
    let a0 = signed_area(outer);
    let a1 = signed_area(inner);
    a0 * a1 > 0.0 && a1.abs() > 40.0 && a1.abs() < a0.abs() * 0.98 && a1.abs() > a0.abs() * 0.3
}

/// Cut every corner of a ring by `d`, or `None` if any edge is too short for it.
fn chamfer_ring(ring: &[Vec2], d: f32) -> Option<Vec<Vec2>> {
    let n = ring.len();
    if n < 3 {
        return None;
    }
    for i in 0..n {
        if ring[i].distance(ring[(i + 1) % n]) < d * 2.0 + 4.0 {
            return None;
        }
    }
    let mut out = Vec::with_capacity(n * 2);
    for i in 0..n {
        let prev = ring[(i + n - 1) % n];
        let next = ring[(i + 1) % n];
        let v = ring[i];
        out.push(v + (prev - v).normalize() * d);
        out.push(v + (next - v).normalize() * d);
    }
    Some(out)
}

/// A projecting cornice under the parapet: fascia, soffit shadow and a top face.
fn cornice(ring: &[Vec2], y: f32, builder: &mut MeshBuilder) {
    let centre = ring_centroid(ring);
    for index in 0..ring.len() {
        let a = ring[index];
        let b = ring[(index + 1) % ring.len()];
        if a.distance(b) < 2.0 {
            continue;
        }
        let outward = ((a + b) * 0.5 - centre).normalize();
        let d = 0.38;
        let (ao, bo) = (a + outward * d, b + outward * d);
        builder.wall("trim.dark", a, b, y - 0.62, y - 0.50, None);
        builder.wall("trim.light", bo, ao, y - 0.50, y, None);
        builder.quad(
            "trim.light",
            Vec3::from_plan(a, y),
            Vec3::from_plan(b, y),
            Vec3::from_plan(bo, y),
            Vec3::from_plan(ao, y),
            None,
        );
    }
}

/// A shallow projecting course at the head of the ground storey.
fn plinth_course(ring: &[Vec2], y: f32, builder: &mut MeshBuilder) {
    let centre = ring_centroid(ring);
    for index in 0..ring.len() {
        let a = ring[index];
        let b = ring[(index + 1) % ring.len()];
        if a.distance(b) < 2.0 {
            continue;
        }
        let outward = ((a + b) * 0.5 - centre).normalize();
        let d = 0.16;
        let (ao, bo) = (a + outward * d, b + outward * d);
        builder.wall("trim.light", bo, ao, y - 0.05, y + 0.32, None);
        builder.quad(
            "trim.light",
            Vec3::from_plan(a, y + 0.32),
            Vec3::from_plan(b, y + 0.32),
            Vec3::from_plan(bo, y + 0.32),
            Vec3::from_plan(ao, y + 0.32),
            None,
        );
    }
}

/// A stair/lift core: a full-height box projecting from a back wall and running
/// on above the roof as a lift overrun.
fn core_bump(
    id: u32,
    ring: &[Vec2],
    base: f32,
    top: f32,
    storeys: f32,
    material: &str,
    mirror: bool,
    builder: &mut MeshBuilder,
) {
    let n = ring.len();
    let front = front_edges(ring, 1);
    let mut best: Option<(usize, f32)> = None;
    for i in 0..n {
        if front.contains(&i) {
            continue;
        }
        let len = ring[i].distance(ring[(i + 1) % n]);
        if len > 12.0 && best.is_none_or(|(_, l)| len > l) {
            best = Some((i, len));
        }
    }
    let Some((i, len)) = best else { return };
    let a = ring[i];
    let b = ring[(i + 1) % n];
    let dir = (b - a).normalize();
    let out = dir.left_normal();
    let w = 3.6 + hash_u32(id, 101, 5) * 1.8;
    let t = 0.25 + hash_u32(id, 103, 5) * 0.5;
    let e0 = a + dir * (len * t);
    let e1 = e0 + dir * w;
    let depth = 1.5;
    let (p0, p1) = (e0 + out * depth, e1 + out * depth);
    let head = top + 2.8;
    for (u, v) in [(e0, p0), (p0, p1), (p1, e1)] {
        facade_wall(builder, material, u, v, base, top, storeys, mirror, None);
        builder.wall("wall.render", u, v, top, head, None);
    }
    builder.ground_uv("roof", &[e0, p0, p1, e1], head, None);
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;
    use crate::buildings::ring_of;
    use crate::mesh::{MeshBuilder, MeshGroup};
    use urban::{ModernChinaSpec, generate_modern_chinese_city};

    fn city() -> urban::ModernCity {
        generate_modern_chinese_city(ModernChinaSpec {
            seed: 42,
            radius_km: 1.0,
            block_size_metres: 110.0,
            ..ModernChinaSpec::default()
        })
    }

    /// Each building of the given kind, built on its own: its id, the top floor
    /// `building_shell` returned, and the groups it emitted.
    fn shells(
        city: &urban::ModernCity,
        keep: impl Fn(&ModernBuilding) -> bool,
    ) -> Vec<(u32, f32, Vec<MeshGroup>)> {
        let mut out = Vec::new();
        for building in &city.buildings {
            if !keep(building) {
                continue;
            }
            let ring = ring_of(&building.footprint, city.frame);
            if ring.len() < 3 {
                continue;
            }
            let mut builder = MeshBuilder::new();
            let top = building_shell(building, &ring, CityStyle::ChineseModern, &mut builder);
            out.push((building.id, top, builder.build().meshes));
        }
        out
    }

    /// A residential block has no stepped crown.  Crown walls are facade material
    /// set back above the shaft, so any facade vertex above the top floor the shell
    /// returns is a crown, a stepped slab end or a setback.
    #[test]
    fn residential_blocks_have_no_crown_above_their_top_floor() {
        let city = city();
        let blocks = shells(&city, |b| is_residential(b, CityStyle::ChineseModern));
        assert!(
            blocks.len() > 100,
            "only {} residential blocks",
            blocks.len()
        );
        for (id, top, groups) in &blocks {
            for group in groups.iter().filter(|g| g.material.starts_with("facade/")) {
                for chunk in group.positions.chunks_exact(3) {
                    assert!(
                        chunk[1] <= top + 1.0e-3,
                        "building {id} has a {} vertex {:.2} m above its top floor",
                        group.material,
                        chunk[1] - top
                    );
                }
            }
        }
    }

    /// The gate is residential only.  A commercial tower keeps its stepped crown,
    /// so a facade vertex does stand above the top floor the shell returns for at
    /// least one of them.
    #[test]
    fn commercial_towers_keep_their_crowns() {
        let city = city();
        let towers = shells(&city, |b| {
            b.use_type == ParcelUse::Commercial && b.floors >= 20
        });
        assert!(!towers.is_empty(), "no commercial towers in the fixture");
        let crowned = towers.iter().any(|(_, top, groups)| {
            groups
                .iter()
                .filter(|g| g.material.starts_with("facade/"))
                .any(|g| {
                    g.positions
                        .chunks_exact(3)
                        .any(|chunk| chunk[1] > top + 0.5)
                })
        });
        assert!(crowned, "no commercial tower kept a crown");
    }

    /// A residential roof is a flat deck with a low parapet, and the parapets
    /// vary: the crest of each roof stands 0.42 to 0.90 m above the deck, and the
    /// fixture shows many heights rather than one course.
    #[test]
    fn residential_roofs_are_flat_with_a_low_and_varied_parapet() {
        let city = city();
        let blocks = shells(&city, |b| is_residential(b, CityStyle::ChineseModern));
        let mut heights = BTreeSet::new();
        for (id, top, groups) in &blocks {
            let crest = groups
                .iter()
                .filter(|g| g.material == "roof")
                .flat_map(|g| g.positions.chunks_exact(3).map(|c| c[1]))
                .filter(|y| *y > top + 0.01)
                .fold(f32::MIN, f32::max);
            assert!(
                crest > f32::MIN,
                "building {id} has no parapet above its deck"
            );
            let height = crest - top;
            assert!(
                (0.42 - 1.0e-3..=0.90 + 1.0e-3).contains(&height),
                "building {id} has a {height:.3} m parapet"
            );
            heights.insert((height * 100.0).round() as i32);
        }
        assert!(
            heights.len() >= 5,
            "only {} distinct parapet heights: {heights:?}",
            heights.len()
        );
    }
}
