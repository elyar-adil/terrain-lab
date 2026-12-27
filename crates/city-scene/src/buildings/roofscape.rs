//! Place roof equipment in a shared floor plan, measured along the building.
//! Reserve space before emitting geometry so stair doors, heaters, plant and
//! the parapet remain clear even on a narrow, notched or rotated roof.

use urban::ModernBuilding;

use super::cn_kit::{Frame, SUN_PLAN, face};
use super::hash_u32;
use crate::math::{Rng, Vec2, Vec3, point_in_ring};
use crate::mesh::{MeshBuilder, box_at};

#[derive(Clone, Copy)]
struct Rect {
    centre: Vec2,
    half: Vec2,
}

impl Rect {
    // Separating axes of a segment and a rectangle. This catches a notch
    // passing through a footprint even if all four corners lie on the roof.
    fn touches(self, a: Vec2, b: Vec2) -> bool {
        let mid = (a + b) * 0.5 - self.centre;
        let d = (b - a) * 0.5;
        mid.x.abs() <= self.half.x + d.x.abs()
            && mid.y.abs() <= self.half.y + d.y.abs()
            && mid.cross(d).abs() <= self.half.x * d.y.abs() + self.half.y * d.x.abs()
    }
}

pub(super) struct RoofLayout {
    frame: Frame,
    ring: Vec<Vec2>,
    occupied: Vec<Rect>,
}

impl RoofLayout {
    pub(super) fn new(ring: &[Vec2], frame: Option<&Frame>) -> Option<Self> {
        let frame = if let Some(frame) = frame {
            *frame
        } else {
            let i = *super::shell::front_edges(ring, 1).first()?;
            let ea = (ring[(i + 1) % ring.len()] - ring[i]).normalize();
            let mut eb = ea.left_normal();
            if eb.dot(SUN_PLAN) > 0.0 {
                eb = -eb;
            }
            let local: Vec<_> = ring
                .iter()
                .map(|p| Vec2::new(p.dot(ea), p.dot(eb)))
                .collect();
            let [x0, z0, x1, z1] = ring_extent(&local)?;
            Frame {
                o: ea * x0 + eb * z0,
                ea,
                eb,
                len: x1 - x0,
                depth: z1 - z0,
            }
        };
        let ring = ring
            .iter()
            .map(|p| {
                let d = *p - frame.o;
                Vec2::new(d.dot(frame.ea), d.dot(frame.eb))
            })
            .collect();
        Some(Self {
            frame,
            ring,
            occupied: Vec::new(),
        })
    }

    fn at(&self, p: Vec2) -> Vec2 {
        self.frame.at(p.x, p.y)
    }

    /// Local metres. Keep at least 30 cm from the parapet, and clearance
    /// between separate pieces of equipment, including access to fittings.
    pub(super) fn reserve(&mut self, centre: Vec2, width: f32, depth: f32) -> bool {
        let half = Vec2::new(width * 0.5, depth * 0.5);
        if self.occupied.iter().any(|r| {
            (centre.x - r.centre.x).abs() < half.x + r.half.x + 0.25
                && (centre.y - r.centre.y).abs() < half.y + r.half.y + 0.25
        }) {
            return false;
        }
        let bounds = Rect {
            centre,
            half: half + Vec2::new(0.32, 0.32),
        };
        if !point_in_ring(centre, &self.ring)
            || (0..self.ring.len())
                .any(|i| bounds.touches(self.ring[i], self.ring[(i + 1) % self.ring.len()]))
        {
            return false;
        }
        self.occupied.push(Rect { centre, half });
        true
    }

    pub(super) fn exclude(&mut self, frame: Frame) {
        let d = frame.at(frame.len * 0.5, frame.depth * 0.5) - self.frame.o;
        self.occupied.push(Rect {
            centre: Vec2::new(d.dot(self.frame.ea), d.dot(self.frame.eb)),
            half: Vec2::new(frame.len * 0.5, frame.depth * 0.5),
        });
    }

    fn place(&mut self, rng: &mut Rng, width: f32, depth: f32) -> Option<Vec2> {
        let x = width * 0.5 + 0.35;
        let z = depth * 0.5 + 0.35;
        if self.frame.len < 2.0 * x || self.frame.depth < 2.0 * z {
            return None;
        }
        for _ in 0..18 {
            let p = Vec2::new(
                rng.range(x, self.frame.len - x),
                rng.range(z, self.frame.depth - z),
            );
            if self.reserve(p, width, depth) {
                return Some(self.at(p));
            }
        }
        None
    }
}

pub fn roofscape(
    building: &ModernBuilding,
    residential: bool,
    ring: &[Vec2],
    deck: f32,
    builder: &mut MeshBuilder,
) {
    if let Some(mut layout) = RoofLayout::new(ring, None) {
        layout.populate(building, residential, deck, builder);
    }
}

impl RoofLayout {
    pub(super) fn populate(
        &mut self,
        building: &ModernBuilding,
        residential: bool,
        deck: f32,
        builder: &mut MeshBuilder,
    ) {
        let mut rng = Rng::new(building.id ^ 0x9e37_79b9);
        let angle = self.frame.ea.angle();
        let (width, depth) = (self.frame.len, self.frame.depth);
        let village = building.use_type == urban::ParcelUse::Village;
        // A crown with a machine room already owns the core.
        if self.occupied.is_empty() {
            let w = rng.range(3.2, 4.8);
            let d = rng.range(2.6, 3.4);
            let preferred = Vec2::new(
                width * (0.25 + 0.5 * hash_u32(building.id, 127, 5)),
                depth * 0.58,
            );
            for k in [1.0, 0.8, 0.65] {
                let (w, d) = (w * k, d * k);
                // Include the door landing on the sunny side.
                let (rw, rd) = (w + 0.4, d + 1.6);
                let point = if self.reserve(preferred, rw, rd) {
                    Some(self.at(preferred))
                } else {
                    self.place(&mut rng, rw, rd)
                };
                let Some(point) = point else { continue };
                let head = point + self.frame.eb * 0.6;
                let height = rng.range(2.5, 3.7);
                box_at(
                    builder,
                    "trim.light",
                    head,
                    deck + height * 0.5,
                    w,
                    height,
                    d,
                    angle,
                );
                box_at(
                    builder,
                    "trim.dark",
                    head,
                    deck + height + 0.10,
                    w + 0.4,
                    0.20,
                    d + 0.4,
                    angle,
                );
                let door = head - self.frame.eb * (d * 0.5 + 0.025);
                box_at(
                    builder,
                    "trim.dark",
                    door,
                    deck + 1.05,
                    0.95,
                    2.10,
                    0.06,
                    angle,
                );
                let pad = door - self.frame.eb * 0.61;
                patch(builder, self.frame, pad, deck, 1.4, 1.2, false);
                break;
            }
        }
        if village && rng.chance(0.5) {
            let (w, d) = (width * rng.range(0.3, 0.55), depth * 0.62);
            if let Some(p) = self.place(&mut rng, w, d) {
                let h = rng.range(2.4, 2.8);
                let mat = if rng.chance(0.6) {
                    "roof.steel"
                } else {
                    "trim.light"
                };
                box_at(builder, mat, p, deck + h * 0.5, w, h, d, angle);
            }
        } else if !residential
            && building.floors >= 6
            && let Some(p) = self.place(&mut rng, 2., 1.8)
        {
            let h = rng.range(1.7, 2.6);
            box_at(builder, "trim.light", p, deck + h * 0.5, 2., h, 1.8, angle);
        }

        condenser_bank(self, &mut rng, deck, builder);
        if rng.chance(0.78)
            && let Some(p) = self.place(&mut rng, 1.35, 0.6)
        {
            for (dx, h) in [(-0.37, 1.1), (0.37, 1.5)] {
                let at = p + self.frame.ea * dx;
                box_at(
                    builder,
                    "trim.light",
                    at,
                    deck + (h - 0.2) * 0.5,
                    0.42,
                    h - 0.2,
                    0.42,
                    angle,
                );
                box_at(
                    builder,
                    "trim.dark",
                    at,
                    deck + h - 0.13,
                    0.35,
                    0.14,
                    0.35,
                    angle,
                );
                box_at(
                    builder,
                    "metal.ac",
                    at,
                    deck + h - 0.03,
                    0.56,
                    0.06,
                    0.56,
                    angle,
                );
            }
        }
        // A clear footprint for stays, including the whip cross-arm.
        if building.floors >= 8 && rng.chance(0.55) {
            let guys = building.floors >= 14;
            let size = if guys { 4.6 } else { 1.2 };
            if let Some(at) = self.place(&mut rng, size, size) {
                mast(building.id, at, deck, rng.range(4., 8.), guys, builder);
            }
        }
        if building.floors > 5 && rng.chance(0.35) {
            let count = 2 + rng.int(3);
            if let Some(at) = self.place(&mut rng, 1.1 * count as f32, 1.8) {
                panels(self.frame, at, count, deck, builder);
            }
        }
        if rng.chance(if residential { 0.72 } else { 0.36 }) {
            let count = 1 + rng.int(2);
            if let Some(p) = self.place(&mut rng, 1.85 * count as f32, 1.7) {
                for i in 0..count {
                    let x = 1.85 * (i as f32 - (count - 1) as f32 * 0.5);
                    water_tank(&mut rng, p + self.frame.ea * x, deck, builder);
                }
            }
        }
        if building.floors <= 8
            && residential
            && let Some(at) = self.place(&mut rng, 2.3, 0.4)
        {
            let h = deck + rng.range(1.5, 2.1);
            let a = at - self.frame.ea;
            let b = at + self.frame.ea;
            for p in [a, b] {
                builder.tube(
                    "trim.dark",
                    Vec3::from_plan(p, deck),
                    Vec3::from_plan(p, h),
                    0.032,
                    0.025,
                    4,
                    None,
                );
            }
            builder.tube(
                "trim.dark",
                Vec3::from_plan(a, h),
                Vec3::from_plan(b, h),
                0.025,
                0.025,
                4,
                None,
            );
        }
        if rng.chance(0.3)
            && let Some(p) = self.place(&mut rng, 1.4, 1.4)
        {
            let h = deck + rng.range(0.9, 1.6);
            let top = Vec3::from_plan(p, h);
            builder.tube(
                "trim.dark",
                Vec3::from_plan(p, deck),
                top,
                0.05,
                0.04,
                5,
                None,
            );
            builder.tube(
                "metal.ac",
                top,
                Vec3::from_plan(p - self.frame.eb * 0.26, h + 0.23),
                0.08,
                0.36,
                10,
                None,
            );
        }
        if rng.chance(0.35)
            && let Some(at) = self.place(&mut rng, 4., 2.4)
        {
            patch(builder, self.frame, at, deck, 4., 2.4, true);
        }
    }
}

fn patch(
    builder: &mut MeshBuilder,
    frame: Frame,
    centre: Vec2,
    deck: f32,
    w: f32,
    d: f32,
    green: bool,
) {
    let a = frame.ea * (w * 0.5);
    let b = frame.eb * (d * 0.5);
    let ring = [
        centre - a - b,
        centre + a - b,
        centre + a + b,
        centre - a + b,
    ];
    if green {
        builder.ground_uv("parcel.green", &ring, deck + 0.14, None);
        for i in 0..4 {
            let (p, q) = (ring[i], ring[(i + 1) % 4]);
            box_at(
                builder,
                "trim.dark",
                (p + q) * 0.5,
                deck + 0.09,
                p.distance(q),
                0.18,
                0.06,
                (q - p).angle(),
            );
        }
    } else {
        builder.ground_uv("parcel.paving", &ring, deck + 0.02, None);
    }
}

/// Tilt the collector towards the sunny side. A single shallow frame carries
/// separated blue modules, two horizontal bearers and front and rear feet.
fn panels(frame: Frame, centre: Vec2, count: u32, deck: f32, builder: &mut MeshBuilder) {
    let width = 1.1 * count as f32;
    let angle = frame.ea.angle();
    for sign in [-1., 1.] {
        let z = 0.70 * sign;
        let h = 0.64 + z * 0.45;
        let p = centre + frame.eb * z;
        box_at(
            builder,
            "metal.ac",
            p,
            deck + h - 0.04,
            width,
            0.08,
            0.08,
            angle,
        );
        for side in [-1., 1.] {
            let foot = p + frame.ea * (side * (width * 0.5 - 0.2));
            box_at(
                builder,
                "trim.dark",
                foot,
                deck + (h - 0.08) * 0.5,
                0.07,
                h - 0.08,
                0.07,
                angle,
            );
        }
    }
    let at = |x: f32, z: f32, lift: f32| {
        Vec3::from_plan(
            centre + frame.ea * x + frame.eb * z,
            deck + 0.64 + z * 0.45 + lift,
        )
    };
    let up = Vec3::new(0., 1., 0.);
    let panel = |x0, x1, z: f32, l| [at(x0, -z, l), at(x1, -z, l), at(x1, z, l), at(x0, z, l)];
    face(
        builder,
        "metal.ac",
        panel(-width * 0.5, width * 0.5, 0.88, 0.),
        up,
        None,
        None,
    );
    for i in 0..count {
        let x = i as f32 * 1.1 - width * 0.5;
        face(
            builder,
            "solar.tubes",
            panel(x + 0.025, x + 1.075, 0.85, 0.015),
            up,
            None,
            None,
        );
    }
}

/// The tank is a closed drum. Smooth radial normals carry the highlight
/// between panels, with a rolled shoulder and a flat access lid.
fn water_tank(rng: &mut Rng, point: Vec2, deck: f32, builder: &mut MeshBuilder) {
    let leg = rng.range(0.45, 0.8);
    let radius = rng.range(0.58, 0.79);
    let drum = rng.range(1., 1.7);
    let base = deck + leg;
    let top = base + drum;
    for dx in [-0.34, 0.34] {
        for dz in [-0.34, 0.34] {
            let p = point + Vec2::new(dx, dz);
            builder.tube(
                "trim.dark",
                Vec3::from_plan(p, deck),
                Vec3::from_plan(p, base),
                0.05,
                0.05,
                4,
                None,
            );
        }
    }
    let normal = |i: usize| {
        let (s, c) = (i as f32 * std::f32::consts::TAU / 12.).sin_cos();
        Vec3::new(c, 0., s)
    };
    let base = Vec3::from_plan(point, base);
    let top = Vec3::from_plan(point, top);
    for i in 0..12 {
        let (a, b) = (normal(i), normal((i + 1) % 12));
        let (lo_a, lo_b) = (base + a * radius, base + b * radius);
        let (hi_a, hi_b) = (top + a * radius, top + b * radius);
        let crown = top + Vec3::new(0., 0.1, 0.);
        let (cap_a, cap_b) = (crown + a * (radius * 0.87), crown + b * (radius * 0.87));
        builder.quad_shaded("metal.ac", (lo_a, a), (hi_a, a), (hi_b, b), (lo_b, b), None);
        builder.quad("metal.ac", hi_a, cap_a, cap_b, hi_b, None);
        builder.tri_flat("metal.ac", crown, cap_b, cap_a, None);
        builder.tri_flat("metal.ac", base, lo_a, lo_b, None);
    }
}

/// An antenna mast with a cross-arm, three whips and — on tall buildings — three
/// guy wires back to the deck.  The wires are what a real mast has and what keeps
/// it from reading as a flagpole.
fn mast(id: u32, point: Vec2, deck: f32, height: f32, guys: bool, builder: &mut MeshBuilder) {
    builder.tube(
        "trim.dark",
        Vec3::new(point.x, deck, point.y),
        Vec3::new(point.x, deck + height, point.y),
        0.085,
        0.035,
        5,
        None,
    );
    let arm = deck + height * 0.72;
    builder.tube(
        "trim.dark",
        Vec3::new(point.x - 0.55, arm, point.y),
        Vec3::new(point.x + 0.55, arm, point.y),
        0.030,
        0.030,
        4,
        None,
    );
    for offset in [-0.35_f32, 0.0, 0.35] {
        builder.tube(
            "trim.dark",
            Vec3::new(point.x + offset, arm, point.y),
            Vec3::new(point.x + offset, arm + 0.9, point.y),
            0.018,
            0.012,
            3,
            None,
        );
    }
    if guys {
        // Three anchors 120° apart at 2.2 m radius; the wires are hair-thin
        // tubes because anything thicker reads as rope from the street.
        let mut seed = id;
        for index in 0..3 {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let angle = (index as f32) * std::f32::consts::TAU / 3.0 + (seed % 97) as f32 * 0.01;
            let anchor = point + Vec2::new(angle.cos(), angle.sin()) * 2.2;
            builder.tube(
                "trim.dark",
                Vec3::new(point.x, deck + height * 0.92, point.y),
                Vec3::new(anchor.x, deck, anchor.y),
                0.014,
                0.010,
                3,
                None,
            );
        }
    }
}

/// Units share a level service plinth. Try both long parapets, keeping the
/// whole row clear of stair rooms and any notches in the building outline.
fn condenser_bank(layout: &mut RoofLayout, rng: &mut Rng, deck: f32, builder: &mut MeshBuilder) {
    let frame = layout.frame;
    let angle = frame.ea.angle();
    let t = rng.range(0.2, 0.8);
    for count in (2..=3 + rng.int(3)).rev() {
        let width = count as f32 * 1.1;
        if width > frame.len - 1. {
            continue;
        }
        let x = width * 0.5 + (frame.len - width) * t;
        for side in [1., -1.] {
            let z = frame.depth * 0.5 + side * (frame.depth * 0.5 - 0.98);
            let at = Vec2::new(x, z);
            if !layout.reserve(at, width, 0.65) {
                continue;
            }
            let p = layout.at(at);
            box_at(
                builder,
                "trim.dark",
                p,
                deck + 0.07,
                width,
                0.14,
                0.58,
                angle,
            );
            for k in 0..count {
                let centre = p + frame.ea * (1.1 * (k as f32 + 0.5) - width * 0.5);
                box_at(
                    builder,
                    "metal.ac",
                    centre,
                    deck + 0.56,
                    0.92,
                    0.84,
                    0.48,
                    angle,
                );
                super::cn_kit::fan_grille(
                    builder,
                    centre - frame.eb * (side * 0.248),
                    deck + 0.56,
                    -frame.eb * side,
                    0.31,
                );
            }
            return;
        }
    }
}

/// Place equipment on the exposed podium terrace. Excluding the footprint
/// of the shaft also prevents equipment from protruding through its walls.
pub fn podium_deck_props(
    building: &ModernBuilding,
    outer: &[Vec2],
    shaft: &[Vec2],
    deck: f32,
    builder: &mut MeshBuilder,
) {
    let Some(mut layout) = RoofLayout::new(outer, None) else {
        return;
    };
    let frame = layout.frame;
    let local: Vec<_> = shaft
        .iter()
        .map(|p| {
            let d = *p - frame.o;
            Vec2::new(d.dot(frame.ea), d.dot(frame.eb))
        })
        .collect();
    let Some([x0, z0, x1, z1]) = ring_extent(&local) else {
        return;
    };
    layout.occupied.push(Rect {
        centre: Vec2::new((x0 + x1) * 0.5, (z0 + z1) * 0.5),
        half: Vec2::new((x1 - x0) * 0.5, (z1 - z0) * 0.5),
    });
    let mut rng = Rng::new(building.id ^ 0x51f3_1e0d);
    condenser_bank(&mut layout, &mut rng, deck, builder);
    if let Some(at) = layout.place(&mut rng, 4., 1.4) {
        patch(builder, frame, at, deck, 4., 1.4, true);
    }
}

pub fn crown_mast(id: u32, ring: &[Vec2], deck: f32, builder: &mut MeshBuilder) {
    let Some(mut layout) = RoofLayout::new(ring, None) else {
        return;
    };
    let mid = Vec2::new(layout.frame.len, layout.frame.depth) * 0.5;
    if layout.reserve(mid, 1.2, 1.2) {
        mast(id, layout.at(mid), deck, 5.5, false, builder);
    }
    let mut rng = Rng::new(id ^ 0x1f2e_3d4c);
    condenser_bank(&mut layout, &mut rng, deck, builder);
}

pub(crate) fn ring_extent(ring: &[Vec2]) -> Option<[f32; 4]> {
    if ring.len() < 3 {
        return None;
    }
    let mut extent = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
    for point in ring {
        extent[0] = extent[0].min(point.x);
        extent[1] = extent[1].min(point.y);
        extent[2] = extent[2].max(point.x);
        extent[3] = extent[3].max(point.y);
    }
    Some(extent)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::buildings::shell::is_residential;
    use crate::buildings::{level, ring_of};
    use crate::facades::{GROUND_STOREY_M, STOREY_M};
    use crate::math::signed_area;
    use crate::mesh::MeshBuilder;
    use urban::{ModernChinaSpec, generate_modern_chinese_city};

    fn city() -> urban::ModernCity {
        generate_modern_chinese_city(ModernChinaSpec {
            seed: 42,
            radius_km: 0.5,
            block_size_metres: 110.0,
            ..ModernChinaSpec::default()
        })
    }

    #[test]
    fn a_notch_cannot_cross_equipment_even_when_its_corners_fit() {
        let frame = Frame {
            o: Vec2::new(-130.0, 570.0),
            ea: Vec2::new(0.8, -0.6),
            eb: Vec2::new(0.6, 0.8),
            len: 24.0,
            depth: 14.0,
        };
        let notch = super::super::cn_kit::Notch {
            x0: 6.0,
            x1: 7.0,
            depth: 4.0,
        };
        let ring = super::super::cn_kit::notched_plan(&frame, &[notch], &[]);
        let mut layout = RoofLayout::new(&ring, Some(&frame)).unwrap();
        // The centre and four corners are inside, but the light well
        // crosses the left side of the proposed bank.
        assert!(!layout.reserve(Vec2::new(8., 2.), 5., 1.));
        assert!(layout.reserve(Vec2::new(8., 5.), 5., 1.));
        assert!(!layout.reserve(Vec2::new(11.1, 5.), 1., 1.));
        assert!(layout.reserve(Vec2::new(11.4, 5.), 1., 1.));
        assert!(!layout.reserve(Vec2::new(17., 0.7), 1., 1.));
    }

    #[test]
    fn mirrored_roofs_keep_the_collector_facing_the_sun() {
        for sign in [-1.0, 1.0] {
            let f = Frame {
                o: Vec2::ZERO,
                ea: Vec2::new(0.8, -0.6) * sign,
                eb: Vec2::new(0.6, 0.8),
                len: 22.0,
                depth: 12.0,
            };
            let mut builder = MeshBuilder::new();
            panels(f, f.at(4., 4.), 3, 20., &mut builder);
            let geo = builder.build();
            let panel = geo
                .meshes
                .iter()
                .find(|g| g.material == "solar.tubes")
                .unwrap();
            assert_eq!(panel.indices.len(), 18);
            for n in panel.normals.chunks_exact(3) {
                assert!(Vec2::new(n[0], n[2]).dot(SUN_PLAN) > 0.3 && n[1] > 0.8);
            }
            let feet = geo
                .meshes
                .iter()
                .find(|g| g.material == "trim.dark")
                .unwrap();
            let low = feet
                .positions
                .chunks_exact(3)
                .map(|p| p[1])
                .fold(f32::MAX, f32::min);
            assert!((low - 20.).abs() < 1e-4);
        }
    }

    #[test]
    fn tower_plant_stays_on_the_exposed_terrace() {
        let rect = |a: f32, b: f32| {
            vec![
                Vec2::new(a, a),
                Vec2::new(24. - a, a),
                Vec2::new(24. - a, b),
                Vec2::new(a, b),
            ]
        };
        let (outer, shaft) = (rect(0., 18.), rect(3., 15.));
        let city = city();
        let mut builder = MeshBuilder::new();
        podium_deck_props(&city.buildings[0], &outer, &shaft, 8., &mut builder);
        let geo = builder.build();
        assert!(!geo.meshes.is_empty());
        for mesh in geo.meshes {
            for v in mesh.positions.chunks_exact(3) {
                let p = Vec2::new(v[0], v[2]);
                assert!(point_in_ring(p, &outer) && !point_in_ring(p, &shaft));
            }
        }
    }

    /// The roofscape, asserted on the built geometry.  A Chinese roof is never
    /// empty, and a city whose roofs are bare lids reads as a blockout no matter
    /// how the walls are textured.
    #[test]
    fn a_city_has_water_tanks_stair_houses_and_masts() {
        let city = city();
        let mut builder = MeshBuilder::new();
        crate::buildings::build(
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
        let highest_roof = groups
            .iter()
            .filter(|group| group.material == "roof")
            .flat_map(|group| group.positions.chunks_exact(3).map(|c| c[1]))
            .fold(f32::MIN, f32::max);
        assert!(highest_roof > 20.0, "the city has no roof to speak of");

        // The stair head house and the lift overrun are pale masses above the
        // deck; the water tanks and the condensers are stainless; the masts are
        // dark and thin.  Each is asserted above *its own building's* roofline,
        // because a prop at roof height is a prop that fell off.  (Measured per
        // building, not against the tallest roof in the city: a stepped crown's
        // top deck carries a mast by design, so the tallest roof need not carry
        // a stair house.)
        let mut above = [0_usize; 3];
        let materials = ["trim.light", "metal.ac", "trim.dark"];
        for building in &city.buildings {
            let ring = ring_of(&building.footprint, city.frame);
            if ring.len() < 3 || signed_area(&ring).abs() < 90.0 {
                continue;
            }
            let mut outward = ring.clone();
            if signed_area(&outward) < 0.0 {
                outward.reverse();
            }
            let upper_storeys = (building.floors as f32 - 1.0).max(1.0);
            let deck = level::GROUND + GROUND_STOREY_M + upper_storeys * STOREY_M;
            let mut single = MeshBuilder::new();
            let residential = is_residential(building, urban::CityStyle::ChineseModern);
            roofscape(building, residential, &outward, deck, &mut single);
            for group in single.build().meshes {
                if let Some(slot) = materials.iter().position(|m| *m == group.material) {
                    above[slot] += group
                        .positions
                        .chunks_exact(3)
                        .filter(|c| c[1] > deck + 0.8)
                        .count();
                }
            }
        }
        for (slot, label) in ["stair head house", "water tank / condenser", "antenna mast"]
            .iter()
            .enumerate()
        {
            assert!(
                above[slot] > 20,
                "only {} vertices of {label} sit above a roof",
                above[slot]
            );
        }
    }

    /// A prop that lands off its roof is the most obvious tell of a procedural
    /// city, so the placement is checked against the polygon rather than against
    /// a bounding box.
    #[test]
    fn nothing_a_roof_prop_is_placed_off_the_roof() {
        let city = city();
        let mut placed = 0;
        for building in &city.buildings {
            let ring = ring_of(&building.footprint, city.frame);
            if ring.len() < 3 || signed_area(&ring).abs() < 90.0 {
                continue;
            }
            let mut outward = ring.clone();
            if signed_area(&outward) < 0.0 {
                outward.reverse();
            }
            let upper_storeys = (building.floors as f32 - 1.0).max(1.0);
            let deck = level::GROUND + GROUND_STOREY_M + upper_storeys * STOREY_M;
            let mut builder = MeshBuilder::new();
            let residential = is_residential(building, urban::CityStyle::ChineseModern);
            roofscape(building, residential, &outward, deck, &mut builder);
            for group in builder.build().meshes {
                for chunk in group.positions.chunks_exact(3) {
                    let point = Vec2::new(chunk[0], chunk[2]);
                    // Props are allowed a 0.6 m tolerance for the parapet line
                    // and the tank legs, and nothing beyond it.
                    let margin = 0.6;
                    let inside = point_in_ring(point, &outward)
                        || [
                            (1.0, 0.0),
                            (-1.0, 0.0),
                            (0.0, 1.0),
                            (0.0, -1.0),
                            (0.707, 0.707),
                            (-0.707, 0.707),
                            (0.707, -0.707),
                            (-0.707, -0.707),
                        ]
                        .iter()
                        .any(|(dx, dz)| {
                            point_in_ring(point + Vec2::new(*dx, *dz) * margin, &outward)
                        });
                    assert!(
                        inside,
                        "building {} has a {} vertex at {point:?}, {margin} m outside its roof",
                        building.id, group.material
                    );
                    assert!(
                        chunk[1] >= deck - 0.3,
                        "building {} has a {} vertex *below* its roof deck",
                        building.id,
                        group.material
                    );
                    placed += 1;
                }
            }
        }
        assert!(
            placed > 200,
            "only {placed} roof-prop vertices were checked"
        );
    }

    #[test]
    fn roofs_carry_plant_and_a_parapet() {
        let city = city();
        let mut builder = MeshBuilder::new();
        crate::buildings::build(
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
        let roof = groups
            .iter()
            .find(|g| g.material == "roof")
            .expect("no roof");
        assert!(!roof.positions.is_empty());
        assert!(
            groups.iter().any(|g| g.material == "metal.ac"),
            "no rooftop plant on a city of towers"
        );
        // A roof people walk on: service paving and the odd greening patch.
        assert!(
            groups.iter().any(|g| g.material == "parcel.paving"),
            "no paved service strip on any roof"
        );
    }
}
