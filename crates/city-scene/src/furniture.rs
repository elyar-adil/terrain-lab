//! Street furniture, built once as instanced prototypes and placed per city.
//!
//! Ported from the source renderer's furniture pass.  Everything here is a
//! repeated object, so each is authored once at unit height and instanced — a
//! city's lamps, poles, wires, bollards, railings and parked cars cost a
//! handful of draw calls between them.
//!
//! The catenary wires are the one piece that cannot be instanced: each span
//! has its own length and sag, so they are emitted as merged geometry.  They
//! also matter more than their vertex count suggests — overhead wiring is what
//! makes an arterial read as Chinese rather than as a generic boulevard.

use urban::ModernRoadClass;

use crate::math::{Path, Rng, Vec2, Vec3};
use crate::mesh::{GroupStyle, Instance, MeshBuilder, box_at};
use crate::model::{bar, rounded, skin, turn};
use crate::network::{Junction, Network};
use crate::street::level;

/// Every furniture prototype key, and the budget for each per city.
pub const CATENARY_BUDGET: usize = 620;

fn declare(builder: &mut MeshBuilder) {
    for material in [
        "steel",
        "pole.concrete",
        "pole.wood",
        "wire",
        "sign.blue",
        "sign.crossing",
        "barrier.concrete",
        "rail.steel",
        "hedge",
    ] {
        builder.style(
            material,
            GroupStyle {
                cast_shadow: true,
                receive_shadow: true,
                alpha_cutout: false,
                dynamic: false,
            },
        );
    }
    for material in ["sign.blue", "sign.crossing"] {
        builder.style(
            material,
            GroupStyle {
                cast_shadow: false,
                receive_shadow: true,
                alpha_cutout: false,
                dynamic: false,
            },
        );
    }
}

/// Yaw that makes a prototype's **local `+X` axis** point along `direction`.
///
/// The renderer writes `dummy.rotation.set(0, yaw, 0)` and three.js maps a local
/// `+X` axis to `(cos yaw, 0, -sin yaw)` in the `(x, z)` ground plane — so the
/// yaw is `atan2(-z, x)`, *not* the plan bearing `atan2(z, x)`.  The two differ
/// by the sign of the `z` component, which puts a car on a north-south street
/// facing backwards and a railing on a diagonal at twice the error.  Every
/// placement in this file goes through one of the two helpers below so the
/// convention is stated once.
pub fn yaw_along_x(direction: Vec2) -> f32 {
    (-direction.y).atan2(direction.x)
}

/// Yaw that makes a prototype's **local `+Z` axis** point along `direction`.
///
/// three.js maps a local `+Z` axis to `(sin yaw, 0, cos yaw)`, so the yaw is
/// `atan2(x, z)`.  A road lamp is authored this way — its bracket arm reaches
/// out along `+Z` over the carriageway.
pub fn yaw_along_z(direction: Vec2) -> f32 {
    direction.x.atan2(direction.y)
}

/// Metric dimensions for a tapered street column. Reach is measured to the
/// centre of the optical panel. Single arms face +Z in the prototype.
pub(crate) struct RoadLamp {
    pub height: f32,
    pub reach: f32,
    pub double: bool,
}

const KERB_LAMP: RoadLamp = RoadLamp {
    height: 9.,
    reach: 2.4,
    double: false,
};
const MEDIAN_LAMP: RoadLamp = RoadLamp {
    height: 12.,
    reach: 2.8,
    double: true,
};

/// Conservative cylindrical clearance about the full fitting, including the
/// outer end of the housing. Test the local height of each ramp segment.
pub(crate) fn clears_decks<'a>(
    decks: impl IntoIterator<Item = &'a crate::network::Road>,
    base: Vec3,
    height: f32,
    reach: f32,
) -> bool {
    let p = Vec2::new(base.x, base.z);
    decks.into_iter().all(|road| {
        let depth = if road.bridge {
            crate::street::river_girder_depth(road.deck_thickness)
        } else if road.is_motorway() {
            if road.oneway { 1.6 } else { 2.1 }
        } else {
            road.deck_thickness
        };
        let clearance = road.half_width() + reach + 0.4;
        road.carriageway.points().windows(2).all(|ab| {
            let [a, b] = [ab[0], ab[1]];
            if a.y.min(b.y) > base.y + height + depth + 0.3
                || (p.x - a.x.min(b.x)) < -clearance
                || p.x - a.x.max(b.x) > clearance
                || (p.y - a.z.min(b.z)) < -clearance
                || p.y - a.z.max(b.z) > clearance
            {
                return true;
            }
            crate::math::point_segment_distance(p, Vec2::new(a.x, a.z), Vec2::new(b.x, b.z))
                > clearance
        })
    })
}

const ZINC: [f32; 3] = [0.27, 0.30, 0.32];
const CAST: [f32; 3] = [0.13, 0.15, 0.16];
const GASKET: [f32; 3] = [0.025, 0.030, 0.035];
const OPTIC: [f32; 3] = [0.83, 0.86, 0.84];
const UP: Vec3 = Vec3::new(0., 1., 0.);

impl RoadLamp {
    /// Street prototypes and baked bridge lamps share the same fittings.
    /// Bridge lamps omit the small fasteners and door on the inaccessible side.
    pub(crate) fn build(
        &self,
        b: &mut MeshBuilder,
        key: &str,
        base: Vec3,
        across: Vec2,
        on_deck: bool,
    ) {
        b.style(
            key,
            GroupStyle {
                cast_shadow: true,
                ..Default::default()
            },
        );
        let z = Vec3::from_plan(across.normalize(), 0.);
        let x = UP.cross(z);
        let at = |u: f32, h: f32, v: f32| base + x * u + UP * h + z * v;
        let r = if self.double { 0.15 } else { 0.12 };
        let tip = if self.double { 0.07 } else { 0.06 };
        let top = self.height - 0.19;
        // Anchor plate, grout bed and nuts on a square bolt pattern.
        let half = r + 0.058;
        let square = |d: f32, h: f32| [at(-d, h, -d), at(-d, h, d), at(d, h, d), at(d, h, -d)];
        let plate = square(half, 0.065);
        let foot = square(half + 0.012, 0.);
        for i in 0..4 {
            let j = (i + 1) % 4;
            b.quad(key, foot[i], foot[j], plate[j], plate[i], Some(CAST));
            if !on_deck {
                let c = plate[i].lerp(at(0., 0.065, 0.), 0.23);
                let rim: [_; 6] = std::array::from_fn(|k| {
                    let (sin, cos) = (k as f32 * std::f32::consts::TAU / 6.).sin_cos();
                    c + UP * 0.032 + (x * cos - z * sin) * 0.021
                });
                for k in 0..6 {
                    let j = (k + 1) % 6;
                    b.quad(
                        key,
                        rim[k] - UP * 0.032,
                        rim[j] - UP * 0.032,
                        rim[j],
                        rim[k],
                        Some(CAST),
                    );
                }
                b.fan(key, &rim, Some(ZINC), UP);
            }
        }
        b.quad(key, plate[0], plate[1], plate[2], plate[3], Some(ZINC));

        // Octagonal folded shaft. Cut the rear flat at service height and
        // return its four edges to a recessed cover facing the footway.
        let section = |h: f32| -> [_; 8] {
            let radius = r + (tip - r) * (h - 0.065) / (top - 0.065);
            std::array::from_fn(|i| {
                let (s, c) = ((i as f32 - 0.5) * std::f32::consts::FRAC_PI_4).sin_cos();
                at(radius * s, h, -radius * c)
            })
        };
        let low = section(0.065);
        let mut high = section(top);
        for i in 0..8 {
            let j = (i + 1) % 8;
            if i != 0 || on_deck {
                b.quad(key, low[i], high[i], high[j], low[j], Some(ZINC));
                continue;
            }
            let door_y = if self.double { 1.1 } else { 0.57 };
            let a = section(door_y);
            let d = section(door_y + 0.42);
            b.quad(key, low[i], a[i], a[j], low[j], Some(ZINC));
            b.quad(key, d[i], high[i], high[j], d[j], Some(ZINC));
            let rim = [a[i], d[i], d[j], a[j]];
            let inner = rim.map(|p| p + z * 0.009);
            for k in 0..4 {
                let l = (k + 1) % 4;
                b.quad(key, rim[k], rim[l], inner[l], inner[k], Some(GASKET));
            }
            b.quad(key, inner[0], inner[1], inner[2], inner[3], Some(CAST));
            let lock = inner[1].lerp(inner[2], 0.5) - UP * 0.046 - z * 0.002;
            let stud = |u: f32, h: f32| lock + x * u + UP * h;
            b.quad(
                key,
                stud(-0.01, -0.01),
                stud(-0.01, 0.01),
                stud(0.01, 0.01),
                stud(0.01, -0.01),
                Some(ZINC),
            );
        }
        high.reverse();
        b.fan(key, &high, Some(CAST), UP);
        let shoulder = at(0., self.height - 0.44, 0.);
        let collar = |i: usize, h: f32| {
            let (s, c) = (i as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
            shoulder + UP * h + (x * c - z * s) * (tip + 0.014)
        };
        for i in 0..8 {
            let j = (i + 1) % 8;
            b.quad(
                key,
                collar(i, -0.09),
                collar(j, -0.09),
                collar(j, 0.09),
                collar(i, 0.09),
                Some(CAST),
            );
        }
        self.arm(b, key, shoulder, x, z);
        if self.double {
            self.arm(b, key, shoulder, -x, -z);
        }
    }

    fn arm(&self, b: &mut MeshBuilder, key: &str, shoulder: Vec3, x: Vec3, z: Vec3) {
        // The upsweep flattens at the slip fitter so both lenses face down.
        let tip = shoulder + z * self.reach + UP * 0.44;
        let ring = |centre: Vec3, radius: f32| -> [_; 6] {
            std::array::from_fn(|i| {
                let (s, c) = (i as f32 * std::f32::consts::TAU / 6.).sin_cos();
                centre + (x * c + UP * s) * radius
            })
        };
        let mut prev = ring(shoulder, 0.056);
        for (p, r, colour) in [
            (tip - z * 0.88 - UP * 0.06, 0.040, ZINC),
            (tip - z * 0.64, 0.034, ZINC),
            (tip - z * 0.62, 0.051, CAST),
            (tip - z * 0.40, 0.051, CAST),
        ] {
            let next = ring(p, r);
            for i in 0..6 {
                let j = (i + 1) % 6;
                b.quad(key, prev[i], prev[j], next[j], next[i], Some(colour));
            }
            prev = next;
        }

        // Die-cast shell with tapered driver compartment, bevel and gasket.
        let outline = |h: f32, scale: f32| {
            [
                (-0.092, -0.48),
                (-0.165, -0.26),
                (-0.165, 0.2),
                (-0.12, 0.27),
                (0.12, 0.27),
                (0.165, 0.2),
                (0.165, -0.26),
                (0.092, -0.48),
            ]
            .map(|(u, v)| tip + x * (u * scale) + UP * h + z * (v * scale))
        };
        let bottom = outline(-0.064, 0.94);
        let lip = outline(-0.045, 1.);
        let lid = outline(0.020, 1.);
        let back = outline(0.078, 0.78);
        for (a, d, tint) in [(bottom, lip, GASKET), (lip, lid, CAST), (lid, back, ZINC)] {
            for i in 0..8 {
                let j = (i + 1) % 8;
                b.quad(key, a[i], a[j], d[j], d[i], Some(tint));
            }
        }
        b.fan(key, &back, Some(ZINC), UP);
        // A recessed optical tray with two sealed modules and a narrow rib.
        let lens = |u: f32, v: f32| tip + x * u - UP * 0.056 + z * v;
        let tray = [
            lens(-0.122, -0.2),
            lens(-0.122, 0.2),
            lens(0.122, 0.2),
            lens(0.122, -0.2),
        ];
        for k in 0..4 {
            let i = k * 2;
            b.quad(
                key,
                bottom[i + 1],
                tray[k],
                tray[(k + 1) % 4],
                bottom[(i + 2) % 8],
                Some(CAST),
            );
            b.tri_flat(key, bottom[i], tray[k], bottom[i + 1], Some(CAST));
        }
        for (a, d, tint) in [
            (-0.2, -0.01, OPTIC),
            (-0.01, 0.01, GASKET),
            (0.01, 0.2, OPTIC),
        ] {
            b.quad(
                key,
                lens(-0.122, a),
                lens(0.122, a),
                lens(0.122, d),
                lens(-0.122, d),
                Some(tint),
            );
        }
    }
}

/// A solid of revolution about a vertical axis through `at`: `profile` is
/// (radius, height) from the bottom up.
fn lathe(builder: &mut MeshBuilder, key: &str, at: Vec3, profile: &[(f32, f32)], sides: u8) {
    // Each step of a turned profile is its own band, so a collar keeps its
    // crisp edge; bands are round, not faceted.
    let sides = if sides >= 8 { 28 } else { 12 };
    for w in profile.windows(2) {
        turn(
            builder,
            key,
            at,
            Vec3::new(0.0, 1.0, 0.0),
            &[w[0], w[1]],
            sides,
        );
    }
}

/// A turned profile as one curved surface (a bud, a lantern), not a stack of bands.
fn lathe_round(
    builder: &mut MeshBuilder,
    key: &str,
    at: Vec3,
    profile: &[(f32, f32)],
    sides: usize,
) {
    turn(
        builder,
        key,
        at,
        Vec3::new(0.0, 1.0, 0.0),
        &rounded(profile, 5),
        sides,
    );
}

/// The ornamental footway lamp of a Chinese town's main streets (玉兰灯):
/// a dark fluted column about 5.5 m tall, a cluster of white magnolia-bud
/// globes on curved arms at its head, and on Xinjiang's streets paired strings of red
/// lanterns hung from brackets half way up. True metres, scale 1. Three
/// prototypes share one transform: the metal, the globes and the lanterns.
fn deco_lamp(builder: &mut MeshBuilder) {
    declare(builder);
    let (metal, globe, lantern) = (
        "furniture/lamp.deco",
        "furniture/lamp.globe",
        "furniture/lantern",
    );
    let o = Vec3::new(0.0, 0.0, 0.0);
    // Plinth, column and collars.
    lathe(
        builder,
        metal,
        o,
        &[
            (0.2, 0.0),
            (0.2, 0.35),
            (0.15, 0.45),
            (0.1, 0.6),
            (0.075, 0.7),
        ],
        10,
    );
    bar(
        builder,
        metal,
        Vec3::new(0.0, 0.7, 0.0),
        Vec3::new(0.0, 5.0, 0.0),
        0.075,
        0.055,
        10,
    );
    for y in [2.4_f32, 4.85] {
        lathe(
            builder,
            metal,
            Vec3::new(0.0, y, 0.0),
            &[(0.06, 0.0), (0.1, 0.06), (0.1, 0.12), (0.06, 0.18)],
            10,
        );
    }
    // A magnolia bud: narrow at the cup, fullest a third of the way up, to a
    // rounded point.
    let bud = |r: f32| -> Vec<(f32, f32)> {
        [
            (0.35, 0.0),
            (0.85, 0.12),
            (1.0, 0.32),
            (0.92, 0.55),
            (0.62, 0.8),
            (0.0, 1.0),
        ]
        .iter()
        .map(|(a, b)| (a * r, b * r * 3.4))
        .collect()
    };
    // The crown: a central bud, and six arms curving out and up to six more.
    lathe_round(builder, globe, Vec3::new(0.0, 5.18, 0.0), &bud(0.16), 28);
    lathe(
        builder,
        metal,
        Vec3::new(0.0, 5.0, 0.0),
        &[(0.06, 0.0), (0.09, 0.1), (0.07, 0.18)],
        8,
    );
    for k in 0..6 {
        let a = k as f32 / 6.0 * std::f32::consts::TAU;
        let (c, s) = (a.cos(), a.sin());
        let p = |r: f32, y: f32| Vec3::new(c * r, y, s * r);
        let arm = [p(0.0, 4.8), p(0.28, 4.86), p(0.48, 4.98), p(0.56, 5.12)];
        for w in arm.windows(2) {
            bar(builder, metal, w[0], w[1], 0.022, 0.02, 5);
        }
        lathe(
            builder,
            metal,
            p(0.56, 5.1),
            &[(0.03, 0.0), (0.06, 0.06)],
            6,
        );
        lathe_round(builder, globe, p(0.56, 5.16), &bud(0.11), 24);
    }
    // Two lantern strings across the footway's line (local ±X), each on a short
    // bracket: a red drum with gold caps and a tassel.
    for side in [-1.0_f32, 1.0] {
        let x = side * 0.42;
        bar(
            builder,
            metal,
            Vec3::new(0.0, 3.55, 0.0),
            Vec3::new(x, 3.6, 0.0),
            0.018,
            0.015,
            5,
        );
        let top = Vec3::new(x, 3.0, 0.0);
        bar(
            builder,
            metal,
            Vec3::new(x, 3.6, 0.0),
            top + Vec3::new(0.0, 0.5, 0.0),
            0.006,
            0.006,
            4,
        );
        for tier in 0..3 {
            let top = top + Vec3::new(0., -0.56 * tier as f32, 0.);
            lathe(
                builder,
                metal,
                top + Vec3::new(0.0, 0.44, 0.0),
                &[(0.08, 0.0), (0.08, 0.06)],
                10,
            );
            // The lantern: a silk skin over bamboo ribs, so it bulges between
            // sixteen ribs instead of being a turned solid.
            {
                let profile = rounded(
                    &[
                        (0.08, 0.0),
                        (0.17, 0.05),
                        (0.22, 0.14),
                        (0.235, 0.22),
                        (0.22, 0.3),
                        (0.17, 0.39),
                        (0.08, 0.44),
                    ],
                    3,
                );
                let around = 48;
                let rings: Vec<Vec<Vec3>> = profile
                    .iter()
                    .map(|(r, y)| {
                        (0..around)
                            .map(|k| {
                                let angle = k as f32 / around as f32 * std::f32::consts::TAU;
                                let fold =
                                    (0.5 + 0.5 * (angle * 16. + 0.07 * (y * 33.).sin()).cos()).powi(3);
                                let rib = 1. - 0.054 * fold + 0.006 * (angle * 32. + y * 24.).sin();
                                top + Vec3::new(angle.cos() * r * rib, *y, angle.sin() * r * rib)
                            })
                            .collect()
                    })
                    .collect();
                skin(builder, lantern, &rings);
            }
            lathe(
                builder,
                metal,
                top + Vec3::new(0.0, -0.06, 0.0),
                &[(0.08, 0.0), (0.08, 0.06)],
                10,
            );
        }
        let top = top + Vec3::new(0., -1.12, 0.);
        // Silk cords gather under the lower ferrule and fan out under
        // gravity. Keep the ends independent, with staggered lengths.
        lathe(
            builder,
            lantern,
            top,
            &[
                (0.015, -0.058),
                (0.026, -0.083),
                (0.019, -0.108),
                (0.023, -0.119),
            ],
            12,
        );
        for k in 0..32 {
            let a = k as f32 * 2.399963;
            let (sn, cs) = a.sin_cos();
            let r = 0.012 + 0.026 * ((k as f32 + 0.5) / 32.).sqrt();
            let root = top + Vec3::new(cs * r * 0.46, -0.115, sn * r * 0.46);
            let end = top + Vec3::new(cs * r, -0.34 + 0.012 * (a * 2.4).sin(), sn * r);
            bar(builder, lantern, root, end, 0.004, 0.0025, 4);
        }
    }
}

/// Where along a median its lamps stand, so the planting leaves them room.
pub const MEDIAN_LAMP_FIRST_M: f32 = 17.5;
pub const MEDIAN_LAMP_EVERY_M: f32 = 35.0;

/// True within `clear` metres of a median lamp's station.
pub fn near_median_lamp(station: f32, clear: f32) -> bool {
    let k = ((station - MEDIAN_LAMP_FIRST_M) / MEDIAN_LAMP_EVERY_M).round();
    k >= 0.0 && (station - MEDIAN_LAMP_FIRST_M - k * MEDIAN_LAMP_EVERY_M).abs() < clear
}

/// A median wide enough for a lamp column and its planting.
pub const MEDIAN_LAMP_MIN_M: f32 = 2.0;

/// A utility pole with two cross-arms and a transformer, at unit height.
fn utility_pole(builder: &mut MeshBuilder, key: &str) {
    declare(builder);
    // Unit height, placed with its height as the `y` scale alone: across, it
    // is in true metres, a spun-concrete pole 0.30 m at the foot and 0.19 m
    // at the head, with cross-arms 3.8 m and 3.0 m long. Scaled whole by its
    // height it was a slab two metres thick.
    bar(
        builder,
        key,
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        0.15,
        0.095,
        8,
    );
    for (height, span) in [(POLE_ARM_TOP, POLE_SPAN_TOP), (POLE_ARM_LOW, POLE_SPAN_LOW)] {
        builder.quad(
            key,
            Vec3::new(-span, height, 0.0),
            Vec3::new(span, height, 0.0),
            Vec3::new(span, height + 0.012, 0.0),
            Vec3::new(-span, height + 0.012, 0.0),
            None,
        );
    }
}

/// The cross-arms: heights as shares of the pole, half-spans in metres.
const POLE_ARM_TOP: f32 = 0.90;
const POLE_ARM_LOW: f32 = 0.80;
const POLE_SPAN_TOP: f32 = 1.9;
const POLE_SPAN_LOW: f32 = 1.5;

/// A kerbside bollard: the thing that stops a pedestrian mount the carriageway
/// at a junction mouth, and that the source renderer placed on the walk ring.
///
/// The two raised bands are retroreflective tape at the heights a driver's eye
/// actually sweeps.  They are a separate ring of slightly larger radius so they
/// catch a headlight as a bright dot rather than merging into the post, and they
/// are the difference between a kerb line that reads at night and one that
/// does not.
fn bollard(builder: &mut MeshBuilder, key: &str) {
    declare(builder);
    bar(
        builder,
        key,
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 0.78, 0.0),
        0.085,
        0.078,
        8,
    );
    for height in [0.60_f32, 0.70] {
        bar(
            builder,
            key,
            Vec3::new(0.0, height, 0.0),
            Vec3::new(0.0, height + 0.055, 0.0),
            0.092,
            0.092,
            8,
        );
    }
    bar(
        builder,
        key,
        Vec3::new(0.0, 0.78, 0.0),
        Vec3::new(0.0, 0.83, 0.0),
        0.088,
        0.088,
        8,
    );
}

/// A stainless-steel rubbish bin: a drum with a swing lid and a liner ring.
///
/// Bins are the single most numerous piece of street furniture in a Chinese
/// district and the previous layer had none, which is a large part of why its
/// footways read as empty corridors rather than as lived-in streets.  They come
/// in pairs on most footways, which is what the placement does.
fn rubbish_bin(builder: &mut MeshBuilder, key: &str) {
    declare(builder);
    // The drum, 700 mm across and 900 mm tall, with a slight taper.
    bar(
        builder,
        key,
        Vec3::new(0.0, 0.06, 0.0),
        Vec3::new(0.0, 0.88, 0.0),
        0.30,
        0.35,
        12,
    );
    // A foot ring and a rolled rim, so it is a bin and not a cylinder.
    bar(
        builder,
        key,
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 0.07, 0.0),
        0.26,
        0.26,
        10,
    );
    // The lid, tilted back on its hinge — the pose every street bin is in.
    box_at(
        builder,
        key,
        Vec2::new(0.0, -0.10),
        0.95,
        0.76,
        0.05,
        0.34,
        0.0,
    );
    // A liner bag collar showing above the rim.
    bar(
        builder,
        key,
        Vec3::new(0.0, 0.86, 0.0),
        Vec3::new(0.0, 0.90, 0.0),
        0.30,
        0.26,
        12,
    );
}

/// A public telephone kiosk: the box-with-a-canopy form that lines a Chinese
/// footway every 200 m or so, and one of the strongest "this is China, not
/// anywhere else" cues in the whole scene at street level.
///
/// It is a separate prototype rather than a scaled bus shelter because the
/// silhouettes are opposite — the kiosk is tall, narrow and opaque, the shelter is
/// low, wide and glazed — and a scaled shelter reads as neither.
fn phone_kiosk(builder: &mut MeshBuilder, key: &str) {
    declare(builder);
    // A 1.1 x 0.9 m cabin, closed on three sides, with a glazed front.
    box_at(
        builder,
        key,
        Vec2::new(0.0, 0.0),
        1.10,
        1.10,
        2.20,
        0.90,
        0.0,
    );
    // The canopy: a slab that oversails on all four sides, which is the whole
    // silhouette.
    box_at(
        builder,
        key,
        Vec2::new(0.0, 0.0),
        2.28,
        1.44,
        0.10,
        1.24,
        0.0,
    );
    // A fascia under the canopy, and the light box the sign would be on.
    box_at(
        builder,
        key,
        Vec2::new(0.0, 0.60),
        2.16,
        1.20,
        0.16,
        0.06,
        0.0,
    );
    // Four feet, so it stands on the footway rather than being let into it.
    for (x, z) in [(0.44, 0.34), (-0.44, 0.34), (0.44, -0.34), (-0.44, -0.34)] {
        bar(
            builder,
            key,
            Vec3::new(x, 0.0, z),
            Vec3::new(x, 0.14, z),
            0.06,
            0.06,
            5,
        );
    }
}

/// A welded three-metre panel. Give the rails depth so they remain visible
/// looking down the street. A half-post at each end closes isolated runs.
fn railing_segment(builder: &mut MeshBuilder, key: &str) {
    declare(builder);
    for y in [0.22, 1.02] {
        box_at(builder, key, Vec2::new(0., 0.), y, 3., 0.048, 0.045, 0.);
    }
    for x in [-1.48, 1.48] {
        box_at(builder, key, Vec2::new(x, 0.), 0.53, 0.04, 1.06, 0.065, 0.);
        box_at(
            builder,
            key,
            Vec2::new(x, 0.),
            0.058,
            0.04,
            0.116,
            0.134,
            0.,
        );
    }
    for i in 1..18 {
        let x = -1.5 + i as f32 / 6.;
        bar(
            builder,
            key,
            Vec3::new(x, 0.24, 0.),
            Vec3::new(x, 1.0, 0.),
            0.011,
            0.011,
            4,
        );
    }
}

/// Mount the ends, rather than the midpoint, on the kerb line. The horizontal
/// span follows mitres and widening while panel height stays independent.
fn railing_run(
    builder: &mut MeshBuilder,
    road: &crate::network::Road,
    offset: f32,
    margin: f32,
    median: bool,
) -> usize {
    let path = &road.carriageway;
    let run = path.length() - 2. * margin;
    if run < 1.2 {
        return 0;
    }
    let count = (run / 3.).round().max(1.) as usize;
    let (base, height, tint) = if median {
        (level::MEDIAN, 0.89, [1.04, 1.02, 0.96])
    } else {
        (level::KERB, 1., [1.; 3])
    };
    let point = |i| {
        let s = margin + run * (i as f32 / count as f32);
        path.offset_at(s, road.kerbside(s, offset), 0.)
    };
    let mut placed = 0;
    for i in 0..count {
        let a = point(i);
        let b = point(i + 1);
        let direction = Vec2::new(b.x - a.x, b.z - a.z);
        let length = direction.length();
        if !(0.5..=5.).contains(&length) {
            continue;
        }
        let mid = (a + b) * 0.5;
        let mut instance =
            Instance::new(mid.x, base + mid.y, mid.z, yaw_along_x(direction), 1., tint);
        instance.scale_x = length / 3.;
        instance.scale_y = height;
        builder.add_instance("furniture/railing", instance);
        placed += 1;
    }
    placed
}

/// Per approach, pack six 3-bit lane masks into two instance channels and
/// their count into the third. Slot zero is the driver's leftmost lane.
fn guide_lanes(network: &Network, road: &crate::network::Road, at_start: bool) -> Option<[f32; 3]> {
    use crate::{network::LaneUse, spec::Movement};
    let node = if at_start {
        road.from_node
    } else {
        road.to_node
    };
    let junction = network.junction(node)?;
    if junction.ports.len() < 3 || junction.roundabout {
        return None;
    }
    let mut masks = [0u32; 6];
    let mut count = 0;
    for lane in road.lane_ids.iter().filter_map(|id| network.lane(id)) {
        if lane.to_node != node || matches!(lane.use_kind, LaneUse::Bike | LaneUse::Shoulder) {
            continue;
        }
        let mask = masks.get_mut(lane.index as usize)?;
        for movement in &lane.allowed {
            *mask |= match movement {
                Movement::Left => 1,
                Movement::Straight => 2,
                Movement::Right => 4,
                Movement::UTurn => 0,
            };
        }
        count += 1;
    }
    if !(2..=6).contains(&count) || masks[..count].contains(&0) {
        return None;
    }
    let pack = |i: usize| masks[i] | masks[i + 1] << 3 | masks[i + 2] << 6;
    Some([pack(0), pack(3), count as u32].map(|n| 1. - n as f32 / 1024.))
}

/// A blue guide sign on two posts, facing along the street.
fn guide_sign(builder: &mut MeshBuilder, key: &str) {
    declare(builder);
    // Put the broadest section of each pole behind the face at z = +0.03.
    for post in [-1.4_f32, 1.4] {
        bar(
            builder,
            key,
            Vec3::new(post, 0.0, -0.035),
            Vec3::new(post, 3.4, -0.035),
            0.055,
            0.045,
            5,
        );
    }
    // A backing panel connects the two posts to the reflective face.
    box_at(
        builder,
        key,
        Vec2::new(0., 0.01),
        2.9,
        3.11,
        1.01,
        0.028,
        0.,
    );
    builder.quad(
        key,
        Vec3::new(-1.55, 2.4, 0.03),
        Vec3::new(1.55, 2.4, 0.03),
        Vec3::new(1.55, 3.4, 0.03),
        Vec3::new(-1.55, 3.4, 0.03),
        None,
    );
}

/// A pedestrian-crossing warning sign.
fn crossing_sign(builder: &mut MeshBuilder, key: &str) {
    declare(builder);
    bar(
        builder,
        key,
        Vec3::new(0.0, 0.0, -0.035),
        Vec3::new(0.0, 2.4, -0.035),
        0.05,
        0.04,
        5,
    );
    box_at(
        builder,
        key,
        Vec2::new(0., 0.01),
        2.2,
        0.85,
        0.61,
        0.028,
        0.,
    );
    builder.quad(
        key,
        Vec3::new(-0.42, 1.9, 0.03),
        Vec3::new(0.42, 1.9, 0.03),
        Vec3::new(0.42, 2.5, 0.03),
        Vec3::new(-0.42, 2.5, 0.03),
        None,
    );
}

/// GB 5768.2-2009's 环岛行驶 (a mandatory sign): a blue disc, 800 mm across
/// for a 30–40 km/h street, on a post with its centre 2.3 m up, the board in
/// the prototype's XY plane facing local `+Z`.
fn roundabout_sign(builder: &mut MeshBuilder, key: &str) {
    declare(builder);
    bar(
        builder,
        key,
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 2.3, 0.0),
        0.04,
        0.035,
        6,
    );
    let centre = Vec3::new(0.0, 2.3, 0.03);
    let rim: Vec<Vec3> = (0..24)
        .map(|k| {
            let angle = k as f32 / 24.0 * std::f32::consts::TAU;
            centre + Vec3::new(angle.cos() * 0.4, angle.sin() * 0.4, 0.0)
        })
        .collect();
    for k in 0..rim.len() {
        builder.tri_flat(key, centre, rim[k], rim[(k + 1) % rim.len()], None);
    }
}

/// The sign's three white arrows chasing one another anticlockwise as the
/// driver facing it sees it (local `+X` to the right, `+Y` up).
fn roundabout_glyph(builder: &mut MeshBuilder, key: &str) {
    declare(builder);
    let at = |angle: f32, r: f32| Vec3::new(angle.cos() * r, 2.3 + angle.sin() * r, 0.036);
    let (radius, half) = (0.22_f32, 0.035_f32);
    for arrow in 0..3 {
        let start = arrow as f32 / 3.0 * std::f32::consts::TAU + 0.5;
        let (sweep, steps) = (1.15_f32, 6);
        for k in 0..steps {
            let (a0, a1) = (
                start + sweep * k as f32 / steps as f32,
                start + sweep * (k + 1) as f32 / steps as f32,
            );
            builder.quad(
                key,
                at(a0, radius - half),
                at(a1, radius - half),
                at(a1, radius + half),
                at(a0, radius + half),
                None,
            );
        }
        let tip = start + sweep + 0.42;
        builder.tri_flat(
            key,
            at(start + sweep, radius - 0.09),
            at(tip, radius),
            at(start + sweep, radius + 0.09),
            None,
        );
    }
}

/// The steel truss and lane board share a transform. Scale only across
/// the road to place each post 0.9 m behind its widened kerb.
fn gantry_steel(builder: &mut MeshBuilder, key: &str) {
    declare(builder);
    let span = 16.5_f32;
    for side in [-1.0_f32, 1.0] {
        bar(
            builder,
            key,
            Vec3::new(side * span, 0.0, 0.0),
            Vec3::new(side * span, 7.45, 0.0),
            0.14,
            0.10,
            7,
        );
    }
    for y in [6.6_f32, 7.45] {
        bar(
            builder,
            key,
            Vec3::new(-span, y, 0.0),
            Vec3::new(span, y, 0.0),
            0.07,
            0.07,
            2,
        );
    }
    let mut x = -span;
    while x <= span + 0.01 {
        bar(
            builder,
            key,
            Vec3::new(x, 6.6, 0.0),
            Vec3::new(x, 7.45, 0.0),
            0.05,
            0.05,
            4,
        );
        x += 33.0 / 14.0;
    }
    // Only the arriving carriageway gets a lane diagram. Its own truss
    // hangers carry the aluminium back and the painted face.
    let centre = 6.5;
    for x in [centre - 1.2, centre + 1.2] {
        bar(
            builder,
            key,
            Vec3::new(x, 5.6, -0.08),
            Vec3::new(x, 6.65, -0.08),
            0.06,
            0.06,
            5,
        );
    }
    box_at(
        builder,
        key,
        Vec2::new(centre, 0.),
        5.8,
        3.50,
        1.30,
        0.05,
        0.,
    );
}

/// The gantry's facing boards, in guide-sign blue. Same transform as
/// [`gantry_steel`]; see that prototype for the structure.
fn gantry_boards(builder: &mut MeshBuilder, key: &str) {
    declare(builder);
    let centre = 6.5;
    builder.quad(
        key,
        Vec3::new(centre - 1.7, 5.15, 0.03),
        Vec3::new(centre + 1.7, 5.15, 0.03),
        Vec3::new(centre + 1.7, 6.45, 0.03),
        Vec3::new(centre - 1.7, 6.45, 0.03),
        None,
    );
}

/// A bus shelter: platform, canopy, two posts and an ad panel.
fn bus_shelter(builder: &mut MeshBuilder, key: &str) {
    declare(builder);
    box_at(builder, key, Vec2::new(0.0, 0.0), 0.07, 6.2, 0.14, 2.4, 0.0);
    box_at(
        builder,
        key,
        Vec2::new(0.0, -0.3),
        2.35,
        4.6,
        0.12,
        1.7,
        0.0,
    );
    for post in [-2.2_f32, 2.2] {
        bar(
            builder,
            key,
            Vec3::new(post, 0.0, 0.7),
            Vec3::new(post, 2.3, 0.7),
            0.06,
            0.06,
            5,
        );
    }
    box_at(
        builder,
        key,
        Vec2::new(-2.9, -1.0),
        1.2,
        0.12,
        1.9,
        1.1,
        0.0,
    );
}

/// A parked car, authored facing `+X` at unit length, used for both the parked
/// fleet and the traffic simulation.
/// A compact saloon, the commonest car on a Chinese street (a Lavida, a Sylphy,
/// a Corolla: 4.67 m long, 1.81 m wide, 1.47 m high on a 2.69 m wheelbase and
/// 0.63 m wheels). Authored nose along local `+X`, up `+Y`, so `yaw_along_x`
/// points it down its lane; its wheels stand on `y = 0`.

/// The ornamental lamps down both footways, in facing pairs every 25 m, set
/// back from the kerb by the width of the lamp's lanterns.
fn deco_lamps(
    road: &crate::network::Road,
    decks: &[&crate::network::Road],
    path: &Path,
    kerb: f32,
    builder: &mut MeshBuilder,
    output: &mut FurnitureOutput,
) {
    let length = path.length();
    let promenade = crate::trees::garden::wide_strip(road);
    let mut station = DECO_LAMP_FIRST_M;
    while station < length - 12.0 {
        let along = path.tangent_at(station);
        for side in [-1.0_f32, 1.0] {
            let offset = side * (kerb + if promenade { 1.05 } else { 0.75 });
            let mut point = path.mitred_at(station, road.kerbside(station, offset));
            point.y += level::KERB;
            let scale = if promenade { 1.77 } else { 1. };
            if !clears_decks(decks.iter().copied(), point, 5.75*scale, scale) {
                continue;
            }
            for key in [
                "furniture/lamp.deco",
                "furniture/lamp.globe",
                "furniture/lantern",
            ] {
                builder.add_instance(
                    key,
                    Instance::new(
                        point.x,
                        point.y,
                        point.z,
                        yaw_along_z(along),
                        scale,
                        [1.0, 1.0, 1.0],
                    ),
                );
            }
            output.lamps += 1;
        }
        station += DECO_LAMP_EVERY_M;
    }
}

/// The footway's lamp and pole stations, metres along.
const DECO_LAMP_FIRST_M: f32 = 12.0;
const DECO_LAMP_EVERY_M: f32 = 25.0;
const HIGH_LAMP_FIRST_M: f32 = 16.0;
const HIGH_LAMP_EVERY_M: f32 = 34.0;
const POLE_FIRST_M: f32 = 20.0;
const POLE_EVERY_M: f32 = 34.0;

/// Where `place` stands a lamp or a pole on a road's footways, as (station,
/// side): what a street tree must leave room for.
pub fn footway_obstacles(road: &crate::network::Road) -> Vec<(f32, f32)> {
    let length = road.carriageway.length();
    let mut out = Vec::new();
    if road.layer != 0
        || road.is_motorway()
        || length < 20.0
        || !matches!(
            road.class,
            ModernRoadClass::Arterial | ModernRoadClass::Collector
        )
    {
        return out;
    }
    let divided = road.section.median_metres >= MEDIAN_LAMP_MIN_M;
    if divided || road.class == ModernRoadClass::Collector {
        let mut station = DECO_LAMP_FIRST_M;
        while station < length - 12.0 {
            out.extend([(station, -1.0), (station, 1.0)]);
            station += DECO_LAMP_EVERY_M;
        }
    } else {
        let (mut station, mut side) = (HIGH_LAMP_FIRST_M, 1.0);
        while station < length - 16.0 {
            out.push((station, side));
            side = -side;
            station += HIGH_LAMP_EVERY_M;
        }
    }
    let mut station = POLE_FIRST_M;
    while station < length - 14.0 {
        out.push((station, 1.0));
        station += POLE_EVERY_M;
    }
    // The approach signs `place` stands at a junction end: the crossing sign
    // 10.5 m out, and the guide sign somewhere 27 to 34 m out, on both sides.
    for (crossing, base, toward) in [
        (road.crossing_start, 0.0_f32, 1.0_f32),
        (road.crossing_end, length, -1.0),
    ] {
        if !crossing {
            continue;
        }
        for out_m in [10.5_f32, 27.0, 29.3, 31.7, 34.0] {
            let station = base + toward * out_m;
            out.extend([(station, -1.0), (station, 1.0)]);
        }
    }
    out
}

/// Every prototype, built once per generation.
pub fn build_prototypes(builder: &mut MeshBuilder, fleet: u64) {
    build_street_prototypes(builder, Some(fleet))
}
pub(crate) fn build_street_prototypes(builder: &mut MeshBuilder, fleet: Option<u64>) {
    let axis = Vec2::new(0., 1.);
    KERB_LAMP.build(builder, "furniture/lamp", Vec3::default(), axis, false);
    MEDIAN_LAMP.build(
        builder,
        "furniture/lamp.double",
        Vec3::default(),
        axis,
        false,
    );
    deco_lamp(builder);
    utility_pole(builder, "furniture/pole");
    bollard(builder, "furniture/bollard");
    railing_segment(builder, "furniture/railing");
    guide_sign(builder, "furniture/sign.guide");
    crossing_sign(builder, "furniture/sign.crossing");
    roundabout_sign(builder, "furniture/sign.roundabout");
    roundabout_glyph(builder, "furniture/sign.glyph");
    gantry_steel(builder, "furniture/gantry.steel");
    gantry_boards(builder, "furniture/gantry.board");
    bus_shelter(builder, "furniture/shelter");
    rubbish_bin(builder, "furniture/bin");
    phone_kiosk(builder, "furniture/kiosk");
    if let Some(seed) = fleet {
        crate::car::build_prototypes(builder, seed);
    }
    for key in [
        "furniture/lamp",
        "furniture/lamp.double",
        "furniture/lamp.deco",
        "furniture/lamp.globe",
        "furniture/lantern",
        "furniture/pole",
        "furniture/bollard",
        "furniture/railing",
        "furniture/sign.guide",
        "furniture/sign.crossing",
        "furniture/sign.roundabout",
        "furniture/sign.glyph",
        "furniture/shelter",
        "furniture/bin",
        "furniture/kiosk",
    ] {
        builder.bind(key, key);
    }
    // The gantry gets its own lists.  It cannot share the railings' or the guide
    // signs': `bind` only says *which instance list* a group draws with, it does
    // not change the group's own `material` key, so sharing would have left every
    // gantry transform in a list nothing reads — and merging the geometry into
    // those groups instead would draw a truss at every railing.  Two lists and
    // two new material keys is the honest cost of one object; the renderer
    // bindings are requested in the report.
    builder.bind("furniture/gantry.steel", "furniture/gantry.steel");
    builder.bind("furniture/gantry.board", "furniture/gantry.board");
}

#[derive(Debug, Default, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FurnitureOutput {
    pub lamps: usize,
    pub poles: usize,
    pub bollards: usize,
    pub railings: usize,
    pub signs: usize,
    /// Everything that *encloses* something on the footway: bus shelters, public
    /// telephone kiosks and rubbish-bin pairs.  They share one field because they
    /// share one job — density of small structures along a footway — and because
    /// the payload schema is shared with the renderer, so the field list is fixed.
    pub shelters: usize,
    pub spans: usize,
}

/// Place every piece of furniture a city should have.
pub fn place(network: &Network, builder: &mut MeshBuilder, seed: u32) -> FurnitureOutput {
    place_distribution(network, builder, seed, false)
}

// A planted boulevard reserves the kerb for trees, with distribution
// services below grade. Omit a complete run, including its conductors.
pub(crate) fn place_distribution(
    network: &Network,
    builder: &mut MeshBuilder,
    seed: u32,
    underground_on_avenues: bool,
) -> FurnitureOutput {
    declare(builder);
    let mut rng = Rng::new(seed ^ 0xfa12);
    let mut output = FurnitureOutput::default();
    let mut spans = 0;
    // The last pole wired, as an actual world position and its cross-arm
    // heading. It used to be a `(road, station)` pair, which was the whole bug:
    // the station could only be re-evaluated against the *current* road's path and
    // the *current* side, so a wire whose two poles were on opposite sides of the
    // carriageway was drawn from a point where no pole stood. Carrying the real
    // endpoint makes that class of mistake unrepresentable rather than merely
    // unlikely.
    let mut previous_pole: Option<PoleTop> = None;
    let decks: Vec<_> = network.roads.iter().filter(|r| r.layer > 0).collect();

    for road in &network.roads {
        if road.layer != 0 || road.is_motorway() {
            continue;
        }
        let path = road.carriageway.clone();
        let length = path.length();
        if length < 20.0 {
            continue;
        }
        let section = road.section;
        let half = section.half_width();
        // `half_width()` is the ribbon edge (the property line), and the
        // sidewalk is *inside* it — so the kerb face sits at `half - sidewalk`.
        // Every roadside object anchors to the kerb, not to the ribbon edge:
        // anchoring to `half` pushed a whole generation of furniture metres
        // into the buildings.
        let sidewalk = section.sidewalk_metres.max(2.0);
        let kerb = half - sidewalk;
        let arterial = matches!(
            road.class,
            ModernRoadClass::Arterial | ModernRoadClass::Collector
        );

        // Lamps and poles alternate down one side, as they are actually built.
        if arterial {
            // Lamps go down **both** sides, alternating, because that is how a
            // Chinese arterial is lit and a one-sided lamp line reads as an
            // unfinished street. Poles do not alternate: a pole line is a
            // straight run in a line, and alternation is what produced wires
            // crossing the carriageway diagonally.
            // A divided road is lit from its median, and its footways by the
            // ornamental lamps; an undivided one from its kerbs.
            let divided = road.section.median_metres >= MEDIAN_LAMP_MIN_M;
            let promenade = crate::trees::garden::wide_strip(road);
            if divided && !promenade {
                let bed = crate::street::Carriageway::for_road(road, &network.spec);
                let mut station = MEDIAN_LAMP_FIRST_M;
                while station < length - 12.0 {
                    let point = bed.point(station, 0., level::MEDIAN);
                    let across = path.tangent_at(station).left_normal();
                    station += MEDIAN_LAMP_EVERY_M;
                    if !clears_decks(
                        decks.iter().copied(),
                        point,
                        MEDIAN_LAMP.height,
                        MEDIAN_LAMP.reach,
                    ) {
                        continue;
                    }
                    builder.add_instance(
                        "furniture/lamp.double",
                        Instance::new(
                            point.x,
                            point.y,
                            point.z,
                            yaw_along_z(across),
                            1.0,
                            [1.0, 1.0, 1.0],
                        ),
                    );
                    output.lamps += 1;
                }
            }
            if divided || road.class == ModernRoadClass::Collector {
                deco_lamps(road, &decks, &path, kerb, builder, &mut output);
            }
            let mut lamp_side = 1.0_f32;
            let mut station = if divided || road.class == ModernRoadClass::Collector {
                f32::INFINITY
            } else {
                HIGH_LAMP_FIRST_M
            };
            while station < length - 16.0 {
                let offset = lamp_side * (kerb + 0.55);
                let point = path.offset_at(station, road.kerbside(station, offset), level::KERB);
                // The bracket reaches *over the carriageway*, so the prototype's
                // local `+Z` axis is pointed back at the road.  The prototype is
                // at true metres, so the scale is 1.
                let toward_road = path.tangent_at(station).left_normal() * -lamp_side;
                lamp_side = -lamp_side;
                station += HIGH_LAMP_EVERY_M;
                if !clears_decks(
                    decks.iter().copied(),
                    point,
                    KERB_LAMP.height,
                    KERB_LAMP.reach,
                ) {
                    continue;
                }
                builder.add_instance(
                    "furniture/lamp",
                    Instance::new(
                        point.x,
                        point.y,
                        point.z,
                        yaw_along_z(toward_road),
                        1.0,
                        [1.0, 1.0, 1.0],
                    ),
                );
                output.lamps += 1;
            }

            // One pole line, on the right-hand kerb as the road is travelled.
            // Real pole lines do not alternate sides: they run in a straight
            // line, and the conductors hang between consecutive poles *in that
            // line*. Everything about the wires follows from this.
            let pole_side = 1.0_f32;
            let pole_offset = pole_side * (kerb + 1.9);
            let pole_height = 9.0_f32;
            let mut pole_station = POLE_FIRST_M;
            let underground =
                underground_on_avenues && road.has_sidewalk() && section.sidewalk_metres >= 2.4;
            while !underground && pole_station < length - 14.0 {
                let base =
                    path.offset_at(pole_station, road.kerbside(pole_station, pole_offset), 0.0);
                // The cross-arms run perpendicular to the line of poles, so the
                // conductors pass over the footway rather than over the road. The
                // prototype authors its arms along local +X, and a rotation of
                // `theta` about Y maps +X to `(cos t, 0, -sin t)`, so aligning
                // with the road's lateral `(t.y, -t.x)` gives `atan2(t.x, t.y)`.
                //
                // The code said that and then computed `atan2(t.y, t.x)`, which
                // maps +X to `(t.x, 0, -t.y)` — the *tangent*. So the arms were
                // lying along the road with the conductors strung on the pole
                // axis line, and `PoleTop::conductor` then displaced each wire
                // lengthwise by its own arm half-span, so successive spans were
                // offset from each other by a metre. Both the comment and the
                // code have to agree or the conductors do not meet the arms.
                let tangent = path.tangent_at(pole_station);
                let rotation = tangent.x.atan2(tangent.y);
                builder.add_instance(
                    "furniture/pole",
                    Instance {
                        scale_x: 1.0,
                        scale_z: 1.0,
                        ..Instance::new(
                            base.x,
                            level::KERB,
                            base.z,
                            rotation,
                            pole_height,
                            [1.0, 1.0, 1.0],
                        )
                    },
                );
                output.poles += 1;

                let top = PoleTop {
                    road: road.id,
                    base: Vec3::new(base.x, level::KERB, base.z),
                    // The arms are at prototype `y` 0.90 and 0.80 of a pole whose
                    // height *is* the instance's `y` scale, so the conductor hang
                    // points rise with the pole; their spans are in metres. Hard-coded offsets were the fourth
                    // defect: the wires floated about a metre inboard of the arm
                    // tips and touched nothing.
                    arm_top: POLE_ARM_TOP * pole_height,
                    arm_low: POLE_ARM_LOW * pole_height,
                    arm_span_top: POLE_SPAN_TOP,
                    arm_span_low: POLE_SPAN_LOW,
                    rotation,
                };
                if spans < CATENARY_BUDGET
                    && let Some(previous) = previous_pole
                    && previous.road == road.id
                {
                    spans += catenary(builder, &previous, &top, arterial);
                }
                previous_pole = Some(top);
                pole_station += POLE_EVERY_M;
            }
            // On landscaped boulevards the raised planted strips separate
            // both the opposing lanes and the pedestrian walk.
            if road.class == ModernRoadClass::Arterial && !promenade {
                for side in [-1.0_f32, 1.0] {
                    output.railings += railing_run(builder, road, side * (kerb + 0.35), 7., false);
                }
            }
            if section.has_median() && !promenade {
                // The kerb is the outer limit, not the centre of a post.
                let offset = (section.median_metres * 0.5 - 0.12).max(0.);
                output.railings += railing_run(builder, road, offset, 5., true);
            }
            // A guide sign and a crossing sign on the approach to each junction.
            for at_start in [true, false] {
                if at_start && !road.crossing_start {
                    continue;
                }
                if !at_start && !road.crossing_end {
                    continue;
                }
                let base = if at_start { 0.0 } else { length };
                let toward = if at_start { 1.0_f32 } else { -1.0 };
                let masks = guide_lanes(network, road, at_start);
                // The local +Z face points upstream. +X lies over the arriving
                // carriageway, right of a driver looking towards the junction.
                let side = -toward;
                let mut overhead = false;
                if let Some(tint) = masks
                    && road.class == ModernRoadClass::Arterial
                    && length > 78.
                    && section.sidewalk_metres >= 1.4
                {
                    let station = base + toward * 34.;
                    let left = road.kerbside(station, -road.half_width() - 0.9);
                    let right = road.kerbside(station, road.half_width() + 0.9);
                    let span = (right - left) * 0.5;
                    let point = path.offset_at(station, (right + left) * 0.5, level::KERB);
                    let yaw = yaw_along_z(path.tangent_at(station) * toward);
                    if clears_decks(decks.iter().copied(), point, 7.45, span) {
                        for (key, data) in [
                            ("furniture/gantry.steel", [1.; 3]),
                            ("furniture/gantry.board", tint),
                        ] {
                            let mut ins = Instance::new(point.x, point.y, point.z, yaw, 1., data);
                            ins.scale_x = span / 16.5;
                            builder.add_instance(key, ins);
                        }
                        overhead = true;
                        output.signs += 2;
                    }
                }
                // Place both supports on the pavement, beyond the flared kerb.
                if let Some(tint) = masks
                    && !overhead
                    && length >= 50.
                    && section.sidewalk_metres >= 3.5
                {
                    let at = base + toward * (27. + rng.unit() * 7.);
                    let guide = path.offset_at(
                        at,
                        road.kerbside(at, side * (road.half_width() + 1.75)),
                        level::KERB,
                    );
                    if clears_decks(decks.iter().copied(), guide, 3.4, 1.55) {
                        builder.add_instance(
                            "furniture/sign.guide",
                            Instance::new(
                                guide.x,
                                guide.y,
                                guide.z,
                                yaw_along_z(path.tangent_at(at) * toward),
                                1.,
                                tint,
                            ),
                        );
                        output.signs += 1;
                    }
                }
                let walk = if at_start {
                    road.walk_start
                } else {
                    road.walk_end
                };
                if walk && road.has_sidewalk() {
                    let at = base + toward * 10.5;
                    let crossing = path.offset_at(
                        at,
                        road.kerbside(at, side * (road.half_width() + 0.55)),
                        level::KERB,
                    );
                    if clears_decks(decks.iter().copied(), crossing, 2.5, 0.42) {
                        builder.add_instance(
                            "furniture/sign.crossing",
                            Instance::new(
                                crossing.x,
                                crossing.y,
                                crossing.z,
                                yaw_along_z(path.tangent_at(at) * toward),
                                1.,
                                [1.; 3],
                            ),
                        );
                        output.signs += 1;
                    }
                }
            }
            // One shelter per arterial leg, halfway between junctions, plus the
            // phone kiosks and the bin pairs that actually make a footway look
            // inhabited.
            //
            // Density matters more than variety here.  A Chinese footway carries
            // a shelter every 300 m or so, a kiosk every 200 m, and a bin pair
            // every 40 m; those are the numbers that produce the visual
            // signature, and a scene with one shelter per block and nothing else
            // reads as a render.
            if road.class == ModernRoadClass::Arterial && length > 120.0 {
                let point =
                    path.offset_at(length * 0.45, road.kerbside(length * 0.45, kerb + 1.7), 0.0);
                builder.add_instance(
                    "furniture/shelter",
                    Instance::new(
                        point.x,
                        level::KERB,
                        point.z,
                        // The shelter's long axis is its local `X`, so it runs
                        // along the street.
                        yaw_along_x(path.tangent_at(length * 0.45)),
                        1.0,
                        [1.0, 1.0, 1.0],
                    ),
                );
                output.shelters += 1;
            }
            // Bins, in pairs, every 40 m along both footways.  Two, not one,
            // because a single bin is a target for the one person who wants to
            // put something in it, and nobody puts two bins side by side.
            if arterial && section.sidewalk_metres >= 2.0 {
                for side in [-1.0_f32, 1.0] {
                    let offset = side * (kerb + 0.45);
                    let mut bin_station = 22.0_f32;
                    while bin_station < length - 22.0 {
                        for pair in [-0.62_f32, 0.62] {
                            let point = path.offset_at(
                                bin_station + pair,
                                road.kerbside(bin_station + pair, offset),
                                0.0,
                            );
                            let shade = 0.86 + rng.unit() * 0.22;
                            builder.add_instance(
                                "furniture/bin",
                                Instance::new(
                                    point.x,
                                    level::KERB,
                                    point.z,
                                    rng.unit() * std::f32::consts::TAU,
                                    1.0,
                                    [shade, shade * 1.01, shade * 0.97],
                                ),
                            );
                            output.shelters += 1;
                        }
                        bin_station += 40.0;
                    }
                }
            }
            // No phone kiosks until one is modelled better than a blank box with
            // a lid (`phone_kiosk`): in a street-level view it was the worst thing
            // in the frame, and they are rare on Chinese streets now.
        }
    }

    // Junction bollards, on the walk ring, skipped at road mouths.
    for junction in &network.junctions {
        junction_bollards(junction, network, builder, &mut rng, &mut output);
        for (point, direction) in roundabout_lamps(junction) {
            let base = Vec3::from_plan(point, level::KERB);
            if !clears_decks(decks.iter().copied(), base, KERB_LAMP.height, KERB_LAMP.reach) {
                continue;
            }
            if crate::trees::garden::formal_island(junction) {
                for key in ["furniture/lamp.deco", "furniture/lamp.globe", "furniture/lantern"] {
                    builder.add_instance(
                        key,
                        Instance::new(point.x, base.y, point.y, yaw_along_x(direction), 1.77, [1.; 3]),
                    );
                }
            } else {
                builder.add_instance("furniture/lamp", Instance::new(
                    point.x, base.y, point.y, yaw_along_z(direction), 1., [1.;3],
                ));
            }
            output.lamps += 1;
        }
    }
    output.spans = spans;
    output.signs += roundabout_signs(network, builder);
    output
}

/// Along the kerb returns, clear of the entries. The same sites reserve
/// space between the crowns in the planting pass. The optical head points
/// back over the circulating lane even on a flared approach.
pub(crate) fn roundabout_lamps(junction: &Junction) -> Vec<(Vec2, Vec2)> {
    use crate::math::{distance_to_polyline, point_in_ring};
    let mut lights = Vec::new();
    if !junction.roundabout {
        return lights;
    }
    for corner in &junction.corners {
        let kerb = Path::flat(corner.kerb.clone());
        let length = kerb.length();
        if length < 10. {
            continue;
        }
        let count = (length / 24.).ceil() as usize;
        for i in 0..count {
            let s = length * (i as f32 + 0.5) / count as f32;
            let edge = kerb.plan_at(s);
            let across = kerb.tangent_at(s).left_normal();
            for d in [0.76, -0.76] {
                let p = edge + across*d;
                if point_in_ring(p, &junction.ring)
                    || !point_in_ring(p, &junction.walk_ring)
                    || distance_to_polyline(p, &junction.ring) < 0.5
                    || distance_to_polyline(p, &corner.walk) < 1.35
                    || lights.iter().any(|&(other,_)| p.distance(other) < 8.) {
                    continue;
                }
                lights.push((p, (edge-p).normalize()));
                break;
            }
        }
    }
    lights
}

/// GB 5768.2's 环岛行驶 sign on a roundabout's central island, one facing
/// each entry just inside the island's kerb: what tells a driver arriving
/// which way round to go.
fn roundabout_signs(network: &Network, builder: &mut MeshBuilder) -> usize {
    let mut count = 0;
    for junction in network
        .junctions
        .iter()
        .filter(|j| j.roundabout && j.island > 3.0)
    {
        for port in &junction.ports {
            let toward = ((port.left + port.right) * 0.5 - junction.centre).normalize();
            if !toward.is_finite() {
                continue;
            }
            let at = junction.centre + toward * (junction.island - 1.0);
            for key in ["furniture/sign.roundabout", "furniture/sign.glyph"] {
                builder.add_instance(
                    key,
                    Instance::new(
                        at.x,
                        level::KERB,
                        at.y,
                        yaw_along_z(toward),
                        1.0,
                        [1.0, 1.0, 1.0],
                    ),
                );
            }
            count += 1;
        }
    }
    count
}

/// A pole's conductors, as the world-space points a wire actually attaches to.
///
/// The arms are at fixed fractions of the pole's height, and the pole's height
/// *is* the instance scale, so every one of these numbers has to be derived from
/// the pole rather than written down. An earlier version hard-coded the wire
/// offsets, which put every conductor about a metre inboard of the arm tip: the
/// wires were visibly attached to nothing.
#[derive(Debug, Clone, Copy)]
struct PoleTop {
    road: u32,
    base: Vec3,
    /// Height of the upper cross-arm, metres.
    arm_top: f32,
    /// Height of the lower cross-arm, metres.
    arm_low: f32,
    /// Half-length of the upper cross-arm, metres.
    arm_span_top: f32,
    /// Half-length of the lower cross-arm, metres.
    arm_span_low: f32,
    /// Yaw of the pole, so the arm axis can be recovered.
    rotation: f32,
}

impl PoleTop {
    /// A conductor's hang point on this pole: at an arm tip, dropped by the
    /// insulator. `upper` selects the cross-arm.
    fn conductor(&self, upper: bool, towards: f32) -> Vec3 {
        let (height, span) = if upper {
            (self.arm_top, self.arm_span_top)
        } else {
            (self.arm_low, self.arm_span_low)
        };
        // The prototype's arm lies along local +X, and a yaw of `theta` maps +X
        // to `(cos t, 0, -sin t)`.
        let (sin, cos) = self.rotation.sin_cos();
        let axis = Vec3::new(cos, 0.0, -sin);
        // A conductor hangs *inboard* of the arm tip, not at it, and insulators
        // are short. Pulling it in by a fixed fraction is closer to the truth
        // than attaching at the very tip.
        self.base + axis * (span * 0.82 * towards) + Vec3::new(0.0, height - 0.12, 0.0)
    }
}

/// A catenary span between two poles: four cables, each a pair of orthogonal
/// ribbons so the wire has visible thickness from any angle. The sag is a true
/// parabola, `y = lerp - sag·4t(1-t)`.
///
/// Both endpoints are supplied as real hang points on real poles, so a span
/// cannot be drawn between two things that are not there. The sag is taken as a
/// fraction of the *span*, not a constant, because a fixed sag on a 10 m span
/// and on a 40 m span gives a taut wire and a rope respectively.
fn catenary(
    builder: &mut MeshBuilder,
    from_pole: &PoleTop,
    to_pole: &PoleTop,
    arterial: bool,
) -> usize {
    // The upper arm carries the three phase conductors, the lower arm the
    // communications bundle. Four drawn keeps the count down and still reads as
    // a pole line from any distance.
    let mut drawn = 0_usize;
    for (upper, lateral_sign) in [(true, 1.0_f32), (true, -1.0), (false, 1.0), (false, -1.0)] {
        let from = from_pole.conductor(upper, lateral_sign);
        let to = to_pole.conductor(upper, lateral_sign);
        let span = (to - from).length();
        // A span shorter than a few metres is not a span, and one longer than
        // about 60 m is a different pole line that has been joined by mistake.
        if !(6.0..60.0).contains(&span) {
            continue;
        }
        let direction = (to - from).normalized_or_up();
        let side = direction.cross(Vec3::new(0.0, 1.0, 0.0));
        let side = if side.length() < 0.05 {
            Vec3::new(1.0, 0.0, 0.0)
        } else {
            side.normalized_or_up()
        };
        // Real conductor sag is roughly 1-2% of the span for a strung line. The
        // old constant of 0.44-0.55 m was right only for one span length.
        let sag = span * if arterial { 0.016 } else { 0.013 };
        let thickness = 0.045;
        let steps = 8;
        let mut previous: Option<(Vec3, Vec3)> = None;
        for step in 0..=steps {
            let t = step as f32 / steps as f32;
            let centre = from.lerp_point(to, t);
            let y = centre.y - sag * 4.0 * t * (1.0 - t);
            let a = centre + Vec3::new(0.0, y - centre.y, 0.0) + side * thickness;
            let b = centre + Vec3::new(0.0, y - centre.y, 0.0) - side * thickness;
            if let Some((pa, pb)) = previous {
                builder.quad("wire", pa, pb, b, a, None);
                // The second, vertical ribbon is what gives the cable a body
                // rather than reading as a line from above.
                let up = Vec3::new(0.0, thickness, 0.0);
                builder.quad("wire", pa, pa + up, pb + up, pb, None);
            }
            previous = Some((a, b));
        }
        drawn += 1;
    }
    // A span that was rejected is not a span, so the count is what was actually
    // drawn rather than a constant. This is what makes the reported figure mean
    // something.
    drawn
}

/// Bollards along a junction's kerb return.
///
/// Two filters, and both are load-bearing.  The walk ring is a *radially pushed*
/// copy of the junction's kerb fillet, so at a bend — or where a wide arterial
/// meets a narrow street — it can land on the far carriageway.  A spatial test
/// against every at-grade road's centreline is the only reliable guard; a
/// geometric "is it outside the box" test is not, and produced bollards in the
/// middle of the road.
fn junction_bollards(
    junction: &Junction,
    network: &Network,
    builder: &mut MeshBuilder,
    rng: &mut Rng,
    output: &mut FurnitureOutput,
) {
    // A two-port "junction" is a bend, not an intersection: its walk ring has no
    // kerb return to protect.
    if junction.ports.len() < 3 || junction.walk_ring.len() < 3 {
        return;
    }
    let at_grade: Vec<(Vec<Vec2>, f32)> = network
        .roads
        .iter()
        .filter(|road| road.layer == 0)
        .map(|road| {
            (
                road.centreline
                    .points()
                    .iter()
                    .map(|v| Vec2::new(v.x, v.z))
                    .collect(),
                road.half_width() + 0.8,
            )
        })
        .collect();
    let ring = junction.walk_ring.clone();
    let mut accumulator = 0.0;
    for index in 0..ring.len() {
        let current = ring[index];
        let next = ring[(index + 1) % ring.len()];
        let segment = current.distance(next);
        if segment < 1.0e-3 {
            continue;
        }
        let mut travelled = accumulator;
        while travelled < segment {
            let t = travelled / segment;
            let mut point = current.lerp(next, t);
            // Pull a few percent toward the centre so the post stands on the
            // paving rather than half-buried in the kerb line.
            point += (junction.centre - point) * 0.03;
            travelled += 6.5;
            if crate::math::point_in_ring(point, &junction.ring) {
                continue;
            }
            if at_grade.iter().any(|(plan, clearance)| {
                crate::math::distance_to_polyline(point, plan) < *clearance
            }) {
                continue;
            }
            builder.add_instance(
                "furniture/bollard",
                Instance::new(
                    point.x,
                    level::KERB,
                    point.y,
                    // The bollard is radially symmetric, but its reflective bands
                    // are the detail, and a bar laid across the kerb return
                    // instead of along it is immediately wrong.
                    yaw_along_x(next - current),
                    1.0,
                    [0.92 + rng.unit() * 0.12, 0.92, 0.90],
                ),
            );
            output.bollards += 1;
        }
        accumulator = travelled - segment;
    }
}

/// Cars parked along the kerb, which is both a large part of a Chinese street's
/// visual density and a physical obstacle traffic must avoid.
///
/// # 违停 — illegally parked cars
///
/// The single most characteristic thing about a Chinese street at ground level
/// is that cars are parked *in* the carriageway: on the running lane, on the
/// crossing approach, half on the kerb, and often two deep.  A scene that only
/// puts cars tidily in a lay-by reads as a different country.  So a fraction of
/// the cars here are placed in the live lane and a fraction of *those* are placed
/// on the footway itself — and the traffic model drives through them, which is
/// both the honest outcome and a useful stress test of the follower logic.
pub fn park_cars(network: &Network, builder: &mut MeshBuilder, seed: u32) -> usize {
    let mut rng = Rng::new(seed ^ 0x9a12);
    let mut count = 0;
    for road in &network.roads {
        if road.layer != 0 || road.is_motorway() {
            continue;
        }
        let path = road.carriageway.clone();
        let length = path.length();
        if length < 30.0 {
            continue;
        }
        let section = road.section;
        let half = section.half_width();
        // Same kerb-face anchor as `place`: the ribbon edge is the property
        // line, and the kerb is one sidewalk width inside it.
        let kerb = half - section.sidewalk_metres.max(2.0);
        let curb = kerb - 0.85;
        // How much of the kerb is a lay-by, a running lane or the footway.  A
        // collector's kerbside lane is a running lane, so almost everything on it
        // is 违停; on an arterial the lay-by is a real bay.
        let layby = match road.class {
            ModernRoadClass::Arterial => 0.55,
            ModernRoadClass::Collector => 0.16,
            _ => 0.05,
        };
        for side in [1.0_f32, -1.0] {
            let mut station = 14.0 + rng.unit() * 20.0;
            while station < length - 14.0 {
                let roll = rng.unit();
                if roll < layby {
                    // In the lay-by, or in the kerbside lane pretending to be one.
                    let point = path.offset_at(station, road.kerbside(station, side * curb), 0.0);
                    // The nose points the way the traffic on that side runs, and
                    // `side > 0` is the `+1` direction, which runs forward.
                    let heading = path.tangent_at(station) * if side > 0.0 { 1.0 } else { -1.0 };
                    let yaw = yaw_along_x(heading);
                    let colour = car_paint(&mut rng);
                    crate::car::add_car(builder, point.x, level::ROAD, point.z, yaw, colour);
                    count += 1;
                    station += 6.4 + rng.unit() * 1.4;
                    continue;
                }
                if roll < layby + 0.14 {
                    // 违停: half on the footway, blocking nothing but the pavement.
                    let point =
                        path.offset_at(station, road.kerbside(station, side * (kerb + 0.45)), 0.0);
                    let heading = path.tangent_at(station) * if side > 0.0 { 1.0 } else { -1.0 };
                    let yaw = yaw_along_x(heading)
                        + if rng.chance(0.5) {
                            0.0
                        } else {
                            std::f32::consts::FRAC_PI_2
                        };
                    let colour = car_paint(&mut rng);
                    crate::car::add_car(builder, point.x, level::KERB - 0.03, point.z, yaw, colour);
                    count += 1;
                    station += 6.0 + rng.unit() * 3.0;
                    continue;
                }
                station += 9.0 + rng.unit() * 16.0;
            }
        }
    }
    count
}

/// One parked car: body, glass and wheels as three instances of the shared
/// car prototypes, nose along local `+X`, standing on `y`.
pub(crate) fn add_parked_car(
    builder: &mut MeshBuilder,
    point: Vec2,
    y: f32,
    yaw: f32,
    rng: &mut Rng,
) {
    let colour = car_paint(rng);
    crate::car::add_car(builder, point.x, y, point.y, yaw, colour);
}

/// A polyline helper the wire pass and the traffic model both need.
pub fn polyline(points: Vec<Vec2>) -> Path {
    Path::flat(points)
}

impl Vec3 {
    /// Component-wise linear interpolation, spelled out because `f32` lerps
    /// across two fields read badly at a call site.
    pub fn lerp_point(self, other: Self, t: f32) -> Self {
        self + (other - self) * t
    }
}

/// Car body colour as an instance tint.  Chinese roads are mostly white, black,
/// silver and grey, with a minority of red, blue and dark green — never a
/// uniform white fleet, which reads as a row of paper cut-outs.
pub(crate) fn car_paint(rng: &mut Rng) -> [f32; 3] {
    let pick = rng.unit();
    let shade = 0.9 + rng.unit() * 0.2;
    let base = if pick < 0.28 {
        [0.95, 0.95, 0.94]
    } else if pick < 0.52 {
        [0.10, 0.10, 0.11]
    } else if pick < 0.72 {
        [0.55, 0.57, 0.60]
    } else if pick < 0.84 {
        [0.28, 0.29, 0.31]
    } else if pick < 0.90 {
        [0.62, 0.10, 0.10]
    } else if pick < 0.96 {
        [0.14, 0.24, 0.48]
    } else {
        [0.42, 0.34, 0.24]
    };
    [base[0] * shade, base[1] * shade, base[2] * shade]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::network::derive;
    use crate::spec::JunctionSpec;
    use urban::{ModernChinaSpec, generate_modern_chinese_city};

    fn city() -> (urban::ModernCity, Network) {
        let city = generate_modern_chinese_city(ModernChinaSpec {
            seed: 42,
            radius_km: 0.5,
            block_size_metres: 110.0,
            ..ModernChinaSpec::default()
        });
        let network = derive(
            &city.nodes,
            &city.sd_roads,
            &city.hd_roads,
            city.frame,
            JunctionSpec::default(),
            city.seed,
        );
        (city, network)
    }

    #[test]
    fn approaching_drivers_see_their_own_lane_signs_beyond_the_kerb() {
        let (city, mut net) = city();
        let mut road = net
            .roads
            .iter()
            .find(|road| road.layer == 0 && guide_lanes(&net, road, false).is_some())
            .expect("multi-lane approach")
            .clone();
        let tint = guide_lanes(&net, &road, false).unwrap();
        for lane in road.lane_ids.iter().filter_map(|id| net.lane(id)) {
            if lane.direction < 0
                || matches!(
                    lane.use_kind,
                    crate::network::LaneUse::Bike | crate::network::LaneUse::Shoulder
                )
            {
                continue;
            }
            let bits = ((1. - tint[lane.index as usize / 3]) * 1024.) as u32;
            let mask = (bits >> (lane.index % 3 * 3)) & 7;
            use crate::spec::Movement::*;
            for (movement, bit) in [(Left, 1), (Straight, 2), (Right, 4)] {
                assert_eq!(mask & bit != 0, lane.allowed.contains(&movement));
            }
        }
        road.crossing_start = false;
        road.crossing_end = true;
        road.walk_end = true;
        road.section.sidewalk_metres = 4.;
        road.carriageway = Path::new(vec![Vec3::new(0., 0., 0.), Vec3::new(120., 0., 0.)]);
        for overhead in [false, true] {
            road.class = if overhead {
                ModernRoadClass::Arterial
            } else {
                ModernRoadClass::Collector
            };
            net.roads = vec![road.clone()];
            let mut b = MeshBuilder::new();
            build_street_prototypes(&mut b, None);
            place(&net, &mut b, city.seed);
            let scene = b.build();
            let one = |key: &str| {
                let group = scene.instances.iter().find(|g| g.key == key).unwrap();
                assert_eq!(group.instances.len(), 1, "{key}");
                &group.instances[0]
            };
            let cross = one("furniture/sign.crossing");
            assert!(cross.rotation_y.sin() < -0.999);
            assert!((cross.x - 109.5).abs() < 0.001);
            let kerb = |x| road.kerbside(x, road.half_width());
            assert!((cross.z - kerb(cross.x) - 0.55).abs() < 0.001);
            let sign = one(if overhead {
                "furniture/gantry.board"
            } else {
                "furniture/sign.guide"
            });
            assert!(sign.rotation_y.sin() < -0.999);
            assert_eq!([sign.tint_r, sign.tint_g, sign.tint_b], tint);
            if overhead {
                let posts = one("furniture/gantry.steel");
                let reach = posts.scale_x * 16.5;
                assert!((posts.z + reach - kerb(posts.x) - 0.9).abs() < 0.001);
                assert!(
                    (posts.z - reach - road.kerbside(posts.x, -road.half_width()) + 0.9).abs()
                        < 0.001
                );
            } else {
                assert!(sign.z - 1.55 > kerb(sign.x));
                assert!(sign.z + 1.55 < kerb(sign.x) + 4.);
            }
        }
    }

    #[test]
    fn a_lamp_must_clear_the_whole_arm_under_a_crossing_deck() {
        let (_, net) = city();
        let mut deck = net.roads[0].clone();
        deck.carriageway = Path::new(vec![Vec3::new(0., 10., 0.), Vec3::new(50., 10., 0.)]);
        deck.deck_thickness = 1.25;
        deck.bridge = false;
        let test = |z, height| clears_decks([&deck], Vec3::new(20., 0., z), height, 2.4);
        assert!(test(0., 5.5));
        assert!(!test(0., 9.));
        assert!(!test(deck.half_width() + 1., 9.));
        assert!(test(deck.half_width() + 3., 9.));
    }

    #[test]
    fn road_lamp_optics_face_the_lanes_and_share_the_column_mesh() {
        for (double, deck, reach, height) in [
            (false, false, 2.4, 9.),
            (true, false, 2.8, 12.),
            (false, true, 1.8, 6.5),
            (true, true, 4.5, 11.),
        ] {
            let mut b = MeshBuilder::new();
            let base = Vec3::new(185., 8., -37.);
            let axis = Vec2::new(0.6, -0.8);
            RoadLamp {
                double,
                reach,
                height,
            }
            .build(&mut b, "lamp", base, axis, deck);
            let scene = b.build();
            assert_eq!(scene.meshes.len(), 1);
            let m = &scene.meshes[0];
            assert!(m.cast_shadow && m.receive_shadow);
            assert!(m.indices.len() / 3 <= 400);
            let colors = m.colors.as_ref().unwrap();
            let mut modules = [0; 2];
            let mut ground = f32::INFINITY;
            let pos = |i: usize| {
                let p = &m.positions[i * 3..];
                Vec3::new(p[0], p[1], p[2]) - base
            };
            for t in m.indices.as_chunks::<3>().0 {
                let [a, b, c] = t.map(|i| pos(i as usize));
                let n = (b - a).cross(c - a);
                assert!(n.is_finite() && n.length() > 1.0e-7);
                let i = t[0] as usize;
                let normal = &m.normals[i * 3..];
                assert!(n.dot(Vec3::new(normal[0], normal[1], normal[2])) > 0.);
                ground = ground.min(a.y.min(b.y).min(c.y));
                if colors[i * 4] > 200 {
                    assert!(n.normalized_or_up().y < -0.999);
                    let off = a.dot(Vec3::from_plan(axis, 0.));
                    assert!((off.abs() - reach).abs() < 0.21);
                    assert!((a.y - height + 0.056).abs() < 0.001);
                    modules[usize::from(off < 0.)] += 1;
                }
            }
            assert_eq!(ground, 0.);
            assert_eq!(modules, if double { [4, 4] } else { [4, 0] });
        }
    }

    #[test]
    fn prototypes_are_bound_so_one_transform_list_places_a_whole_object() {
        let mut builder = MeshBuilder::new();
        build_prototypes(&mut builder, 1);
        for _ in 0..5 {
            builder.add_instance(
                "furniture/lamp",
                Instance::new(1.0, 0.0, 2.0, 0.3, 1.0, [1.0, 1.0, 1.0]),
            );
        }
        let scene = builder.build();
        // Every prototype gets a list, so a renderer can look one up without a
        // special case for "this city placed none of those".
        let prototypes = [
            "furniture/lamp",
            "furniture/lamp.double",
            "furniture/lamp.deco",
            "furniture/lamp.globe",
            "furniture/lantern",
            "furniture/pole",
            "furniture/bollard",
            "furniture/railing",
            "furniture/sign.guide",
            "furniture/sign.crossing",
            "furniture/sign.roundabout",
            "furniture/sign.glyph",
            "furniture/gantry.steel",
            "furniture/gantry.board",
            "furniture/shelter",
            "furniture/bin",
            "furniture/kiosk",
        ];
        let mut prototypes: Vec<String> = prototypes.iter().map(|key| (*key).to_owned()).collect();
        prototypes.extend(crate::car::prototype_keys());
        // One list per prototype.  Report both sides on failure: a bare "13 != 14"
        // does not say which prototype is missing.
        let present: Vec<&str> = scene
            .instances
            .iter()
            .map(|list| list.key.as_str())
            .collect();
        assert_eq!(
            present.len(),
            prototypes.len(),
            "one transform list per prototype. Present: {present:?}. Missing: {:?}",
            prototypes
                .iter()
                .filter(|key| !present.contains(&key.as_str()))
                .collect::<Vec<_>>()
        );
        for key in prototypes {
            assert!(
                present.contains(&key.as_str()),
                "{key} has no instance list; present: {present:?}"
            );
        }
        let lamps = scene
            .instances
            .iter()
            .find(|list| list.key == "furniture/lamp")
            .expect("no lamp instances");
        assert_eq!(lamps.instances.len(), 5);
        let lamp = scene
            .meshes
            .iter()
            .find(|group| group.material == "furniture/lamp")
            .expect("no lamp geometry");
        assert_eq!(lamp.instance_of.as_deref(), Some("furniture/lamp"));
    }

    #[test]
    fn garden_boulevard_has_paired_lanterns_and_unobstructed_planting() {
        let (city,mut network)=city();
        let mut road=network.roads.iter().find(|r|r.layer==0
            && r.class==ModernRoadClass::Arterial).unwrap().clone();
        road.section.median_metres=7.8;
        road.section.width_metres=road.section.derived_width();
        road.carriageway=Path::flat(vec![Vec2::new(0.,0.),Vec2::new(132.,0.)]);
        road.widen=Default::default();
        let kerb=road.half_width();
        network.roads=vec![road];
        network.junctions.clear();
        let mut builder=MeshBuilder::new();
        build_street_prototypes(&mut builder,None);
        let output=place_distribution(&network,&mut builder,city.seed,true);
        assert_eq!(output.railings,0);
        let scene=builder.build();
        let list=|key:&str| {
            &scene.instances.iter().find(|group|group.key==key).unwrap().instances
        };
        assert!(list("furniture/lamp.double").is_empty());
        let lights=list("furniture/lamp.globe");
        assert!(lights.len()>=6);
        assert_eq!(list("furniture/lantern").len(),lights.len());
        for pair in lights.chunks_exact(2) {
            assert!(pair[0].z < -kerb && pair[1].z>kerb);
            assert!((pair[0].x-pair[1].x).abs()<0.001);
            assert!(pair[0].scale_y>1.3);
        }
    }

    #[test]
    fn planted_avenues_keep_lamps_but_not_overhead_distribution() {
        let (city, mut network) = city();
        network
            .roads
            .retain(|r| r.has_sidewalk() && r.section.sidewalk_metres >= 2.4);
        let mut builder = MeshBuilder::new();
        let output = place_distribution(&network, &mut builder, city.seed, true);
        assert!(output.lamps > 0);
        assert_eq!((output.poles, output.spans), (0, 0));
        assert!(
            !builder
                .build()
                .meshes
                .iter()
                .any(|m| m.material == "wire" && !m.indices.is_empty())
        );
    }

    #[test]
    fn a_city_gets_lamps_poles_wires_and_bollards() {
        let (city, network) = city();
        let mut builder = MeshBuilder::new();
        build_prototypes(&mut builder, 1);
        let output = place(&network, &mut builder, city.seed);
        assert!(output.lamps > 20, "only {} lamps", output.lamps);
        assert!(output.poles > 10, "only {} poles", output.poles);
        assert!(output.spans > 10, "only {} wire spans", output.spans);
        assert!(output.bollards > 40, "only {} bollards", output.bollards);
        assert!(output.signs > 4, "only {} signs", output.signs);
    }

    /// The regression test for the defect that made a city look like a scribble.
    ///
    /// The wires were drawn by re-evaluating the *previous* pole's station
    /// against the *current* road's path and the *current* side, while poles
    /// alternated sides every 34 m. So a span whose poles stood on opposite
    /// kerbs was drawn from a point where no pole existed, crossing the
    /// carriageway diagonally. Nothing about that was visible in a count — the
    /// span count was correct — so it is asserted geometrically here: every wire
    /// must lie entirely on one side of every road's centreline, and must
    /// terminate at a point that a real pole occupies.
    /// Signed lateral offset of a point from a path's centreline.
    ///
    /// `Path` has no projection, and a road centreline is two or three points, so
    /// scanning the segments is both simpler and exact. The sign comes from the
    /// 2D cross product, which is what makes it a *signed* offset: a point left of
    /// the direction of travel is positive and one right is negative.
    ///
    /// A point that is not *beside* the path has no lateral offset, and must not
    /// be given one. The obvious implementation — clamp the projection to the
    /// segment, then take the cross product against the unclamped vector — is
    /// wrong in a way that silently inverts the test that uses it: for a point
    /// beyond the end of a straight run, `edge × (point − a)` is only the
    /// perpendicular departure, because the longitudinal part cancels. So a
    /// centreline ending at x = 346 reported a lateral of 1.0 m for a wire
    /// standing at x = −456, eight hundred metres away, and every "beside this
    /// road" filter downstream accepted it. Returning `None` unless the
    /// perpendicular foot actually lands on the path is what makes the sign mean
    /// what it says.
    fn signed_lateral(path: &crate::math::Path, point: Vec2) -> Option<f32> {
        let points = path.points();
        if points.len() < 2 {
            return None;
        }
        let mut best: Option<(f32, f32)> = None;
        for window in points.windows(2) {
            let a = Vec2::new(window[0].x, window[0].z);
            let b = Vec2::new(window[1].x, window[1].z);
            let edge = b - a;
            let length_squared = edge.length_squared();
            if length_squared < 1.0e-9 {
                continue;
            }
            let raw = (point - a).dot(edge) / length_squared;
            // Outside the segment's span, this point is past the end of the road,
            // not beside it. A hair of tolerance keeps a pole standing exactly on
            // the last node from being discarded.
            if !(-1.0e-3..=1.0 + 1.0e-3).contains(&raw) {
                continue;
            }
            let t = raw.clamp(0.0, 1.0);
            let closest = a + edge * t;
            let distance = (point - closest).length();
            if best.is_none_or(|(current, _)| distance < current) {
                best = Some((distance, edge.cross(point - a) / edge.length().max(1.0e-6)));
            }
        }
        best.map(|(_, lateral)| lateral)
    }

    #[test]
    fn no_wire_crosses_the_carriageway_it_belongs_to() {
        let (city, network) = city();
        let mut builder = MeshBuilder::new();
        build_prototypes(&mut builder, 1);
        place(&network, &mut builder, city.seed);
        let scene = builder.build();
        let wires = scene
            .meshes
            .iter()
            .find(|group| group.material == "wire")
            .expect("no wire geometry");
        assert!(!wires.positions.is_empty(), "no wires");

        // A span must not cross **its own** road's carriageway.
        //
        // Testing against every road is wrong, and was: a pole line running down
        // one street correctly passes over the centreline of the street it
        // crosses, so the sign of its lateral offset relative to *that* road
        // necessarily flips at the junction. Flagging that is flagging correct
        // geometry. What identifies the owning road is that the span runs
        // *parallel* to it and close by — so the owner is the road the span hugs
        // most tightly, and only that road is asserted.
        let mut crossings = 0;
        let mut worst_gap = 0.0_f32;
        let mut checked = 0;
        for quad in wires.positions.chunks_exact(12) {
            let corners: Vec<Vec2> = (0..4)
                .map(|index| Vec2::new(quad[index * 3], quad[index * 3 + 2]))
                .collect();
            // Pick the road this span runs beside: the one with the smallest mean
            // absolute lateral offset.
            let mut owner: Option<(f32, Vec<f32>)> = None;
            for road in &network.roads {
                if road.layer != 0 || road.is_motorway() {
                    continue;
                }
                let path = road.carriageway.clone();
                let laterals: Vec<f32> = corners
                    .iter()
                    .filter_map(|corner| signed_lateral(&path, *corner))
                    .collect();
                if laterals.len() < 4 {
                    continue;
                }
                let mean =
                    laterals.iter().map(|value| value.abs()).sum::<f32>() / laterals.len() as f32;
                // It has to actually be beside it, not a distant road that happens
                // to be marginally closer.
                let limit = road.section.half_width() + 3.0;
                if mean > limit {
                    continue;
                }
                if owner.as_ref().is_none_or(|(best, _)| mean < *best) {
                    owner = Some((mean, laterals));
                }
            }
            let Some((_, laterals)) = owner else { continue };
            checked += 1;
            // A span down one kerb has one sign throughout. A span that cuts
            // diagonally across the carriageway has both, and that was the defect:
            // the previous pole's station was re-evaluated against the *current*
            // side, so a span between opposite kerbs started at a point where no
            // pole stood.
            if laterals.iter().any(|value| *value > 0.05)
                && laterals.iter().any(|value| *value < -0.05)
            {
                worst_gap = worst_gap.max(laterals.iter().fold(0.0_f32, |a, v| a.max(v.abs())));
                crossings += 1;
            }
        }
        assert!(
            checked > 20,
            "only {checked} spans could be attributed to a road"
        );
        assert_eq!(
            crossings, 0,
            "{crossings} of {checked} wire spans cross the carriageway they belong to \
             (worst reached {worst_gap:.1} m past the centreline); a pole line is a \
             straight run down one kerb"
        );
    }

    /// The second half of the same defect: the wires were attached to points that
    /// did not exist, so they also did not line up with the poles they appeared to
    /// come from — the conductors floated about a metre inboard of the arm tips.
    ///
    /// Distance is measured **horizontally**, from the wire to a pole's *axis*.
    /// Measuring three-dimensionally from the instance origin compares a point
    /// eight metres up the pole against the ground it stands on, so every vertex
    /// is "unattached" and the test passes for the wrong reason or fails for a
    /// reason that has nothing to do with the arms.
    /// The second half of the same defect: the wires were attached to points that
    /// did not exist, so they also did not line up with the poles they appeared to
    /// come from — the conductors floated about a metre inboard of the arm tips.
    ///
    /// Distance is measured **horizontally**, from the wire to a pole's *axis*.
    /// Measuring three-dimensionally from the instance origin compares a point
    /// eight metres up the pole against the ground it stands on, so every vertex
    /// is "unattached" and the test passes for the wrong reason or fails for a
    /// reason that has nothing to do with the arms.
    ///
    /// The assertion is per *span endpoint*, not a proportion of all vertices. A
    /// proportion is not a testable quantity here and never was: a span is 34 m
    /// long, sampled at 9 stations, so its interior stations are 4 m to 17 m from
    /// the nearest pole no matter how correctly the wire is strung. Only 2 of the
    /// 9 stations can ever be within reach of an arm, which caps the achievable
    /// attachment rate at about 12% — and the old code's 88% "orphans" figure was
    /// the same 88% you get from a *perfect* wire. What distinguishes a wire that
    /// meets the arms from one that misses them is entirely in the endpoints, so
    /// that is what is checked: every span must begin and end within an arm's
    /// reach of a real pole, and those two poles must be different ones.
    #[test]
    fn every_wire_ends_at_a_pole_arm() {
        let (city, network) = city();
        let mut builder = MeshBuilder::new();
        build_prototypes(&mut builder, 1);
        place(&network, &mut builder, city.seed);
        let scene = builder.build();
        let wires = scene
            .meshes
            .iter()
            .find(|group| group.material == "wire")
            .expect("no wire geometry");
        let poles = scene
            .instances
            .iter()
            .find(|list| list.key == "furniture/pole")
            .expect("no poles")
            .instances
            .clone();
        assert!(poles.len() > 10, "only {} poles to wire", poles.len());
        // The arm tip of a 9 m pole, plus a little for the insulator.
        let reach = 0.19 * 9.0 + 0.3;

        // One conductor is 8 ribbon steps of 2 quads. Asserting on the internal
        // layout of those quads would make the test a hostage to the ribbon's
        // implementation, so the two hang points are found geometrically instead:
        // within one conductor's own vertices, two of them must lie within an arm's
        // reach of two *different* poles. That is the whole claim — the wire is
        // strung from one arm to the next — and it does not care which corner of
        // which quad the endpoints were emitted into.
        const QUADS_PER_CONDUCTOR: usize = 16;
        let quads: Vec<[f32; 12]> = wires
            .positions
            .chunks_exact(12)
            .map(|quad| {
                let mut out = [0.0_f32; 12];
                out.copy_from_slice(quad);
                out
            })
            .collect();
        assert!(
            quads.len().is_multiple_of(QUADS_PER_CONDUCTOR),
            "{} wire quads is not a whole number of conductors; the span layout \
             changed and this test is no longer looking at what it thinks",
            quads.len()
        );
        // The index of the nearest pole to a point, and how far away it is.
        let nearest_pole = |point: Vec2| -> (usize, f32) {
            poles
                .iter()
                .enumerate()
                .map(|(index, pole)| (index, (point - Vec2::new(pole.x, pole.z)).length()))
                .fold((usize::MAX, f32::INFINITY), |best, candidate| {
                    if candidate.1 < best.1 {
                        candidate
                    } else {
                        best
                    }
                })
        };
        let mut conductors = 0_usize;
        let mut unstrung = 0_usize;
        for block in quads.chunks_exact(QUADS_PER_CONDUCTOR) {
            conductors += 1;
            // Every corner of every quad in this conductor, as plan points.
            let corners: Vec<Vec2> = block
                .iter()
                .flat_map(|quad| quad.iter().copied())
                .collect::<Vec<f32>>()
                .chunks_exact(3)
                .map(|vertex| Vec2::new(vertex[0], vertex[2]))
                .collect();
            // The distinct poles this conductor's own vertices reach.
            let mut attached: Vec<usize> = corners
                .iter()
                .map(|corner| nearest_pole(*corner))
                .filter(|(_, distance)| *distance <= reach)
                .map(|(index, _)| index)
                .collect();
            attached.sort_unstable();
            attached.dedup();
            // Fewer than two means the conductor is a stub hanging off a single
            // arm, or is drawn to a point where no pole stands at all.
            if attached.len() < 2 {
                unstrung += 1;
            }
        }
        assert!(conductors > 20, "only {conductors} conductors to check");
        assert_eq!(
            unstrung, 0,
            "{unstrung} of {conductors} conductors do not reach two different pole \
             arms within {reach:.2} m horizontally; the wires touch nothing"
        );
    }

    /// The cross-arms point in a random direction, which makes a pole line look
    /// like a scribble from any angle.
    ///
    /// The test cannot simply require every pole to share one heading, because a
    /// city has many streets and each has its own. What distinguishes real
    /// alignment from a uniform random yaw is *clustering*: an aligned city has a
    /// handful of dominant headings, one per street, each covering a real share of
    /// the poles. A uniform random yaw spreads poles evenly over the circle, so
    /// its largest cluster is a fixed small fraction no matter how many poles
    /// there are. Asserting on the largest cluster separates the two without
    /// needing to know which road each pole belongs to.
    #[test]
    fn pole_cross_arms_cluster_per_street_rather_than_scattering_at_random() {
        let (city, network) = city();
        let mut builder = MeshBuilder::new();
        build_prototypes(&mut builder, 1);
        place(&network, &mut builder, city.seed);
        let scene = builder.build();
        let poles = scene
            .instances
            .iter()
            .find(|list| list.key == "furniture/pole")
            .expect("no poles")
            .instances
            .clone();
        assert!(poles.len() > 40, "only {} poles to check", poles.len());

        // Bucket headings and take the largest bucket, allowing a street's own
        // curvature to spread its poles slightly either side of its mean.
        const BUCKETS: usize = 72;
        let bucket_of = |yaw: f32| {
            let wrapped = yaw.rem_euclid(std::f32::consts::TAU);
            (wrapped / std::f32::consts::TAU * BUCKETS as f32) as usize % BUCKETS
        };
        let mut histogram = vec![0_usize; BUCKETS];
        for pole in &poles {
            histogram[bucket_of(pole.rotation_y)] += 1;
        }
        // Three neighbouring buckets, so a street spanning a bucket boundary
        // still reads as one cluster.
        let largest = (0..BUCKETS)
            .map(|index| {
                histogram[index]
                    + histogram[(index + 1) % BUCKETS]
                    + histogram[(index + BUCKETS - 1) % BUCKETS]
            })
            .max()
            .unwrap_or(0);
        let share = largest as f32 / poles.len() as f32;
        // With a uniform yaw over 2*pi, three of 72 buckets hold about 4% of the
        // poles whatever the count. A real city puts a fifth or more down a
        // single street, so this separates the two cases decisively.
        assert!(
            share > 0.12,
            "the largest cross-arm heading cluster holds only {largest} of {} poles \
             ({:.0}%); a uniform random yaw would give about 4%",
            poles.len(),
            share * 100.0
        );
    }

    #[test]
    fn no_bollard_stands_in_a_carriageway() {
        let (city, network) = city();
        let mut builder = MeshBuilder::new();
        build_prototypes(&mut builder, 1);
        place(&network, &mut builder, city.seed);
        let scene = builder.build();
        let bollards = scene
            .instances
            .iter()
            .find(|list| list.key == "furniture/bollard")
            .expect("no bollards");
        for instance in &bollards.instances {
            let point = Vec2::new(instance.x, instance.z);
            for road in &network.roads {
                // An elevated road crosses in plan but not in space, so a bollard
                // beneath a bridge is correct.  The placement rule skips those
                // roads and so must the audit.
                if road.layer != 0 {
                    continue;
                }
                // Measured against the *untrimmed* centreline.  The trimmed
                // carriageway stops at the junction edge, so a bollard correctly
                // standing on the corner paving two metres outside an arterial's
                // kerb would read as being inside the road if the finite trimmed
                // segment were the reference.
                let plan: Vec<Vec2> = road
                    .centreline
                    .points()
                    .iter()
                    .map(|v| Vec2::new(v.x, v.z))
                    .collect();
                let clearance = crate::math::distance_to_polyline(point, &plan) - road.half_width();
                assert!(
                    clearance > 0.0,
                    "a bollard sits {clearance:.2} m inside road {}",
                    road.id
                );
            }
        }
    }

    #[test]
    fn a_car_points_down_its_lane_on_its_wheels_and_a_pole_is_a_pole() {
        // Placed with `yaw_along_x`, so the model's length must lie along +X:
        // authored along Z, every parked car stood across the road.
        let mut builder = MeshBuilder::new();
        build_prototypes(&mut builder, 1);
        let scene = builder.build();
        let extent = |key: &str| {
            let g = scene.meshes.iter().find(|g| g.material == key).unwrap();
            let mut lo = [f32::MAX; 3];
            let mut hi = [f32::MIN; 3];
            for v in g.positions.chunks(3) {
                for k in 0..3 {
                    lo[k] = lo[k].min(v[k]);
                    hi[k] = hi[k].max(v[k]);
                }
            }
            (lo, hi)
        };
        let (lo, hi) = extent("car/body");
        // Its roof's height over the road its wheels stand on.
        let (length, width, height) = (hi[0] - lo[0], hi[2] - lo[2], hi[1]);
        assert!((4.4..5.1).contains(&length), "a car {length:.2} m long");
        assert!(
            (1.7..2.35).contains(&width),
            "a car {width:.2} m wide over its mirrors"
        );
        assert!((1.35..1.6).contains(&height), "a car {height:.2} m high");
        let (wlo, whi) = extent("car/wheel");
        assert!(
            wlo[1].abs() < 0.01,
            "the wheels stand on the road, not {:.2} m off it",
            wlo[1]
        );
        assert!(
            whi[0] - wlo[0] > 2.9 && whi[2] - wlo[2] < 2.0,
            "axles across the car"
        );
        // A pole is scaled by its height alone; across it stays a pole.
        let (_, network) = city();
        let mut builder = MeshBuilder::new();
        build_prototypes(&mut builder, 1);
        place(&network, &mut builder, 42);
        let scene = builder.build();
        let (plo, phi) = extent("furniture/pole");
        let poles = scene
            .instances
            .iter()
            .find(|l| l.key == "furniture/pole")
            .unwrap();
        assert!(!poles.instances.is_empty());
        for pole in &poles.instances {
            let thick = (phi[2] - plo[2]).min(phi[0] - plo[0]) * pole.scale_x.min(pole.scale_z);
            assert!(thick < 0.4, "a pole {thick:.2} m thick");
            assert!(pole.scale_y > 6.0, "a pole {:.1} m high", pole.scale_y);
        }
    }
}
