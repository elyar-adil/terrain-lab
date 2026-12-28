//! Planting for civic islands and landscaped central reservations. Geometry
//! lives in the survey frame. Changing a road's width, alignment or planting
//! seed moves all the planting, including the beds along curved streets.

use super::TAU;
use crate::math::{Rng, Vec2, Vec3};
use crate::mesh::{GroupStyle, Instance, MeshBuilder, box_at};
use crate::network::{Junction, Road};
use crate::street::{Carriageway, level};

const GARDEN_Y: f32 = level::MEDIAN + 0.10;
const STONE: &str = "garden.stone";
const SPOT: &str = "garden.spot";
const STEM: &str = "garden#bark";
const RED: &str = "flowers/red";
const GOLD: &str = "flowers/yellow";
const PINK: &str = "flowers/pink";
const BOX: &str = "hedge.clipped";

pub(crate) fn formal_island(junction: &Junction) -> bool {
    junction.roundabout && junction.island >= 15.0
}

pub(crate) fn wide_strip(road: &Road) -> bool {
    road.layer == 0 && !road.is_motorway() && road.section.median_metres >= 6.0
}

/// A civic gateway on an avenue entering a formal roundabout. Keep the
/// sculpture back from the crossing and the topiary clear of its plinth.
pub(super) fn gateway(network: &crate::network::Network, road: &Road) -> Option<f32> {
    let length = road.carriageway.length();
    if length < 45. || !wide_strip(road) || road.class != urban::ModernRoadClass::Arterial {
        return None;
    }
    for (node, start) in [(road.from_node, true), (road.to_node, false)] {
        let Some(junction) = network.junction(node) else {
            continue;
        };
        if !formal_island(junction) {
            continue;
        }
        let Some(arm) = junction.ports.iter().find(|p| p.road == road.id) else {
            continue;
        };
        // Use the radial bearings of the mouths. The last tangent can
        // turn substantially on the flared approaches to a large island.
        let radial = |a: &crate::network::Port| {
            ((a.left + a.right) * 0.5 - junction.centre).normalize()
        };
        if junction.ports.iter().any(|b| radial(b).dot(radial(arm)) < -0.80) {
            let distance = (length * 0.30).min(22.);
            return Some(if start { distance } else { length - distance });
        }
    }
    None
}

/// A folded sheet-metal finial, lofted through a narrow foot, an open
/// shoulder and a taper. Identical stock on the pair of approach roads,
/// with the number of flutes, colour and twist selected per city.
fn sculpture(
    builder: &mut MeshBuilder,
    surface: &Carriageway,
    station: f32,
    width: f32,
    seed: u32,
) {
    let mut rng = Rng::new(seed ^ 0x7f24a411);
    let foot = surface.point(station, 0., level::MEDIAN);
    let scale = (width / 7.8).clamp(0.81, 1.18);
    let height = rng.range(6.1, 7.4) * scale;
    let first = surface.path.tangent_at(station).angle() + rng.range(-0.14, 0.14);
    let count = 3 + rng.int(3);
    let twist = rng.range(0.66, 1.19) * rng.sign();
    let finish = match seed % 8 {
        0 | 1 => [0.49, 0.056, 0.019],
        2 => [0.038, 0.31, 0.20],
        3 => [0.54, 0.31, 0.081],
        _ => [0.009, 0.29, 0.58],
    };
    const METAL: &str = "garden.metal";
    builder.style(
        METAL,
        GroupStyle {
            cast_shadow: true,
            ..Default::default()
        },
    );
    let silver = [0.54, 0.57, 0.58];
    let up = Vec3::new(0., 1., 0.);
    builder.tube(
        METAL,
        foot,
        foot + up * 0.29,
        0.79 * scale,
        0.73 * scale,
        22,
        Some([0.23, 0.24, 0.245]),
    );
    builder.tube(
        METAL,
        foot + up * 0.28,
        foot + up * 0.36,
        0.74 * scale,
        0.70 * scale,
        22,
        Some(silver),
    );
    builder.tube(
        METAL,
        foot + up * 0.35,
        foot + up * (height + 0.19),
        0.11,
        0.036,
        12,
        Some(silver),
    );
    // The silver ribs wind around the coloured fins. Open gaps show
    // the sky between the individual petals.
    for i in 0..count {
        let phase = first + TAU * i as f32 / count as f32;
        let rib = |u: f32, side: f32| {
            let bow = (u * TAU * 0.5).sin().max(0.);
            let angle = phase + twist * (u * 2.3 - 0.57) + side * (0.038 + 0.15 * bow);
            let reach = scale * (0.14 + bow * (1.42 - 0.57 * u));
            foot + Vec3::from_plan(axis(angle) * reach, 0.34 + u * height * 0.79)
        };
        for j in 0..28 {
            let (a, b) = (j as f32 / 28., (j + 1) as f32 / 28.);
            builder.quad(METAL, rib(a,-1.), rib(b,-1.), rib(b,1.), rib(a,1.), Some(silver));
            builder.tube(METAL,rib(a,1.),rib(b,1.),0.025,0.025,5,Some(silver));
        }
    }
    let profile = [
        (0., 0.36),
        (0.12, 0.31),
        (0.28, 0.18),
        (0.41, 0.27),
        (0.51, 0.57),
        (0.61, 0.69),
        (0.66, 0.75),
        (0.73, 0.67),
        (0.85, 0.38),
        (0.95, 0.14),
        (1., 0.057),
    ];
    let section = |u: f32, r: f32, i: u32| {
        let t = i as f32 / (count * 2) as f32;
        let a = first + TAU * t + twist * u;
        let fold = if i % 2 == 0 { 1. } else { 0.31 };
        foot + Vec3::from_plan(axis(a) * (fold * r * scale), 0.35 + (height - 0.35) * u)
    };
    for pair in profile.windows(2) {
        for i in 0..count * 2 {
            let (u, r) = pair[0];
            let (v, s) = pair[1];
            let tint = if u < 0.41 { silver } else { finish };
            builder.quad(
                METAL,
                section(u, r, i),
                section(v, s, i),
                section(v, s, i + 1),
                section(u, r, i + 1),
                Some(tint),
            );
        }
    }
    let side = surface.path.tangent_at(station).left_normal();
    for sign in [-1., 1.] {
        let lamp = foot + Vec3::from_plan(side * (sign * 1.94 * scale), 0.);
        uplight(builder, lamp, foot + up * (height * 0.59));
    }
}

/// Where there is at least a 1.8 m through walk behind the planting,
/// combine the tree pits into one irrigated verge.
pub(super) fn street_bed(road: &Road) -> bool {
    road.layer == 0
        && road.class == urban::ModernRoadClass::Arterial
        && road.section.sidewalk_metres >= 3.7
        && road.carriageway.length() >= 30.
}

/// Plant an irregular group at a time. Variable gaps between groups leave
/// some of the soil visible without making the individual root balls float.
fn shrubs_along(
    builder: &mut MeshBuilder,
    rng: &mut Rng,
    range: std::ops::Range<f32>,
    half: f32,
    verge: bool,
    at: impl Fn(f32, f32) -> Vec3,
    clear: impl Fn(f32, f32) -> bool,
) {
    let cap = half.min(0.84);
    let mut s = range.start + cap;
    while s < range.end - cap {
        let maturity = rng.range(0.52, 0.87);
        let count = 4 + rng.int(8);
        let offset = rng.sign() * rng.range(0., 0.15);
        let hue = rng.unit();
        for j in 0..count {
            if s >= range.end - cap {
                break;
            }
            let leader = j == 1 && rng.chance(if verge { 0.68 } else { 0.38 });
            let size = if leader { 0.86 } else { rng.range(0.48, 0.77) };
            let r = size * cap;
            let d = ((offset + rng.range(-0.14, 0.14)) * cap)
                .clamp(-(half - 1.12 * r).max(0.), (half - 1.12 * r).max(0.));
            if clear(s, r) {
                let h = if leader {
                    rng.range(1.12, 1.62)
                } else {
                    maturity * rng.range(0.78, 1.19)
                };
                let point = at(s, d);
                let h = h * (cap / 0.71).min(1.);
                let tint = if hue < 0.13 {
                    [0.79, 0.75, 0.38]
                } else if hue > 0.93 && !verge {
                    [0.61, 0.21, 0.29]
                } else {
                    [
                        rng.range(0.34, 0.64),
                        rng.range(0.58, 0.87),
                        rng.range(0.41, 0.79),
                    ]
                };
                plant_shrub(builder, point, r, h, tint, rng);
                if half > 0.57 && rng.chance(0.33) {
                    let flank = if d > 0. { -1. } else { 1. };
                    let side = flank * half * rng.range(0.49, 0.59);
                    let q = at(s + rng.range(-0.24, 0.29), side);
                    let r = cap * rng.range(0.21, 0.36);
                    plant_shrub(builder, q, r, rng.range(0.21, 0.49), tint, rng);
                }
            }
            s += cap * rng.range(0.84, 1.23);
        }
        s += rng.range(0.12, 0.85);
    }
}

pub(super) fn median(builder: &mut MeshBuilder, surface: &Carriageway, width: f32, rng: &mut Rng) {
    let half = width * 0.5 - 0.18;
    shrubs_along(
        builder,
        rng,
        8.8..surface.length - 8.8,
        half,
        false,
        |s, d| surface.point(s, d, level::MEDIAN),
        |s, r| {
            width < crate::furniture::MEDIAN_LAMP_MIN_M
                || !crate::furniture::near_median_lamp(s, r + 0.2)
        },
    );
    if width < 2.35 {
        return;
    }
    // Intermittent low flower drifts along the mown edge. Small beds are
    // bounded by the kerb and interrupted at each maintenance gap.
    let color = [PINK, RED, GOLD][rng.int(3) as usize];
    for side in [-1., 1.] {
        let mut start = rng.range(9., 15.);
        while start < surface.length - 12. {
            let len = rng.range(3., 8.).min(surface.length - 8. - start);
            let span = (half * 0.21).min(0.46);
            sweep(builder, color, 12, |u, v, h| {
                let taper = (u * TAU * 0.5).sin().max(0.).sqrt();
                let shift = (half - span - 0.05) * side;
                let offset = shift - v * span * (0.81 * taper + 0.03);
                surface.point(start + len * u, offset, level::MEDIAN + h * 0.209 * taper)
            });
            start += len + rng.range(3., 12.);
        }
    }
}

pub(super) fn verges(builder: &mut MeshBuilder, road: &Road, rng: &mut Rng) {
    use crate::math::Path;
    let path: &Path = &road.carriageway;
    let length = path.length();
    let half = road.half_width();
    let obstacles = crate::furniture::footway_obstacles(road);
    let (from, to) = (8.5, length - 8.5);
    let stations = crate::street::stations(path, from, to, 2.5);
    for side in [-1., 1.] {
        let at = |s: f32, d: f32| {
            let offset = road.kerbside(s, side * (half + 1.02 + d));
            let mut point = path.mitred_at(s, offset);
            point.y += level::KERB + 0.019;
            point
        };
        let shelter =
            |s: f32, r: f32| side > 0. && length > 120. && (s - length * 0.45).abs() < r + 4.2;
        for ss in stations.windows(2) {
            let (s, e) = (ss[0], ss[1]);
            if shelter(0.5 * (s + e), (e - s) * 0.5) {
                continue;
            }
            let mut q = [at(s, -0.746), at(s, 0.746), at(e, 0.746), at(e, -0.746)];
            if side < 0. {
                q.reverse();
            }
            builder.quad_uv(
                "median.plant",
                q[0],
                q[1],
                q[2],
                q[3],
                q.map(|p| (p.x, p.z)),
                None,
            );
        }
        shrubs_along(builder, rng, from..to, 0.716, true, at, |s, r| {
            !shelter(s, r + 0.7)
                && !obstacles
                    .iter()
                    .any(|&(o, k)| k == side && (o - s).abs() < r + 0.1)
        });
    }
}

fn axis(angle: f32) -> Vec2 {
    Vec2::new(angle.cos(), angle.sin())
}

// Cross sections in half-widths and fractions of plant height. The sloped
// edges and rounded shoulders give the bedding flowers a silhouette at eye
// height. A clipped shrub retains the hard shadow beneath its lip.
const BED: &[(f32, f32)] = &[
    (-1., 0.),
    (-0.91, 0.72),
    (-0.57, 0.96),
    (0.06, 1.),
    (0.63, 0.94),
    (0.92, 0.69),
    (1., 0.),
];
const HEDGE: &[(f32, f32)] = &[
    (-0.92, 0.),
    (-1., 0.8),
    (-0.86, 0.98),
    (-0.21, 1.),
    (0.84, 0.98),
    (1., 0.81),
    (0.92, 0.),
];

/// Sweep a profile over a bed. The sections run to the right of the path
/// (the outside of an increasing arc). UVs and growth are world-locked.
fn sweep(
    builder: &mut MeshBuilder,
    material: &str,
    steps: usize,
    sample: impl Fn(f32, f32, f32) -> Vec3,
) {
    let profile = if material == BOX { HEDGE } else { BED };
    let mut last = [(Vec3::default(), Vec3::default()); 7];
    for i in 0..=steps {
        let u = i as f32 / steps as f32;
        let mut next = last;
        let mut pts = [Vec3::default(); 7];
        for (j, &(across, lift)) in profile.iter().enumerate() {
            let mut p = sample(u, across, lift);
            let shoot = (p.x * 5.31 + p.z * 2.46).sin() * (p.z * 7.4 - p.x * 1.5).cos();
            // At the taper the bed may have only millimetres of soil above
            // the turf. Regrowth follows that same taper to meet the grass.
            let base = sample(u, across, 0.).y;
            let growth = lift.min((p.y - base).max(0.) * 6.);
            p.y += growth * (0.026 * shoot + 0.018 * (p.z * 1.37 + p.x * 2.18).sin());
            p.y = p.y.max(base + 0.002);
            pts[j] = p;
        }
        let along = sample((u + 0.01).min(1.), 0., 0.) - sample((u - 0.01).max(0.), 0., 0.);
        for (j, &point) in pts.iter().enumerate() {
            let across = pts[(j + 1).min(6)] - pts[j.saturating_sub(1)];
            next[j] = (point, along.cross(across).normalized_or_up());
            if i > 0 && j > 0 {
                let corners = [last[j - 1], next[j - 1], next[j], last[j]];
                let uv = corners.map(|(p, _)| (p.x + 0.47 * p.y, p.z - 0.61 * p.y));
                builder.quad_uv_shaded(material, corners, uv, None);
            }
        }
        last = next;
    }
}

pub(super) fn clipped(builder: &mut MeshBuilder, root: Vec3, radius: f32, height: f32, rng: &mut Rng) {
    // The stock dome ends 0.10 units above its local origin. Sink the last
    // ring into the soil so an oblique view can't see through the root.
    let value = rng.range(0.67, 1.);
    let tint = if rng.chance(0.23) {
        [value, value * 0.95, value * 0.53]
    } else {
        [
            value * rng.range(0.5, 0.93),
            value,
            value * rng.range(0.68, 1.),
        ]
    };
    plant_shrub(builder, root, radius, height, tint, rng);
}

fn plant_shrub(
    builder: &mut MeshBuilder,
    root: Vec3,
    radius: f32,
    height: f32,
    tint: [f32; 3],
    rng: &mut Rng,
) {
    let sy = height / 0.62;
    let mut shrub = Instance::new(
        root.x,
        root.y - sy * 0.10 - 0.018,
        root.z,
        rng.unit() * TAU,
        radius / 0.54,
        tint,
    );
    shrub.scale_y = sy;
    shrub.scale_z *= rng.range(0.84, 1.14);
    builder.add_instance("hedge", shrub);
}

/// A rounded outcrop bounded by erosion planes. The broad fractures are
/// continuous in all directions, with finer seams from the rock shader.
fn boulder(
    builder: &mut MeshBuilder,
    foot: Vec3,
    angle: f32,
    radii: Vec2,
    height: f32,
    rng: &mut Rng,
) {
    builder.style(
        STONE,
        GroupStyle {
            cast_shadow: true,
            ..Default::default()
        },
    );
    let (sides, layers) = if height > 2. { (54, 22) } else { (16, 7) };
    let along = axis(angle);
    let phase = rng.unit() * TAU;
    let tilt = rng.sign() * rng.range(0.12, 0.25);
    let shear = rng.range(-0.18, 0.18);
    let cut = rng.range(0.63, 0.83);
    let shape = |a: f32| a.signum() * a.abs().powf(0.65);
    let mut vertices = Vec::with_capacity(sides * layers + 1);
    for j in 0..layers {
        let phi = (-0.96 + j as f32 / layers as f32 * 1.96) * TAU * 0.25;
        let rise = shape(phi.sin());
        let width = shape(phi.cos());
        for i in 0..sides {
            let theta = TAU * i as f32 / sides as f32;
            let x = width * shape(theta.cos());
            let z = width * shape(theta.sin());
            let fracture =
                (x * 3.2 + rise * 1.33 + phase + z * 1.98).sin() * (z * 4.46 - rise * 2.1).cos();
            let strata =
                (x * 11.8 - rise * 3.9 - z * 9.13).sin() * (rise * 13.2 + z * 4.9 + phase).sin();
            let rock =
                1. + 0.09 * fracture + 0.032 * strata + 0.014 * (rise * 21. + x * 6. + phase).sin();
            let face = (z * 0.87 - x * 0.49 + rise * 0.20 - cut).max(0.);
            let foot_plane = x * 0.63 + rise * 0.65 - z * 0.41;
            let chip = (foot_plane - 0.87).max(0.);
            let a = (x * rock + face * 0.38 - chip * 0.54 + shear * rise) * radii.x;
            let b = (z * rock - face * 0.72 + chip * 0.32) * radii.y;
            let y = (rise * rock + x * tilt + z * 0.09 - chip * 0.62 - face * 0.17) * 0.56 + 0.42;
            vertices.push((
                foot + Vec3::from_plan(along * a + along.left_normal() * b, y * height),
                Vec3::default(),
            ));
        }
    }
    let top = vertices.len();
    vertices.push((
        foot + Vec3::from_plan(along * (shear * radii.x), height * 0.98),
        Vec3::default(),
    ));
    let mut indices = Vec::with_capacity(sides * (layers * 6 - 3));
    let mut tri = |a: usize, b: usize, c: usize| {
        let cross = (vertices[b].0 - vertices[a].0).cross(vertices[c].0 - vertices[a].0);
        for i in [a, b, c] {
            vertices[i].1 = vertices[i].1 + cross;
            indices.push(i as u32);
        }
    };
    for j in 0..layers {
        for i in 0..sides {
            let a = j * sides + i;
            let b = j * sides + (i + 1) % sides;
            if j + 1 == layers {
                tri(a, top, b);
            } else {
                tri(a, a + sides, b);
                tri(b, a + sides, b + sides);
            }
        }
    }
    for (_, n) in &mut vertices {
        *n = n.normalized_or_up();
    }
    builder.indexed(STONE, &vertices, &indices);
}

/// A low, hooded uplight beside a service path. The local light list reads
/// the emitting quad's centre and normal so moving the stone or resizing
/// the bed changes the actual illumination direction.
fn uplight(builder: &mut MeshBuilder, base: Vec3, target: Vec3) {
    let centre = base + Vec3::new(0., 0.142, 0.);
    let beam = (target - centre).normalized_or_up();
    let across = Vec3::new(beam.z, 0., -beam.x).normalized_or_up();
    let up = beam.cross(across);
    let plate = |w: f32, h: f32, depth: f32| {
        let c = centre + beam * depth;
        [
            c - across * w - up * h,
            c + across * w - up * h,
            c + across * w + up * h,
            c - across * w + up * h,
        ]
    };
    let metal = Some([0.067, 0.074, 0.079]);
    let front = plate(0.145, 0.088, 0.038);
    let rear = plate(0.121, 0.07, -0.118);
    let lens = plate(0.122, 0.066, 0.);
    for i in 0..4 {
        let j = (i + 1) % 4;
        builder.quad(SPOT, front[i], front[j], lens[j], lens[i], metal);
        builder.quad(SPOT, front[i], rear[i], rear[j], front[j], metal);
    }
    builder.quad(SPOT, rear[3], rear[2], rear[1], rear[0], metal);
    builder.tube(SPOT, base, centre - beam * 0.04, 0.057, 0.041, 7, metal);
    builder.quad(
        SPOT,
        lens[0],
        lens[1],
        lens[2],
        lens[3],
        Some([211. / 255., 219. / 255., 214. / 255.]),
    );
}

/// Use the through road's bearing as the long axis of the stone. An island
/// without a through road takes its bearing from the first approach.
pub(super) fn island(builder: &mut MeshBuilder, junction: &Junction, seed: u32) -> usize {
    let mut angle = junction.ports.first().map_or(0., |p| p.dir.angle());
    let mut best = 0.;
    for (i, a) in junction.ports.iter().enumerate() {
        for b in junction.ports.iter().skip(i + 1) {
            let straight = -a.dir.dot(b.dir);
            if straight > best {
                best = straight;
                angle = (a.dir - b.dir).angle();
            }
        }
    }
    let mut rng = Rng::new(seed ^ junction.node.wrapping_mul(0xafb7_092b));
    let lobes = (junction.ports.len() * 2).clamp(6, 10);
    parterre(
        builder,
        junction.centre,
        junction.island - 1.8,
        angle,
        lobes,
        &mut rng,
    )
}

fn parterre(
    builder: &mut MeshBuilder,
    centre: Vec2,
    radius: f32,
    angle: f32,
    lobes: usize,
    rng: &mut Rng,
) -> usize {
    let before = builder.total_instances();
    let step = TAU / lobes as f32;
    let scale = (radius / 23.).clamp(0.66, 1.35);
    let foot = Vec3::from_plan(centre, GARDEN_Y);
    let reach = rng.range(0.16, 0.20);
    let height = rng.range(0.185, 0.219);
    boulder(
        builder,
        foot,
        angle + rng.range(-0.08, 0.08),
        Vec2::new(reach, rng.range(0.077, 0.103)) * radius,
        radius * height,
        rng,
    );

    // A ring of compact cloud forms in the core. Leave the access paths
    // clear, vary the heights, and keep longer views over the approach.
    let paths = if lobes == 6 { 4 } else { lobes / 2 };
    for i in 0..paths {
        let a = angle + TAU * i as f32 / paths as f32;
        let along = axis(a);
        let lamp = along * (radius * 0.275) + along.left_normal() * (0.94 * scale + 0.24);
        uplight(
            builder,
            foot + Vec3::from_plan(lamp, 0.),
            foot + Vec3::new(0., radius * height * 0.60, 0.),
        );
        let path_end = radius * 0.59;
        let n = ((path_end - radius * 0.21) / 1.43).round().max(3.);
        let pitch = (path_end - radius * 0.21) / n;
        for j in 0..n as usize {
            let at = centre + along * (radius * 0.21 + pitch * (j as f32 + 0.5));
            box_at(
                builder,
                "kerb",
                at,
                GARDEN_Y + 0.016,
                pitch * 0.87,
                0.08,
                1.85 * scale,
                a,
            );
        }
        for j in 0..4 {
            let r = radius * (0.216 + j as f32 * 0.099);
            let count = (r * TAU / paths as f32 / (scale * 2.)).round().max(2.) as usize;
            for k in 1..count {
                let bearing =
                    a + TAU * (k as f32 + rng.range(-0.08, 0.08)) / (paths * count) as f32;
                let offset = axis(bearing) * (r + rng.range(-0.35, 0.35));
                let size = rng.range(0.89, 1.62) * scale;
                let h = rng.range(0.78, 1.47) * (1.47 - j as f32 * 0.19) * scale;
                if offset.distance(lamp) < size + 0.32 {
                    continue;
                }
                clipped(builder, foot + Vec3::from_plan(offset, 0.), size, h, rng);
            }
        }
    }
    let primary = if rng.chance(0.88) { RED } else { PINK };
    let depth = rng.range(0.155, 0.197);
    let contour = |t: f32| radius * (0.91 - depth * (t * TAU * 0.5).sin());
    for i in 0..lobes {
        let arc = angle + step * i as f32;
        let point = |t: f32, r: f32, y: f32| foot + Vec3::from_plan(axis(arc + step * t) * r, y);
        let steps = ((step * radius / 0.35).ceil() as usize).clamp(35, 94);
        let carpet = |t: f32| {
            let inner = contour(t) + scale * 0.92;
            let outer = radius - 0.18 * scale;
            ((inner + outer) * 0.5, (outer - inner) * 0.5)
        };
        // Scalloped blocks of salvia, and a narrower double wave of
        // marigold planted through the middle of each block.
        sweep(builder, primary, steps, |u, v, h| {
            let t = 0.031 + u * 0.938;
            let (r, w) = carpet(t);
            point(t, r + v * w, h * 0.214 * scale)
        });
        sweep(builder, GOLD, steps, |u, v, h| {
            let t = 0.117 + 0.766 * u;
            let (r, w) = carpet(t);
            let bend = (u * TAU * 2.).sin() * 0.39 + 0.11 * (u * TAU * 4.).sin();
            let width = 0.32 + 0.14 * (u * TAU * 2.).cos().abs();
            point(t, r + (bend + v * width) * w, (0.135 + h * 0.183) * scale)
        });
        sweep(builder, BOX, steps, |u, v, h| {
            point(u, contour(u) + v * 0.55 * scale, h * 0.79 * scale)
        });
        // Paired curls between the outline hedge and the service paths.
        for side in [-1., 1.] {
            let curl = |u: f32| {
                let a = arc + step * (0.5 + side * 0.235);
                let theta = (u * 0.98 - 0.21) * TAU;
                let span = (1. - u * 0.80) * radius;
                let centre = axis(a) * (0.632 * radius);
                centre
                    + axis(a) * (theta.cos() * span * 0.119)
                    + axis(a).left_normal() * (side * theta.sin() * span * 0.169)
            };
            sweep(builder, BOX, 32, |u, v, h| {
                let along = (curl(u + 0.001) - curl(u - 0.001)).normalize();
                let at = curl(u) - along.left_normal() * (v * 0.34 * scale);
                foot + Vec3::from_plan(at, h * scale * (0.52 + 0.1 * u))
            });
        }
    }
    builder.total_instances() - before
}

/// A trained juniper. A stem and short branches under the pads are visible
/// through the gaps. Heights vary by tier and the first fork leans.
fn cloud_tree(builder: &mut MeshBuilder, at: Vec3, scale: f32, rng: &mut Rng) {
    builder.style(
        STEM,
        GroupStyle {
            cast_shadow: true,
            ..Default::default()
        },
    );
    let wood = Some([0.12, 0.081, 0.048]);
    let phase = rng.unit() * TAU;
    let lean = axis(phase) * (0.19 * scale);
    let tiers = 3 + rng.int(3);
    let mut stem = at;
    for i in 0..tiers {
        let t = i as f32 / (tiers - 1) as f32;
        let elbow = at + Vec3::from_plan(lean * (phase + t * 4.9).sin(), scale * (0.46 + t * 1.37));
        let next = elbow
            + Vec3::from_plan(
                axis(phase + 2.38 * i as f32) * ((1. - t) * 0.71 * scale),
                0.23 * scale,
            );
        builder.tube(
            STEM,
            stem,
            elbow,
            scale * (0.104 - 0.049 * t),
            scale * (0.08 - 0.054 * t),
            7,
            wood,
        );
        builder.tube(STEM, elbow, next, 0.049 * scale, 0.023 * scale, 6, wood);
        let radius = (0.79 - 0.23 * t) * scale * rng.range(0.92, 1.17);
        clipped(
            builder,
            next - Vec3::new(0., 0.08, 0.),
            radius,
            scale * rng.range(0.38, 0.63),
            rng,
        );
        stem = elbow;
    }
}

/// The central strip has an uninterrupted mowing margin on both kerbs.
/// Stagger flowering drifts and groups of shrubs and rock between lamps,
/// keeping the first and last ten metres clear for crossing sight lines.
pub(super) fn boulevard(
    builder: &mut MeshBuilder,
    surface: &Carriageway,
    width: f32,
    rng: &mut Rng,
    landmark: Option<(f32, u32)>,
) -> usize {
    let before = builder.total_instances();
    let half = width * 0.5;
    let scale = (half * 0.21).clamp(0.77, 1.21);
    let main = if rng.chance(0.63) || landmark.is_some() { PINK } else { RED };
    let mut station = rng.range(9.9, 12.8);
    let mut side = rng.sign();
    if let Some((s, seed)) = landmark {
        sculpture(builder, surface, s, width, seed);
        let mut border = Rng::new(seed ^ 0xe76f_ff42);
        for sign in [-1., 1.] {
            for i in 0..4 {
                let station = s + sign * border.range(1.4, 2.56);
                let root = surface.point(station, (i as f32 - 1.5) * scale, level::MEDIAN);
                clipped(builder, root, scale * border.range(0.48, 0.83),
                    scale * border.range(0.53, 1.12), &mut border);
            }
        }
    }
    while station < surface.length - 15.5 {
        let span = rng.range(7.6, 13.2).min(surface.length - station - 9.5);
        if let Some((s, _)) = landmark
            && station < s + 3.2
            && station + span > s - 3.2
        {
            station = s + 3.2;
            continue;
        }
        let phase = rng.unit() * TAU;
        let at = |t: f32, offset: f32| surface.point(station + t * span, offset, level::MEDIAN);
        let sway = rng.range(0.0, 0.112);
        let color = if rng.chance(0.73) || landmark.is_some() { main } else { RED };
        let drift = |u: f32, dir: f32| dir * half * (0.37 + sway * (phase + u * 5.7).sin());
        let mut flowers = |dir: f32, color: &str, size: f32| {
            // Rounded tapered ends on both sides of the drift. The sign of
            // the lateral axis keeps the top normals pointing toward the sky.
            sweep(builder, color, 21, |u, v, h| {
                let t = 0.5 + (u - 0.5) * size;
                let end = (u * TAU * 0.5).sin().max(0.).sqrt();
                let radius = half * 0.268 * size * (0.83 + 0.16 * (u * 7.2 + phase).cos());
                let lateral = drift(u, dir) - v * radius * (0.017 + end);
                let y = (h * 0.217 + 0.004) * end.min(0.26) * 3.85;
                at(t, lateral) + Vec3::new(0., y, 0.)
            });
        };
        flowers(side, color, 1.);
        if rng.chance(0.44) {
            flowers(-side, if rng.chance(0.84) { color } else { GOLD }, 0.83);
        }
        let centre = at(0.49, -side * 0.13 * half);
        {
            if rng.chance(0.48) {
                cloud_tree(builder, centre, scale * 0.91, rng);
            } else {
                clipped(
                    builder,
                    centre,
                    scale * 1.19,
                    rng.range(1.46, 1.91) * scale,
                    rng,
                );
            }
        }
        for &t in &[0.094, 0.86] {
            let offset = half * side * rng.range(-0.36, -0.08);
            let at = at(t, offset);
            let size = scale * rng.range(0.51, 0.92);
            if rng.chance(0.29) {
                boulder(
                    builder,
                    at,
                    surface.path.tangent_at(station + t * span).angle(),
                    Vec2::new(size * 1.2, size * 0.72),
                    size * 0.92,
                    rng,
                );
            } else {
                clipped(builder, at, size, size * rng.range(1.13, 1.84), rng);
            }
        }
        station += span + rng.range(0.74, 2.64);
        if rng.chance(0.78) {
            side = -side;
        }
    }
    builder.total_instances() - before
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::Path;
    use crate::mesh::SceneGeometry;

    fn island_fixture(seed: u32, radius: f32, lobes: usize) -> SceneGeometry {
        let mut builder = MeshBuilder::new();
        super::super::build_shrub_prototype(&mut builder);
        let n = parterre(
            &mut builder,
            Vec2::ZERO,
            radius,
            0.701,
            lobes,
            &mut Rng::new(seed),
        );
        assert!(n >= 20);
        builder.build()
    }

    #[test]
    fn garden_stays_inside_apron_and_normals_are_finite() {
        for (radius, lobes) in [(13.2, 6), (23.6, 8), (36., 10)] {
            let scene = island_fixture(5, radius, lobes);
            for m in &scene.meshes {
                assert!(m.positions.iter().chain(&m.normals).all(|v| v.is_finite()));
                assert!(
                    m.normals
                        .chunks_exact(3)
                        .all(|n| (Vec3::new(n[0], n[1], n[2]).length() - 1.).abs() < 0.001)
                );
                assert!(
                    m.indices
                        .iter()
                        .all(|&i| (i as usize) < m.positions.len() / 3)
                );
                if m.instance_of.is_none() {
                    assert!(
                        m.positions
                            .chunks_exact(3)
                            .all(|p| p[0].hypot(p[2]) < radius),
                        "{} encroaches on the apron",
                        m.material
                    );
                }
                if m.material.starts_with("flowers/") {
                    let normals = m.normals.chunks_exact(3);
                    let total = normals.len();
                    let up = normals.filter(|n| n[1] > 0.).count();
                    assert!(
                        up * 10 > total * 9,
                        "inverted bed {} {up}/{total}",
                        m.material
                    );
                    assert!(m.uvs.as_ref().is_some_and(
                        |uv| uv.len() == total * 2 && uv.iter().all(|x| x.is_finite())
                    ));
                }
            }
            for shrub in &scene
                .instances
                .iter()
                .find(|i| i.key == "hedge")
                .unwrap()
                .instances
            {
                assert!(shrub.x.hypot(shrub.z) + 0.65 * shrub.scale_x.max(shrub.scale_z) < radius);
            }
        }
    }

    #[test]
    fn a_nursery_seed_is_repeatable_and_changes_the_outcrop_and_borders() {
        let a = island_fixture(41, 23.6, 6);
        let b = island_fixture(42, 23.6, 6);
        let again = island_fixture(41, 23.6, 6);
        for material in [STONE, BOX, GOLD] {
            let positions = |s: &SceneGeometry| {
                s.meshes
                    .iter()
                    .find(|m| m.material == material)
                    .unwrap()
                    .positions
                    .clone()
            };
            assert_eq!(positions(&a), positions(&again));
            assert!(
                positions(&a) != positions(&b),
                "{material} is identical for two seeds"
            );
        }
    }

    #[test]
    fn the_optical_heads_point_inward_above_the_garden() {
        let scene = island_fixture(42, 23.6, 6);
        let lamp = scene.meshes.iter().find(|m| m.material == SPOT).unwrap();
        let mut bright = 0;
        for ((p, n), c) in lamp
            .positions
            .chunks_exact(3)
            .zip(lamp.normals.chunks_exact(3))
            .zip(lamp.colors.as_ref().unwrap().chunks_exact(4))
        {
            if c[..3] == [211, 219, 214] {
                bright += 1;
                let toward = Vec3::new(-p[0], 2.9 - p[1], -p[2]).normalized_or_up();
                let normal = Vec3::new(n[0], n[1], n[2]);
                assert!(normal.y > 0. && normal.dot(toward) > 0.995);
            }
        }
        assert_eq!(bright, 4 * 4);
    }

    #[test]
    fn separate_shrubs_have_irregular_spacing_and_stay_behind_the_kerbs() {
        let surface = Carriageway::on_path(Path::flat(vec![Vec2::ZERO,Vec2::new(124.,0.)]),16.);
        let mut builder = MeshBuilder::new();
        super::super::build_shrub_prototype(&mut builder);
        median(&mut builder,&surface,2.,&mut Rng::new(433));
        let scene = builder.build();
        let group=scene.instances.iter().find(|g|g.key=="hedge").unwrap();
        assert!(group.instances.len()>90);
        let mut lowest = 100.0_f32;
        let mut highest = 0.0_f32;
        for i in &group.instances {
            assert!(i.z.abs()<0.63 && i.x>8. && i.x<116.);
            let ground=surface.point(i.x,i.z,level::MEDIAN);
            assert!((ground.y-i.y-0.10*i.scale_y-0.018).abs()<0.006);
            lowest=lowest.min(i.scale_y);
            highest=highest.max(i.scale_y);
        }
        assert!(highest>lowest*2.);
        assert!(!scene.meshes.iter().any(|g|g.material==BOX));
    }

    #[test]
    fn a_gateway_sculpture_matches_the_scale_of_the_avenue() {
        let surface = Carriageway::on_path(Path::flat(vec![Vec2::ZERO,Vec2::new(124.,0.)]),16.);
        let mesh = |seed| {
            let mut builder=MeshBuilder::new();
            sculpture(&mut builder,&surface,42.,7.8,seed);
            builder.build().meshes.into_iter().find(|m|m.material=="garden.metal").unwrap()
        };
        let a=mesh(284735);
        assert!(a.positions.chunks_exact(3).all(|v|v[2].abs()<1.8 && (v[0]-42.).abs()<1.8));
        assert!(a.positions.chunks_exact(3).any(|v|v[1]>5.5));
        assert!(a.colors.unwrap().chunks_exact(4).any(|v|v[2]>100 && v[0]<40));
        assert!(a.positions!=mesh(773).positions);
    }

    #[test]
    fn raised_reservation_keeps_its_mowing_margin_and_crossings() {
        let path = Path::new(vec![Vec3::new(0., 0.2, 0.), Vec3::new(112., 1.2, 0.)]);
        let surface = Carriageway::on_path(path, 15.);
        for width in [6., 10., 16.] {
            let mut builder = MeshBuilder::new();
            super::super::build_shrub_prototype(&mut builder);
            let n = boulevard(&mut builder, &surface, width, &mut Rng::new(17), None);
            assert!(n > 10);
            let scene = builder.build();
            for m in scene.meshes.iter().filter(|m| m.instance_of.is_none()) {
                for p in m.positions.chunks_exact(3) {
                    assert!(p[0] > 8. && p[0] < 104. && p[2].abs() < width * 0.5 - 0.27);
                    if m.material.starts_with("flowers/") {
                        let ground = surface.point(p[0], p[2], level::MEDIAN);
                        assert!(p[1] - ground.y > -0.01 && p[1] - ground.y < 0.32);
                    }
                }
            }
        }
    }
}
