//! The clipped shrub and the grass tuft: ground clutter, not trees.
//!
//! Both are prototypes built once and instanced by the thousand, and both
//! exist because their previous versions were the props that made the last
//! port's streets read as a model railway: a solid green ball for every hedge
//! and a transparent card standing in for every tuft.

use super::TAU;
use crate::math::{Rng, Vec3};
use crate::mesh::MeshBuilder;
use crate::network::Network;

/// A clipped shrub, instanced along medians and park edges.
///
/// The closed profile runs from the crown to the edge of the planting bed.
pub fn build_shrub_prototype(builder: &mut MeshBuilder) {
    super::declare(builder);
    builder.style(
        "hedge",
        crate::mesh::GroupStyle {
            cast_shadow: true,
            receive_shadow: true,
            alpha_cutout: false,
            dynamic: false,
        },
    );
    // A nursery shrub has a dominant leader and several shorter sprays.
    // The secondary lobes start within the first, leaving visible pockets
    // of shadow between the upper shoots. Unit radius is about 0.54 m.
    let mut rng = Rng::new(0x746d_312b);
    for cluster in 0..6 {
        let primary = cluster == 0;
        let a = TAU * cluster as f32 / 5. + rng.range(-0.26, 0.26);
        let reach = if primary { 0. } else { rng.range(0.242, 0.345) };
        let centre = Vec3::new(a.cos() * reach, 0.10, a.sin() * reach);
        let radius = if primary {
            0.445
        } else {
            rng.range(0.176, 0.249)
        };
        let h = if primary {
            0.62
        } else {
            rng.range(0.293, 0.563)
        };
        let (sides, rings) = if primary { (11, 5) } else { (6, 3) };
        let phase = rng.unit() * TAU;
        let origin = if primary { 0. } else { 0.062 };
        let mut last = Vec::new();
        for i in 0..=rings {
            let ratio = i as f32 / rings as f32;
            let angle = (1. - ratio) * std::f32::consts::FRAC_PI_2;
            let height = angle.cos().max(0.).powf(0.86);
            let mut ring = Vec::new();
            for j in 0..sides {
                let theta = j as f32 / sides as f32 * TAU + phase;
                let shoot =
                    (theta * 3. + phase + ratio * 8.3).sin() * (theta * 2. - ratio * 5.8).cos();
                let r = radius
                    * angle.sin().max(0.).powf(0.78)
                    * (0.84 + 0.11 * shoot + 0.22 * (ratio * 3.83).sin());
                let y = origin + (h - origin) * height * (1. + 0.091 * shoot * (1. - height));
                let shift = Vec3::new(r * theta.cos(), y, r * theta.sin());
                let lean = Vec3::new(a.cos() * 0.055 * height, 0., a.sin() * 0.055 * height);
                let position = centre + shift + lean;
                let normal =
                    Vec3::new(shift.x, radius * height.powf(2.2), shift.z).normalized_or_up();
                ring.push((position, normal));
            }
            if i > 0 {
                for j in 0..sides {
                    let k = (j + 1) % sides;
                    let q = [last[j], ring[j], ring[k], last[k]];
                    let uv = q.map(|(p, _)| (p.x + 0.48 * p.y, p.z - 0.79 * p.y));
                    builder.quad_uv_shaded("hedge", q, uv, None);
                }
            }
            last = ring;
        }
    }
    // One transform list places every shrub in the city.
    builder.bind("hedge", "hedge");
}

#[test]
fn shrub_reaches_the_bed_with_finite_geometry_and_uvs() {
    let mut builder = MeshBuilder::new();
    build_shrub_prototype(&mut builder);
    let scene = builder.build();
    let shrub = scene.meshes.iter().find(|m| m.material == "hedge").unwrap();
    assert!(
        shrub
            .positions
            .iter()
            .chain(&shrub.normals)
            .chain(shrub.uvs.as_ref().unwrap())
            .all(|x| x.is_finite())
    );
    let bottom = shrub
        .positions
        .chunks_exact(3)
        .map(|p| p[1])
        .fold(f32::INFINITY, f32::min);
    assert!((bottom - 0.10).abs() < 1e-5);
}

/// A crossed-quad grass tuft, sampling the baked tuft card so the blades are
/// blades and not a green box.
pub fn build_tuft_prototype(builder: &mut MeshBuilder) {
    super::declare(builder);
    builder.style(
        "tuft",
        crate::mesh::GroupStyle {
            cast_shadow: false,
            receive_shadow: true,
            alpha_cutout: true,
            dynamic: false,
        },
    );
    for index in 0..2 {
        let angle = index as f32 * std::f32::consts::FRAC_PI_2;
        let (sin, cos) = angle.sin_cos();
        let axis_u = Vec3::new(cos, 0.0, sin);
        // Metre UVs: the tuft texture's tile is one metre, so `0..1` is the whole
        // image on a one-metre card.
        let corners = [
            Vec3::new(0.0, 0.0, 0.0) - axis_u * 0.5,
            Vec3::new(0.0, 0.0, 0.0) + axis_u * 0.5,
            Vec3::new(0.0, 1.0, 0.0) + axis_u * 0.35,
            Vec3::new(0.0, 1.0, 0.0) - axis_u * 0.35,
        ];
        // White, because the albedo is in the texture now. The old `tuft` card
        // was transparent, so this quad was a solid `[0.34, 0.52, 0.26]` cross
        // standing in every park.
        let tint = [1.0_f32, 1.0_f32, 1.0_f32];
        builder.quad_uv(
            "tuft",
            corners[0],
            corners[1],
            corners[2],
            corners[3],
            [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
            Some(tint),
        );
        builder.quad_uv(
            "tuft",
            corners[1],
            corners[0],
            corners[3],
            corners[2],
            [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
            Some(tint),
        );
    }
    builder.bind("tuft", "tuft");
}

/// Plant in the same station space as the lanes, kerbs and light columns.
/// The shrub list is shared by shrubs at the kerb and in the reservation.
pub fn plant_median_shrubs(network: &Network, builder: &mut MeshBuilder, seed: u32) -> usize {
    use super::garden;
    let before = builder.total_instances();
    for junction in &network.junctions {
        if garden::formal_island(junction) {
            garden::island(builder, junction, seed);
        }
    }
    for road in &network.roads {
        if road.layer != 0 || road.is_motorway() {
            continue;
        }
        let planting = garden::street_bed(road);
        if road.section.median_metres < 1.0 && !planting {
            continue;
        }
        let salt = seed ^ 0x5b12 ^ road.id.wrapping_mul(0xb9aa_37cf);
        let mut rng = Rng::new(salt);
        let surface = crate::street::Carriageway::for_road(road, &network.spec);
        let width = road.section.median_metres;
        if garden::wide_strip(road) {
            let landmark = garden::gateway(network, road).map(|s| (s, seed));
            garden::boulevard(builder, &surface, width, &mut rng, landmark);
        } else if width >= 1. {
            garden::median(builder, &surface, width, &mut rng);
        }
        if planting {
            garden::verges(builder, road, &mut Rng::new(salt ^ 0x8a38));
        }
    }
    builder.total_instances() - before
}
