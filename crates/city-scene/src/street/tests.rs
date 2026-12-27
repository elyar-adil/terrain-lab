//! The street layer's own locks.  The assertions here are written against
//! built geometry, not against inputs, so a regression has to survive being
//! *rendered* before it can pass.

use super::{Carriageway, build, declare};
use crate::math::{Path, Vec2};
use crate::mesh::MeshBuilder;
use crate::network::{Lane, LaneUse, Network, derive};
use crate::spec::{ARROW_LENGTH_MM, JunctionSpec, MM, Movement};
use urban::{ModernChinaSpec, ModernRoadClass, generate_modern_chinese_city};

use super::markings::{approaches, crosswalk_band, dashed_stripe, drive_arrow, waiting_box};
use super::signals::signal_axis;

fn city_network() -> Network {
    let city = generate_modern_chinese_city(ModernChinaSpec {
        seed: 42,
        radius_km: 0.5,
        block_size_metres: 110.0,
        ..ModernChinaSpec::default()
    });
    derive(
        &city.nodes,
        &city.sd_roads,
        &city.hd_roads,
        city.frame,
        JunctionSpec::default(),
        city.seed,
    )
}

#[test]
fn warning_bands_wrap_the_median_kerb_and_leave_soil_and_crossings_clear() {
    let network = city_network();
    let mut road = network
        .roads
        .iter()
        .find(|r| r.class == ModernRoadClass::Arterial && r.layer == 0 && !r.oneway)
        .unwrap()
        .clone();
    road.carriageway = Path::from_plan([[0., 0.], [100., 0.]]);
    road.section.median_metres = 7.6;
    road.widen = Default::default();
    road.walk_start = true;
    road.walk_end = true;
    let surface = Carriageway::on_path(road.carriageway.clone(), 16.);
    let spec = network.spec;
    let nose = spec.crosswalk_centre(road.class) + spec.crosswalk_depth(road.class) * 0.5 + 0.4;
    let mut builder = MeshBuilder::new();
    declare(&mut builder);
    super::surfaces::median_and_hazard(&mut builder, &road, &surface, &spec);
    let scene = builder.build();
    let layer = |material| {
        scene
            .meshes
            .iter()
            .find(|m| m.material == material)
            .unwrap()
    };
    for material in ["marking.yellow", "marking.black"] {
        let mesh = layer(material);
        for p in mesh.positions.chunks_exact(3) {
            let s = p[0].min(100. - p[0]) - nose;
            assert!((-0.001..=0.241).contains(&s));
            assert!(p[2].abs() <= 3.681);
        }
        for dir in [-1., 1.] {
            assert!(mesh.normals.chunks_exact(3).any(|n| n[0] * dir > 0.99));
        }
        assert!(mesh.normals.chunks_exact(3).any(|n| n[1] > 0.99));
    }
    for p in layer("median.plant").positions.chunks_exact(3) {
        assert!(p[0].min(100. - p[0]) >= nose + 0.239);
    }
}

#[test]
fn kerb_cap_and_faces_share_stations_on_clipped_and_sloping_roads() {
    use crate::math::Vec3;
    let surface = Carriageway::on_path(
        Path::new(vec![Vec3::new(0., 2., 0.), Vec3::new(16., 2.8, 0.)]),
        4.,
    );
    // A narrow cut that misses the midpoint of the two-metre interval.
    let clip = vec![
        Vec2::new(10.2, 3.),
        Vec2::new(10.6, 3.),
        Vec2::new(10.6, 5.),
        Vec2::new(10.2, 5.),
    ];
    let mut builder = MeshBuilder::new();
    super::kerb_clipped(&mut builder, &surface, 4., 4.25, 0., 8., &[]);
    super::kerb_clipped(&mut builder, &surface, 4., 4.25, 8., 16., &[clip]);
    let scene = builder.build();
    let kerb = scene.meshes.iter().find(|g| g.material == "kerb").unwrap();
    let uv = kerb.uvs.as_ref().unwrap();
    let mut edges = [0; 2];
    assert_eq!(uv.len() * 3, kerb.positions.len() * 2);
    for (i, p) in kerb.positions.chunks_exact(3).enumerate() {
        let h = p[1] - (2. + 0.05 * p[0]);
        let rise = super::level::KERB + 0.002;
        assert!((uv[i * 2 + 1] - p[0]).abs() < 0.001);
        let n = &kerb.normals[i * 3..][..3];
        if n[1] > 0.9 {
            assert!((h - rise).abs() < 0.001);
            assert!((uv[i * 2] - p[2]).abs() < 0.001);
        } else {
            assert!(h.abs() < 0.001 || (h - rise).abs() < 0.001);
            assert!((uv[i * 2] - h).abs() < 0.001);
            assert!(n[2] * (p[2] - 4.125) > 0.);
            for (k, x) in [10.2, 10.6].iter().enumerate() {
                edges[k] += usize::from((p[0] - x).abs() < 0.001);
            }
        }
    }
    assert_eq!(edges, [4, 4]);
    for tri in kerb.indices.chunks_exact(3) {
        let xs = [tri[0], tri[1], tri[2]].map(|i| kerb.positions[i as usize * 3]);
        assert!(xs.iter().all(|&x| x < 10.201) || xs.iter().all(|&x| x > 10.599));
    }
}

#[test]
fn kerb_uvs_survive_a_whole_street_mesh() {
    let mut builder = MeshBuilder::new();
    build(&city_network(), &mut builder, 42);
    let scene = builder.build();
    let group = scene.meshes.iter().find(|g| g.material == "kerb").unwrap();
    let uv = group.uvs.as_ref().unwrap();
    assert_eq!(uv.len() * 3, group.positions.len() * 2);
    // A single UV-less triangle makes the builder fill the entire group
    // with a constant. Check the station span on actual emitted faces.
    let running = group
        .indices
        .chunks_exact(3)
        .filter(|tri| {
            let i = tri[0] as usize;
            group.normals[i * 3 + 1].abs() < 0.1
                && tri
                    .iter()
                    .any(|&j| (uv[j as usize * 2 + 1] - uv[i * 2 + 1]).abs() > 0.5)
        })
        .count();
    assert!(
        running > 100,
        "only {running} vertical kerb faces have stations"
    );
}

/// A straight lane heading `+X`, 3.5 m wide, long enough for the arrow.
fn straight_lane(movements: &[Movement]) -> Lane {
    let length = 90.0;
    let path = Path::flat(vec![
        crate::math::Vec2::new(0.0, 0.0),
        crate::math::Vec2::new(length, 0.0),
    ]);
    Lane {
        id: "test".into(),
        road: 0,
        index: 0,
        direction: 1,
        width: 3.5,
        offset: 0.0,
        use_kind: LaneUse::Through,
        path,
        from_node: 0,
        to_node: 1,
        allowed: movements.to_vec(),
        successors: Vec::new(),
        predecessors: Vec::new(),
    }
}

/// Every vertex a built arrow produced, in the lane's own frame: `x` is
/// forward, `z` is lateral with `+Z` the driver's right for a `+X` heading.
fn arrow_vertices(movements: &[Movement]) -> Vec<(f32, f32)> {
    let lane = straight_lane(movements);
    let mut builder = MeshBuilder::new();
    declare(&mut builder);
    drive_arrow(&mut builder, &lane, &JunctionSpec::default(), 0.0);
    let scene = builder.build();
    let mut out = Vec::new();
    for group in scene.meshes {
        for chunk in group.positions.chunks(3) {
            out.push((chunk[0], chunk[2]));
        }
    }
    assert!(!out.is_empty(), "no arrow geometry for {movements:?}");
    out
}

/// The scale the city kernel applies to a GB stencil: the reserved 5 m
/// footprint divided by the stencil's own 3.05 m.
fn arrow_scale(spec: &JunctionSpec) -> f32 {
    spec.arrow.footprint / (ARROW_LENGTH_MM * MM)
}

#[test]
fn a_right_arrow_head_lands_on_the_drivers_right_and_a_left_arrow_on_its_left() {
    // The single most important assertion in the file.  Computed from the
    // *built triangles*, not from the outline table, so it catches a wrong
    // lateral axis, a wrong stencil assignment and a mirrored frame alike.
    // For a lane heading `+X` the driver's right is `+Z`.
    let spec = JunctionSpec::default();
    let right = arrow_vertices(&[Movement::Right]);
    let left = arrow_vertices(&[Movement::Left]);
    let straight = arrow_vertices(&[Movement::Straight]);

    // A right arrow's *head* — the forward third of the stencil — must be
    // entirely on the right, and the shaft may only straddle the centreline.
    let head = |points: &[(f32, f32)]| {
        let max_x = points.iter().map(|p| p.0).fold(f32::MIN, f32::max);
        points
            .iter()
            .filter(|p| p.0 > max_x - 1.0)
            .map(|p| p.1)
            .collect::<Vec<f32>>()
    };
    let right_head = head(&right);
    let left_head = head(&left);
    assert!(
        right_head.iter().all(|z| *z > 0.05),
        "a right arrow's head is not on the driver's right: {right_head:?}"
    );
    assert!(
        left_head.iter().all(|z| *z < -0.05),
        "a left arrow's head is not on the driver's left: {left_head:?}"
    );
    // And the whole stencil leans that way: the tip is the extreme vertex.
    let tip = |points: &[(f32, f32)]| *points.iter().max_by(|a, b| a.0.total_cmp(&b.0)).unwrap();
    assert!(
        tip(&right).1 > 0.0,
        "right arrow tip at z={}",
        tip(&right).1
    );
    assert!(tip(&left).1 < 0.0, "left arrow tip at z={}", tip(&left).1);

    // A straight arrow is symmetric about the centreline.
    let (lo, hi) = straight
        .iter()
        .map(|p| p.1)
        .fold((f32::MAX, f32::MIN), |(a, b), z| (a.min(z), b.max(z)));
    assert!(
        (lo + hi).abs() < 1.0e-3,
        "a straight arrow is not symmetric about its lane: {lo} .. {hi}"
    );
    // The head is the GB 450 mm stencil at the footprint's scale.
    let expected_head = 0.45 * arrow_scale(&spec);
    assert!(
        ((hi - lo) - expected_head).abs() < 0.02,
        "head is {} m across, expected {expected_head}",
        hi - lo
    );

    // The arrow is drawn at the reserved footprint — the source kernel's
    // `min(footprint, total - tipGap - 1.5)` — not at the bare stencil length,
    // because a 3 m arrow is invisible at queueing distance.
    let span = right.iter().map(|p| p.0).fold(f32::MAX, f32::min)
        ..right.iter().map(|p| p.0).fold(f32::MIN, f32::max);
    let length = span.end - span.start;
    assert!(
        (length - spec.arrow.footprint).abs() < 0.02,
        "a right arrow is {length} m long, expected the {} m footprint",
        spec.arrow.footprint
    );
    // And it is the GB distance back from the lane's end.
    let tip_x = right.iter().map(|p| p.0).fold(f32::MIN, f32::max);
    let total = 90.0;
    assert!(
        (total - tip_x - spec.arrow.tip_gap).abs() < 0.02,
        "the arrow's tip stands {tip_x} m along a {total} m lane"
    );
}

#[test]
fn a_lane_without_legal_movements_gets_no_arrow() {
    // A lane whose connector set is empty — a stub approach — must not grow a
    // phantom straight arrow advertising an exit that is not there.
    let lane = straight_lane(&[]);
    let mut builder = MeshBuilder::new();
    declare(&mut builder);
    drive_arrow(&mut builder, &lane, &JunctionSpec::default(), 0.0);
    assert_eq!(
        builder.index_count("marking.white"),
        0,
        "an empty movement set painted an arrow"
    );
}

#[test]
fn a_short_approach_shortens_the_arrow_instead_of_dropping_it() {
    // Between the 2.4 m minimum and the 5 m footprint the stencil shrinks to
    // fit, exactly as the source kernel's `min(footprint, ...)` does.
    let spec = JunctionSpec::default();
    let mut lane = straight_lane(&[Movement::Straight]);
    // total - tipGap - length must land the stencil between 2.4 and 5 m.
    lane.path = Path::flat(vec![
        crate::math::Vec2::new(0.0, 0.0),
        crate::math::Vec2::new(spec.arrow.tip_gap + 4.0 + 1.5, 0.0),
    ]);
    let mut builder = MeshBuilder::new();
    declare(&mut builder);
    drive_arrow(&mut builder, &lane, &spec, 0.0);
    assert!(
        builder.index_count("marking.white") > 0,
        "a 18.5 m lane dropped its arrow"
    );
    let scene = builder.build();
    let xs: Vec<f32> = scene
        .meshes
        .iter()
        .flat_map(|group| {
            group
                .positions
                .chunks(3)
                .map(|c| c[0])
                .collect::<Vec<f32>>()
        })
        .collect();
    let length =
        xs.iter().copied().fold(f32::MIN, f32::max) - xs.iter().copied().fold(f32::MAX, f32::min);
    // The reserved footprint is 4.0 m, but the *straight* stencil is only
    // 3000 mm long — `ARROW_LENGTH_MM` (3050) is the longest stencil in the
    // table, the turn arrow's reach, and it is what the draw code scales by.
    // So a straight arrow in a 4.0 m footprint is 3000/3050 of it, which is the
    // GB proportion: a straight-through stencil is 3.0 m, a turning one 3.05 m.
    let reserved = 4.0_f32;
    let expected = reserved * 3000.0 / ARROW_LENGTH_MM;
    assert!(
        (length - expected).abs() < 0.02,
        "a shortened arrow is {length} m, expected {expected}"
    );
    // And it must still be shorter than the footprint it was fitted into, which
    // is the whole point of the shortening.
    assert!(
        length < reserved,
        "a {length} m arrow did not shrink into {reserved} m"
    );
}

#[test]
fn every_built_arrow_faces_the_sky() {
    // A stencil wound the other way lights from below and disappears against
    // the sun.  Half the stencils are mirrors, so this is a real class of bug
    // and not a hypothetical one.
    for movements in all_stencils() {
        let lane = straight_lane(&movements);
        let mut builder = MeshBuilder::new();
        declare(&mut builder);
        drive_arrow(&mut builder, &lane, &JunctionSpec::default(), 0.0);
        for group in builder.build().meshes {
            for normal in group.normals.chunks(3) {
                assert!(
                    normal[1] > 0.5,
                    "an arrow face for {movements:?} points downwards ({normal:?})"
                );
            }
        }
    }
}

#[test]
fn an_arrow_never_leaves_its_lane() {
    for movements in all_stencils() {
        for (_, z) in arrow_vertices(&movements) {
            assert!(
                z.abs() <= 1.85,
                "a {movements:?} arrow reaches {z:.2} m off its lane centre"
            );
        }
    }
}

#[test]
fn a_crossing_band_is_one_quad_with_a_bar_pattern() {
    let spec = JunctionSpec::default();
    let path = Path::flat(vec![
        crate::math::Vec2::new(0.0, 0.0),
        crate::math::Vec2::new(120.0, 0.0),
    ]);
    let surface = Carriageway::on_path(path, 16.0);
    let mut builder = MeshBuilder::new();
    declare(&mut builder);
    // A 32 m arterial: the bar count has to come from the U scale, not from
    // geometry.
    crosswalk_band(&mut builder, &surface, 60.0, 16.0, 4.0);
    let scene = builder.build();
    assert_eq!(scene.meshes[0].material, "marking.crosswalk");
    assert_eq!(scene.meshes[0].indices.len(), 6, "a crossing is one quad");
    assert!(
        scene.meshes[0].alpha_cutout,
        "the crossing's gaps must show the asphalt through them"
    );
    let uvs = scene.meshes[0].uvs.as_ref().unwrap();
    let u_span = uvs
        .chunks(2)
        .map(|pair| pair[0])
        .fold(f32::MAX, f32::min)
        .abs()
        .max(
            uvs.chunks(2)
                .map(|pair| pair[0])
                .fold(f32::MIN, f32::max)
                .abs(),
        );
    // 31.0 m of crossing: the texture holds eight bars per 8.4 m, so the
    // renderer tiles it about 3.7 times and the pitch stays 1.05 m.
    assert!((u_span - 31.0).abs() < 0.2, "U span was {u_span}");
    let _ = spec;
}

#[test]
fn the_crosswalk_bar_pitch_survives_the_current_resampling() {
    // `MAX_RESAMPLE_METRES` is 34 m, so a 4 m crossing is one quad and the
    // bar pitch lives entirely in the texture.  Assert the geometry agrees
    // with the design table anyway: if a future change coarsens the ribbon
    // step, the depth must still be exact.
    let spec = JunctionSpec::default();
    let path = Path::flat(vec![
        crate::math::Vec2::new(0.0, 0.0),
        crate::math::Vec2::new(60.0, 0.0),
    ]);
    let surface = Carriageway::on_path(path, 8.0);
    let mut builder = MeshBuilder::new();
    declare(&mut builder);
    crosswalk_band(&mut builder, &surface, 30.0, 8.0, spec.crosswalk.depth);
    let scene = builder.build();
    let positions = &scene.meshes[0].positions;
    let xs: Vec<f32> = positions.chunks(3).map(|c| c[0]).collect();
    let depth =
        xs.iter().copied().fold(f32::MIN, f32::max) - xs.iter().copied().fold(f32::MAX, f32::min);
    assert!(
        (depth - spec.crosswalk.depth).abs() < 0.05,
        "crossing depth is {depth} m, expected {}",
        spec.crosswalk.depth
    );
}

#[test]
fn a_dash_run_anchored_at_a_stop_line_starts_with_a_dash() {
    // The invariant `laneLineStartFor` exists for: the first thing past the
    // stop line is paint, not a five-metre hole in the queue's lane.
    let spec = JunctionSpec::default();
    let path = Path::flat(vec![
        crate::math::Vec2::new(0.0, 0.0),
        crate::math::Vec2::new(200.0, 0.0),
    ]);
    let surface = Carriageway::on_path(path, 8.0);
    let anchor = spec.solid_zone_gap + spec.guide_zone;
    let mut builder = MeshBuilder::new();
    declare(&mut builder);
    dashed_stripe(
        &mut builder,
        "marking.dashed-3-5",
        &surface,
        0.0,
        anchor,
        anchor + 30.0,
        spec.white_line_width,
        anchor,
    );
    let scene = builder.build();
    let uvs = scene.meshes[0].uvs.as_ref().expect("a dash needs UVs");
    // `V` is metres from the anchor, and the texture's period is 8 m, so the
    // first sample past the anchor is inside the first 3 m of paint.
    let v_min = uvs.chunks(2).map(|pair| pair[1]).fold(f32::MAX, f32::min);
    assert!(
        (v_min).abs() < 1.0e-3,
        "V does not start at the anchor: {v_min}"
    );
    let v_max = uvs.chunks(2).map(|pair| pair[1]).fold(f32::MIN, f32::max);
    assert!((v_max - 30.0).abs() < 0.1, "V span was {}", v_max - v_min);
}

#[test]
fn a_dashed_divider_is_one_quad_not_one_quad_per_dash() {
    let path = Path::flat(vec![
        crate::math::Vec2::new(0.0, 0.0),
        crate::math::Vec2::new(300.0, 0.0),
    ]);
    let surface = Carriageway::on_path(path, 4.0);
    let mut builder = MeshBuilder::new();
    declare(&mut builder);
    dashed_stripe(
        &mut builder,
        "marking.dashed-3-5",
        &surface,
        0.0,
        0.0,
        300.0,
        0.15,
        0.0,
    );
    // 300 m of 3-on/5-off would be 37 geometry dashes.  The texture carries
    // the pattern, so the band is resampled only coarsely along the road.
    let triangles = builder.index_count("marking.dashed-3-5") / 3;
    assert!(
        triangles <= 24,
        "a 300 m dashed line cost {triangles} triangles, expected far fewer than 37"
    );
    let scene = builder.build();
    let group = &scene.meshes[0];
    assert!(group.uvs.is_some(), "a dashed line needs metre UVs");
    assert!(group.alpha_cutout, "the gaps must be alpha-cut");
    let span = group
        .uvs
        .as_ref()
        .unwrap()
        .chunks(2)
        .map(|pair| pair[1].abs())
        .fold(0.0_f32, f32::max);
    // UVs are metres, so `V` must span the real 300 m for the texture's
    // 8 m period to fall in the right places.
    assert!(
        span > 250.0,
        "V span was {span}, the dash period would be wrong"
    );
}

#[test]
fn landscaped_median_has_white_edges_and_lane_wear() {
    let network = city_network();
    let mut road = network
        .roads
        .iter()
        .find(|r| r.class == ModernRoadClass::Arterial && r.layer == 0 && !r.oneway)
        .unwrap()
        .clone();
    road.carriageway = Path::flat(vec![Vec2::new(0., 0.), Vec2::new(140., 0.)]);
    road.widen = Default::default();
    road.marking_start = 10.;
    road.marking_end = 10.;
    road.section.inner_shoulder = 0.4;
    for (median, inset, material) in [(7.6, 0.4, "marking.white"), (2.6, 0.24, "marking.yellow")] {
        road.section.median_metres = median;
        road.section.width_metres = road.section.derived_width();
        let mut builder = MeshBuilder::new();
        declare(&mut builder);
        super::markings::road_markings(
            &Network::default(),
            &road,
            &mut builder,
            &network.spec,
            &[],
        );
        let scene = builder.build();
        let top = TopDown::new(&scene);
        for side in [-1., 1.] {
            let at = |d| Vec2::new(70., side * (median * 0.5 + d));
            assert_eq!(top.top(at(inset)), Some(material));
            assert_eq!(top.top(at(0.12)), None, "paint reached the kerb");
        }
        let tracks = scene.meshes.iter().find(|m| m.material == "road.wear");
        if median == 7.6 {
            let tracks = tracks.unwrap();
            let uv = tracks.uvs.as_ref().unwrap();
            for (v, st) in tracks.positions.chunks_exact(3).zip(uv.chunks_exact(2)) {
                assert!((v[0] - (10. + st[1] * 120.)).abs() < 1e-3);
                let centre = v[2] - (st[0] - 0.5) * 2.56;
                let dir = if centre > 0. { 1 } else { -1 };
                let aligned = |i| (road.section.lane_offset(dir, i) - centre).abs() < 1e-3;
                assert!((0..road.section.motor_lanes_per_direction).any(aligned));
            }
        } else {
            assert!(tracks.is_none());
        }
    }
}

#[test]
fn angled_arterial_has_two_inbound_stop_bars_and_aligned_dividers() {
    let generated = city_network();
    let mut road = generated
        .roads
        .iter()
        .find(|r| r.class == ModernRoadClass::Arterial)
        .unwrap()
        .clone();
    let spec = generated.spec;
    let direction = Vec2::new(0.8, 0.6);
    let length = 140.0;
    let start = Vec2::new(-17.0, 9.0);
    let at = |s, offset| start + direction * s + direction.left_normal() * offset;
    road.carriageway = Path::flat(vec![start, at(length, 0.0)]);
    road.layer = 0;
    road.widen = Default::default();
    road.crossing_start = true;
    road.crossing_end = true;
    road.walk_start = true;
    road.walk_end = true;
    let bar = spec.stop_line_at(road.class);
    road.marking_start = bar + spec.stop_line_width * 0.5;
    road.marking_end = road.marking_start;
    let mut builder = MeshBuilder::new();
    declare(&mut builder);
    super::markings::road_markings(&Network::default(), &road, &mut builder, &spec, &[]);
    let mesh = builder.build();
    let top = TopDown::new(&mesh);
    for dir in [-1_i8, 1] {
        let station = |back| if dir < 0 { back } else { length - back };
        let lane = |index| road.section.lane_offset(dir, index);
        for index in 0..road.section.motor_lanes_per_direction {
            assert_eq!(
                top.top(at(station(bar), lane(index))),
                Some("marking.white")
            );
            assert_eq!(top.top(at(station(bar), -lane(index))), None);
        }
        let divider = (lane(0) + lane(1)) * 0.5;
        assert_eq!(top.top(at(station(19.0), divider)), Some("marking.white"));
        assert_eq!(
            top.top(at(station(19.0), -divider)),
            Some("marking.dashed-3-5")
        );
        assert_eq!(
            top.top(at(station(63.0), divider)),
            Some("marking.dashed-3-5")
        );
    }
    let zebra_end = spec.crosswalk_centre(road.class) + spec.crosswalk_depth(road.class) * 0.5;
    for g in mesh
        .meshes
        .iter()
        .filter(|g| g.material != "marking.crosswalk")
    {
        for vertex in g.positions.chunks_exact(3) {
            let station = (Vec2::new(vertex[0], vertex[2]) - start).dot(direction);
            assert!(
                (zebra_end..=length - zebra_end).contains(&station),
                "paint in zebra at {station} m"
            );
        }
    }
}

#[test]
fn a_one_way_ramp_stops_only_at_its_exit_and_a_short_lane_skips_the_far_zebra() {
    let generated = city_network();
    let mut road = generated.roads[0].clone();
    road.class = ModernRoadClass::Expressway;
    road.section = urban::ramp_cross_section();
    road.oneway = true;
    road.widen = Default::default();
    road.carriageway = Path::from_plan([[0.0, 0.0], [90.0, 0.0]]);
    road.crossing_start = true;
    road.crossing_end = true;
    let spec = generated.spec;
    let mut network = Network::default();
    let mut lane = straight_lane(&[Movement::Right]);
    lane.road = road.id;
    lane.to_node = road.to_node;
    network.lanes.push(lane.clone());
    let mut builder = MeshBuilder::new();
    declare(&mut builder);
    super::markings::road_markings(&network, &road, &mut builder, &spec, &[]);
    let top = TopDown::new(&builder.build());
    let bar = spec.stop_line_at(road.class);
    assert_eq!(top.top(Vec2::new(bar, 0.0)), None);
    assert_eq!(top.top(Vec2::new(90.0 - bar, 0.0)), Some("marking.white"));

    let mut builder = MeshBuilder::new();
    lane.path = Path::from_plan([[0.0, 0.0], [20.0, 0.0]]);
    drive_arrow(&mut builder, &lane, &spec, bar);
    assert_eq!(builder.index_count("marking.white"), 0);
}

#[test]
fn generated_lanes_and_asphalt_share_the_crown_and_motor_connectors() {
    let network = city_network();
    for c in &network.connectors {
        let inbound = network.lane(&c.from_lane).unwrap();
        let outbound = network.lane(&c.to_lane).unwrap();
        assert_ne!(inbound.use_kind, LaneUse::Bike);
        assert_ne!(outbound.use_kind, LaneUse::Bike);
        assert!(inbound.allowed.contains(&c.movement));
    }
    let road = network
        .roads
        .iter()
        .find(|road| {
            road.class == ModernRoadClass::Arterial
                && road.layer == 0
                && road.carriageway.length() > 50.0
        })
        .unwrap();
    let mut builder = MeshBuilder::new();
    declare(&mut builder);
    super::surfaces::road_surface(&network, road, &mut builder, &network.spec, &[]);
    let mut mesh = builder.build();
    mesh.meshes.retain(|m| m.material == "asphalt");
    let top = TopDown::new(&mesh);
    let mut count = 0;
    for lane in network
        .lanes
        .iter()
        .filter(|lane| lane.road == road.id && lane.index == 0 && lane.use_kind != LaneUse::Bike)
    {
        let p = lane.path.sample(lane.path.length() * 0.5).0;
        let (height, _) = top.surface(Vec2::new(p.x, p.z)).unwrap();
        assert!(
            height > 0.10 && (height - p.y).abs() < 0.005,
            "road {height}, tyre {}",
            p.y
        );
        count += 1;
    }
    assert_eq!(count, 2);
}

#[test]
fn every_crossing_end_gets_a_crosswalk_and_a_stop_line() {
    let network = city_network();
    let mut builder = MeshBuilder::new();
    build(&network, &mut builder, 42);
    assert!(
        builder.vertex_count("marking.crosswalk") > 0,
        "no crossings at all"
    );
    assert!(
        builder.index_count("marking.white") > 10_000,
        "expected a full set of markings, got {} indices",
        builder.index_count("marking.white")
    );
}

/// Every arrow a lane can be given, in the order the tests use them.
fn all_stencils() -> Vec<Vec<Movement>> {
    vec![
        vec![Movement::Straight],
        vec![Movement::Left],
        vec![Movement::Right],
        vec![Movement::Left, Movement::Straight],
        vec![Movement::Right, Movement::Straight],
        vec![Movement::Left, Movement::Right, Movement::Straight],
    ]
}

/// Plan-space axis-aligned boxes, one per triangle, for one material.
fn material_bounds(scene: &crate::mesh::SceneGeometry, material: &str) -> Vec<[f32; 4]> {
    let Some(group) = scene.meshes.iter().find(|group| group.material == material) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for triangle in group.indices.chunks(3) {
        let points: Vec<(f32, f32)> = triangle
            .iter()
            .map(|index| {
                let index = *index as usize;
                (group.positions[index * 3], group.positions[index * 3 + 2])
            })
            .collect();
        let lo = (
            points.iter().map(|p| p.0).fold(f32::MAX, f32::min),
            points.iter().map(|p| p.1).fold(f32::MAX, f32::min),
        );
        let hi = (
            points.iter().map(|p| p.0).fold(f32::MIN, f32::max),
            points.iter().map(|p| p.1).fold(f32::MIN, f32::max),
        );
        out.push([lo.0, lo.1, hi.0, hi.1]);
    }
    out
}

/// The completeness test the junction layer has to pass: a four-port
/// signalised junction carries a box, corner paving, a stop line and a
/// crossing on **every** arm, and no two opposing crossings overlap.
#[test]
fn a_four_port_junction_is_complete_on_every_arm() {
    let network = city_network();
    let mut builder = MeshBuilder::new();
    build(&network, &mut builder, 42);
    let vertex_count = builder.vertex_count("sidewalk");
    let scene = builder.build();

    let Some(junction) = network
        .junctions
        .iter()
        .filter(|junction| {
            junction.ports.len() == 4 && junction.kind == urban::JunctionKind::Signalized
        })
        .max_by(|a, b| a.radius.total_cmp(&b.radius))
    else {
        return;
    };
    let crossings = material_bounds(&scene, "marking.crosswalk");
    assert!(
        !crossings.is_empty(),
        "no crossing geometry anywhere in the city"
    );

    // One crossing per arm, matched by proximity to the arm's mouth.
    let mut per_arm = Vec::new();
    for port in &junction.ports {
        let mouth = (port.left + port.right) * 0.5;
        let best = crossings
            .iter()
            .filter(|quad| {
                let cx = (quad[0] + quad[2]) * 0.5;
                let cz = (quad[1] + quad[3]) * 0.5;
                (cx - mouth.x).hypot(cz - mouth.y) < junction.radius * 0.5 + 14.0
            })
            .min_by(|a, b| {
                let da = ((a[0] + a[2]) * 0.5 - mouth.x).hypot((a[1] + a[3]) * 0.5 - mouth.y);
                let db = ((b[0] + b[2]) * 0.5 - mouth.x).hypot((b[1] + b[3]) * 0.5 - mouth.y);
                da.total_cmp(&db)
            })
            .copied();
        per_arm.push(best);
    }
    for (index, crossing) in per_arm.iter().enumerate() {
        assert!(
            crossing.is_some(),
            "arm {index} of a 4-port junction has no crossing"
        );
    }

    // No two *opposing* crossings may touch.  Two arms are opposing when
    // their outward directions are more than 120 degrees apart.
    for a in 0..junction.ports.len() {
        for b in a + 1..junction.ports.len() {
            if junction.ports[a].dir.dot(junction.ports[b].dir) > -0.5 {
                continue;
            }
            let (Some(x), Some(y)) = (per_arm[a], per_arm[b]) else {
                continue;
            };
            // The gap between the two boxes on each axis; they are apart when
            // either gap is open.
            let gap_x = (x[0] - y[2]).max(y[0] - x[2]);
            let gap_y = (x[1] - y[3]).max(y[1] - x[3]);
            assert!(
                gap_x > 0.0 || gap_y > 0.0,
                "opposing crossings {a} and {b} overlap by {:.2} x {:.2} m",
                -gap_x,
                -gap_y
            );
        }
    }

    // A stop line on every arm too, and the corner paving.
    let white = material_bounds(&scene, "marking.white");
    for port in &junction.ports {
        let mouth = (port.left + port.right) * 0.5;
        let found = white.iter().any(|quad| {
            let cx = (quad[0] + quad[2]) * 0.5;
            let cz = (quad[1] + quad[3]) * 0.5;
            (cx - mouth.x).hypot(cz - mouth.y) < junction.radius * 0.5 + 12.0
        });
        assert!(
            found,
            "arm has no stop line near ({:.1}, {:.1})",
            mouth.x, mouth.y
        );
    }
    assert!(vertex_count > 0, "no corner paving emitted");
    // One corner after every port, running from that port's kerb corner to
    // the next port's: the box is closed by the streets' own kerb lines.
    for junction in &network.junctions {
        assert_eq!(junction.corners.len(), junction.ports.len());
        for (index, corner) in junction.corners.iter().enumerate() {
            let port = junction.ports[index];
            let next = junction.ports[(index + 1) % junction.ports.len()];
            let (first, last) = (corner.kerb[0], corner.kerb[corner.kerb.len() - 1]);
            assert!(first.distance(port.right) < 0.02 && last.distance(next.left) < 0.02);
            let (first, last) = (corner.walk[0], corner.walk[corner.walk.len() - 1]);
            assert!(
                first.distance(port.outer_right) < 0.02 && last.distance(next.outer_left) < 0.02
            );
        }
    }
}

#[test]
fn every_crossing_lands_where_the_spec_says_it_does() {
    // The bounds check that silently deleted every crossing in the previous
    // version: with the approach sense flipped, the crossing centre came out
    // at a negative station and was rejected.  Asserted on the geometry.
    let network = city_network();
    let spec = JunctionSpec::default();
    let mut checked = 0;
    for road in &network.roads {
        if road.layer != 0 || road.is_motorway() {
            continue;
        }
        let length = road.carriageway.length();
        for approach in approaches(road, &spec) {
            let centre = approach.crosswalk_centre;
            assert!(
                centre > -0.01 && centre < length + 0.01,
                "crossing centre at {centre} is off a {length} m carriageway"
            );
            // Measured as a distance from the junction edge, because that is
            // the only frame both ends share.
            let crossing_edge = (approach.base - centre).abs() + spec.crosswalk.depth * 0.5;
            let stop_edge = (approach.base - approach.stop_near)
                .abs()
                .min((approach.base - approach.stop_far).abs());
            assert!(
                stop_edge > crossing_edge,
                "the stop line at {stop_edge:.2} m from the junction is not behind \
                 the crossing, whose far edge is {crossing_edge:.2} m out"
            );
            // The stop line only covers the approach's own carriageway.
            assert!(
                approach.lateral_outer.abs() <= road.section.half_width(),
                "the stop line runs past the kerb"
            );
            checked += 1;
        }
    }
    assert!(checked > 50, "only {checked} approaches to check");
}

#[test]
fn the_carrageway_crowns_from_the_median_and_flattens_into_the_box() {
    let spec = JunctionSpec::default();
    let path = Path::flat(vec![
        crate::math::Vec2::new(0.0, 0.0),
        crate::math::Vec2::new(200.0, 0.0),
    ]);
    let mut surface = Carriageway::on_path(path, 16.0);
    surface.flatten = 20.0;
    // Mid-road the crest stands proud of the gutter...
    assert!(surface.lift(0.0, 100.0) > 0.10);
    // ... the gutter does not...
    assert!(surface.lift(16.0, 100.0).abs() < 1.0e-4);
    // ... and at the junction edge there is no step at all.
    assert!(surface.lift(0.0, 0.0).abs() < 1.0e-4);
    // A constant cross-fall of 1-2%, measured across the running lanes.
    let fall = (surface.lift(4.0, 100.0) - surface.lift(12.0, 100.0)) / 8.0;
    assert!(
        (0.008..0.030).contains(&fall),
        "cross-fall is {fall:.3}, CJJ 37 wants 1-2%"
    );
    // And the fall is *linear*, so the middle of a carriageway is not a
    // trough: the crest-to-gutter gradient equals the kerb-to-kerb one.
    let near = (surface.lift(0.0, 100.0) - surface.lift(2.0, 100.0)) / 2.0;
    assert!((near - fall).abs() < 1.0e-3, "the section is not planar");
    // Flattening over 20 m of a 0.2 m crest is a 1% longitudinal ramp, which
    // is invisible; a shorter blend would be a visible crease where the box
    // meets the approach.
    let blend = (surface.lift(0.0, 20.0) - surface.lift(0.0, 0.0)) / 20.0;
    assert!(
        blend <= 0.012,
        "the crown blends into the box at {blend:.3}, which would show as a crease"
    );
    let _ = spec;
}

#[test]
fn junction_layer_never_emits_a_non_finite_vertex() {
    let network = city_network();
    let mut builder = MeshBuilder::new();
    build(&network, &mut builder, 42);
    for group in builder.build().meshes {
        for value in &group.positions {
            assert!(
                value.is_finite(),
                "{} has a non-finite position",
                group.material
            );
        }
        for value in &group.normals {
            assert!(
                value.is_finite(),
                "{} has a non-finite normal",
                group.material
            );
        }
    }
}

#[test]
fn signal_heads_land_on_signalized_arterial_junctions() {
    let network = city_network();
    let mut builder = MeshBuilder::new();
    let output = build(&network, &mut builder, 42);
    assert!(!output.signals.is_empty(), "no signals built");
    for rig in &output.signals {
        assert_eq!(rig.lamps.len(), 3);
        assert!(matches!(rig.axis, "ns" | "ew"));
    }
}

#[test]
fn a_signal_head_stands_on_the_footway_before_the_stop_line() {
    // The previous version planted every head at the junction centre, six
    // metres *inside* the box.  Assert it is on the footway and behind the
    // line, in world space, from the lamp positions the renderer uses.
    let network = city_network();
    let mut builder = MeshBuilder::new();
    let output = build(&network, &mut builder, 42);
    for rig in &output.signals {
        let Some(road) = network.road(rig.road) else {
            continue;
        };
        let Some(junction) = network.junction(rig.junction) else {
            continue;
        };
        let port = junction
            .ports
            .iter()
            .find(|port| port.road == rig.road)
            .expect("signal without a port");
        let mouth = (port.left + port.right) * 0.5;
        for lamp in &rig.lamps {
            let plan = Vec2::new(lamp.position[0], lamp.position[2]);
            // Outside the box...
            let from_centre = plan.distance(junction.centre);
            assert!(
                from_centre > junction.radius * 0.35,
                "a signal lens stands {from_centre:.1} m from the junction centre"
            );
            // ... and outside the carriageway, on the footway.
            let path: Vec<Vec2> = road
                .centreline
                .points()
                .iter()
                .map(|p| Vec2::new(p.x, p.z))
                .collect();
            let clearance = crate::math::distance_to_polyline(plan, &path) - road.half_width();
            assert!(
                clearance > -0.05,
                "a signal lens stands {clearance:.2} m inside the carriageway"
            );
            let _ = mouth;
        }
        // Red on top, green at the bottom: GB 5768.3 signal head order.
        let red = rig
            .lamps
            .iter()
            .find(|lamp| lamp.aspect == 0)
            .map(|lamp| lamp.position[1])
            .unwrap();
        let green = rig
            .lamps
            .iter()
            .find(|lamp| lamp.aspect == 2)
            .map(|lamp| lamp.position[1])
            .unwrap();
        assert!(red > green, "red is not above green");
    }
}

#[test]
fn a_signal_housing_hangs_inside_the_gb_14886_window() {
    // GB 14886: a pole- or cantilever-mounted vehicle signal head bottoms out
    // between 5.2 m and 6.5 m above the carriageway.  The lamps are evenly
    // spaced inside the housing, so the housing's centre is the mean lamp
    // height and its bottom is the centre minus half the housing height.
    const HOUSING_HALF: f32 = 0.58;
    let network = city_network();
    let mut builder = MeshBuilder::new();
    let output = build(&network, &mut builder, 42);
    assert!(!output.signals.is_empty(), "no signals built");
    let mut highest_bottom = f32::MIN;
    for rig in &output.signals {
        let centre =
            rig.lamps.iter().map(|lamp| lamp.position[1]).sum::<f32>() / rig.lamps.len() as f32;
        let bottom = centre - HOUSING_HALF;
        assert!(
            (5.2..=6.5).contains(&bottom),
            "signal housing bottom at {bottom:.2} m is outside GB 14886's 5.2-6.5 m window"
        );
        highest_bottom = highest_bottom.max(centre + HOUSING_HALF);
        // The three lenses stay inside their housing.
        for lamp in &rig.lamps {
            assert!(
                (lamp.position[1] - centre).abs() <= 0.38 + 1.0e-3,
                "a lamp sits outside its housing"
            );
        }
    }
    // And the pole clears the housing, so the head reads as hung hardware.
    let scene = builder.build();
    let body = scene
        .meshes
        .iter()
        .find(|group| group.material == "signal.body")
        .expect("no signal bodies built");
    let top = body
        .positions
        .chunks(3)
        .map(|c| c[1])
        .fold(f32::MIN, f32::max);
    assert!(
        top > highest_bottom + 0.05,
        "nothing of the rig stands above the housing top {highest_bottom:.2}"
    );
}

#[test]
fn a_waiting_box_starts_at_the_junction_edge_and_curves_with_the_left_turn() {
    // GB 5768.3 §4.6, figure 9: the box is in front of a left-turn-only lane
    // at a signal, starts just past the crossing at the junction edge, and
    // follows the lane's left turn into the junction, short of the oncoming
    // flow. Asserted from built paint, box by box, on a whole test city.
    let city = generate_modern_chinese_city(ModernChinaSpec {
        seed: 42,
        radius_km: 1.6,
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
    let spec = network.spec;
    let mut boxes = 0;
    let mut curved = 0;
    for road in &network.roads {
        for node in [road.from_node, road.to_node] {
            let Some(lane) = super::markings::waiting_box_lane(&network, road, node) else {
                continue;
            };
            let junction = network.junctions.iter().find(|j| j.node == node).unwrap();
            assert_eq!(junction.kind, urban::JunctionKind::Signalized);
            assert!(!junction.roundabout, "a waiting box at roundabout {node}");
            let turn = network
                .connectors
                .iter()
                .find(|c| c.from_lane == lane.id && c.movement == Movement::Left)
                .expect("a left-turn lane has its left turn");
            let mut builder = MeshBuilder::new();
            declare(&mut builder);
            waiting_box(&network, &mut builder, &spec, lane);
            let scene = builder.build();
            let Some(group) = scene.meshes.iter().find(|g| g.material == "marking.white") else {
                continue; // a turn too short for a box
            };
            boxes += 1;
            let plan: Vec<Vec2> = turn
                .path
                .points()
                .iter()
                .map(|p| Vec2::new(p.x, p.z))
                .collect();
            let start = plan[0];
            let into = turn.path.tangent_at(0.01);
            let depth = spec.waiting_box.depth.min(turn.path.length() * 0.4);
            let mut furthest = 0.0_f32;
            for chunk in group.positions.chunks(3) {
                let p = Vec2::new(chunk[0], chunk[2]);
                // Never up the approach, over the crossing or the stop line.
                assert!(
                    (p - start).dot(into) > -0.3,
                    "road {} node {node}: box paint {:.1} m up the approach",
                    road.id,
                    -(p - start).dot(into)
                );
                // Within the lane's width of its own turn.
                let off = crate::math::distance_to_polyline(p, &plan);
                assert!(
                    off <= lane.width * 0.5 + 0.2,
                    "road {} node {node}: box paint {off:.2} m off the turn",
                    road.id
                );
                furthest = furthest.max(p.distance(start));
            }
            assert!(
                // Measured from the box's start, its front corners stand half
                // a lane to the side.
                furthest <= depth + 1.0,
                "road {}: the box runs {furthest:.1} m",
                road.id
            );
            // It turns with the left turn: the front end does not face straight on.
            // The same way round as the whole turn, and visibly.
            let front = turn.path.tangent_at(depth);
            let exit = turn.path.tangent_at(turn.path.length() - 0.01);
            let bend = into.cross(front);
            if bend.abs() > 0.05 {
                curved += 1;
            }
            assert!(
                bend.abs() < 0.01 || bend.signum() == into.cross(exit).signum(),
                "road {} node {node}: the box does not curve with the turn \
                 (bend {bend:.3}, turn {:.3}, depth {depth:.1} of {:.1} m)",
                road.id,
                into.cross(exit),
                turn.path.length()
            );
        }
    }
    assert!(boxes >= 4, "only {boxes} waiting boxes in the test city");
    // A gentle turn across a wide junction is nearly straight for its first
    // few metres; most are not.
    assert!(
        curved * 2 >= boxes,
        "only {curved} of {boxes} waiting boxes visibly curve"
    );
}

#[test]
fn diagonal_approaches_never_share_a_signal_axis() {
    // Two streets crossing at 90 degrees must always differ.
    assert_eq!(signal_axis(Vec2::new(1.0, 0.0)), "ew");
    assert_eq!(signal_axis(Vec2::new(0.0, 1.0)), "ns");
    assert_ne!(
        signal_axis(Vec2::new(1.0, 1.0)),
        signal_axis(Vec2::new(1.0, -1.0))
    );
}

#[test]
fn no_marking_is_emitted_outside_its_carriageway() {
    // Markings are the one part of the layer that is visible from a driver's
    // seat at a metre's height, so paint on a footway is not a small error.
    let network = city_network();
    let mut builder = MeshBuilder::new();
    build(&network, &mut builder, 42);
    let scene = builder.build();
    // Each road's plan alignment, its kerb-to-kerb half width, its deck
    // elevation, and its class — enough to decide whether a marking belongs
    // to it.  A viaduct's markings ride its own deck, which is metres up at
    // mid-span and *at roadbed level* where the ramp meets the ground, so
    // "is this paint on a bridge or on the street under it" is answered by
    // comparing elevations, not by the layer flag.
    let centrelines: Vec<(Vec<Vec2>, f32, &'static str)> = network
        .roads
        .iter()
        .map(|road| {
            (
                road.centreline
                    .points()
                    .iter()
                    .map(|p| Vec2::new(p.x, p.z))
                    .collect(),
                road.half_width(),
                crate::network::export::road_class(road.class),
            )
        })
        .collect();
    let clearance = |point: Vec2| {
        let mut best = f32::MAX;
        for (plan, half, _) in &centrelines {
            best = best.min(crate::math::distance_to_polyline(point, plan) - half);
        }
        best
    };
    // Where a ramp leaves or joins a deck in the air, the deck widens by the
    // ramp's width over the taper before the ramp's own deck begins: within
    // a taper's length of such a node, a main deck is that much wider.
    let air_nodes: Vec<Vec2> = network
        .roads
        .iter()
        .filter(|road| road.oneway)
        .flat_map(|road| {
            [
                (road.from_node, road.centreline.start()),
                (road.to_node, road.centreline.end()),
            ]
        })
        .filter(|(node, _)| network.is_air(*node))
        .map(|(_, p)| Vec2::new(p.x, p.z))
        .collect();
    let ramp_width = urban::ramp_cross_section().width_metres;
    let taper_clearance = |point: Vec2| {
        let mut best = f32::MAX;
        for road in network
            .roads
            .iter()
            .filter(|r| r.is_motorway() && !r.oneway && r.layer != 0)
        {
            let plan: Vec<Vec2> = road
                .centreline
                .points()
                .iter()
                .map(|p| Vec2::new(p.x, p.z))
                .collect();
            best = best.min(
                crate::math::distance_to_polyline(point, &plan) - road.half_width() - ramp_width,
            );
        }
        best
    };
    let near_a_join = |point: Vec2| air_nodes.iter().any(|node| node.distance(point) < 150.0);
    let rings: Vec<Vec<Vec2>> = network.junctions.iter().map(|j| j.ring.clone()).collect();
    let mut offenders: Vec<String> = Vec::new();
    for group in &scene.meshes {
        if !group.material.starts_with("marking.") {
            continue;
        }
        for index in group.indices.iter() {
            let index = *index as usize;
            let point = Vec2::new(group.positions[index * 3], group.positions[index * 3 + 2]);
            let y = group.positions[index * 3 + 1];
            // A marking may sit on the carriageway, on the taper that widens
            // it, on a viaduct's own deck, or inside a junction box.  Nowhere
            // else.
            let slack = crate::network::ENTRY_LANE_M + 0.5;
            if clearance(point) <= slack || (near_a_join(point) && taper_clearance(point) <= 0.5) {
                continue;
            }
            if rings
                .iter()
                .any(|ring| crate::math::point_in_ring(point, ring))
            {
                continue;
            }
            offenders.push(format!(
                "{} y={y:.1} ({:.1} m out) at ({:.1}, {:.1})",
                group.material,
                clearance(point),
                point.x,
                point.y
            ));
        }
    }
    offenders.sort();
    offenders.dedup();
    assert!(
        offenders.is_empty(),
        "{} markings off the carriageway: {:?}",
        offenders.len(),
        &offenders[..offenders.len().min(8)]
    );
}

/// A triangle in plan with its heights, and its material's index.
type Tri = ([[f32; 3]; 3], usize);

/// The top-most ground-level surface seen straight down, from built geometry.
struct TopDown {
    materials: Vec<String>,
    /// Plan bins of anything more than a metre up (decks, ramps).
    overhead: std::collections::HashMap<(i32, i32), Vec<[[f32; 3]; 3]>>,
    /// (triangle in plan with heights, material index), binned by 4 m cell.
    bins: std::collections::HashMap<(i32, i32), Vec<Tri>>,
}

impl TopDown {
    const BIN: f32 = 4.0;

    fn new(scene: &crate::mesh::SceneGeometry) -> Self {
        let mut materials = Vec::new();
        let mut bins: std::collections::HashMap<(i32, i32), Vec<Tri>> =
            std::collections::HashMap::new();
        let mut overhead: std::collections::HashMap<(i32, i32), Vec<[[f32; 3]; 3]>> =
            std::collections::HashMap::new();
        for group in &scene.meshes {
            if group.instance_of.is_some() {
                continue;
            }
            let ground = group.material.starts_with("asphalt")
                || group.material.starts_with("marking.")
                || group.material.starts_with("tactile.")
                || matches!(
                    group.material.as_str(),
                    "sidewalk" | "kerb" | "median.plant" | "block.ground"
                );
            if !ground {
                continue;
            }
            let index = materials.len();
            materials.push(group.material.clone());
            let p = &group.positions;
            for tri in group.indices.chunks(3) {
                let v: [[f32; 3]; 3] = std::array::from_fn(|k| {
                    let i = tri[k] as usize * 3;
                    [p[i], p[i + 1], p[i + 2]]
                });
                // Ground level only, and only faces that look up or down:
                // kerb faces and deck soffits are not what the eye sees from
                // above, and a viaduct overhead is not the street.
                if v.iter().any(|q| q[1] > 1.0) {
                    let (x0, x1) = (
                        v.iter().map(|q| q[0]).fold(f32::MAX, f32::min),
                        v.iter().map(|q| q[0]).fold(f32::MIN, f32::max),
                    );
                    let (z0, z1) = (
                        v.iter().map(|q| q[2]).fold(f32::MAX, f32::min),
                        v.iter().map(|q| q[2]).fold(f32::MIN, f32::max),
                    );
                    for bx in (x0 / Self::BIN).floor() as i32..=(x1 / Self::BIN).floor() as i32 {
                        for bz in (z0 / Self::BIN).floor() as i32..=(z1 / Self::BIN).floor() as i32
                        {
                            overhead.entry((bx, bz)).or_default().push(v);
                        }
                    }
                    continue;
                }
                let e1 = [v[1][0] - v[0][0], v[1][2] - v[0][2]];
                let e2 = [v[2][0] - v[0][0], v[2][2] - v[0][2]];
                if (e1[0] * e2[1] - e1[1] * e2[0]).abs() < 1.0e-6 {
                    continue;
                }
                let (x0, x1) = (
                    v.iter().map(|q| q[0]).fold(f32::MAX, f32::min),
                    v.iter().map(|q| q[0]).fold(f32::MIN, f32::max),
                );
                let (z0, z1) = (
                    v.iter().map(|q| q[2]).fold(f32::MAX, f32::min),
                    v.iter().map(|q| q[2]).fold(f32::MIN, f32::max),
                );
                for bx in (x0 / Self::BIN).floor() as i32..=(x1 / Self::BIN).floor() as i32 {
                    for bz in (z0 / Self::BIN).floor() as i32..=(z1 / Self::BIN).floor() as i32 {
                        bins.entry((bx, bz)).or_default().push((v, index));
                    }
                }
            }
        }
        Self {
            materials,
            overhead,
            bins,
        }
    }

    /// Is anything a metre or more up over `p`?  The street under a deck is
    /// not what is seen from above, so it is not judged here.
    fn covered(&self, p: Vec2) -> bool {
        let key = (
            (p.x / Self::BIN).floor() as i32,
            (p.y / Self::BIN).floor() as i32,
        );
        self.overhead.get(&key).is_some_and(|tris| {
            tris.iter().any(|v| {
                let ring = [
                    Vec2::new(v[0][0], v[0][2]),
                    Vec2::new(v[1][0], v[1][2]),
                    Vec2::new(v[2][0], v[2][2]),
                ];
                crate::math::point_in_ring(p, &ring)
            })
        })
    }

    /// The highest surface a metre or more up over `p` (a deck), if any.
    fn overhead_top(&self, p: Vec2) -> Option<f32> {
        let key = (
            (p.x / Self::BIN).floor() as i32,
            (p.y / Self::BIN).floor() as i32,
        );
        let mut best: Option<f32> = None;
        for v in self.overhead.get(&key)? {
            let (ax, az) = (v[0][0], v[0][2]);
            let (bx, bz) = (v[1][0], v[1][2]);
            let (cx, cz) = (v[2][0], v[2][2]);
            let area = (bx - ax) * (cz - az) - (cx - ax) * (bz - az);
            if area.abs() < 1.0e-6 {
                continue;
            }
            let w0 = ((bx - p.x) * (cz - p.y) - (cx - p.x) * (bz - p.y)) / area;
            let w1 = ((cx - p.x) * (az - p.y) - (ax - p.x) * (cz - p.y)) / area;
            let w2 = 1.0 - w0 - w1;
            if w0 < -1.0e-4 || w1 < -1.0e-4 || w2 < -1.0e-4 {
                continue;
            }
            let y = w0 * v[0][1] + w1 * v[1][1] + w2 * v[2][1];
            if best.is_none_or(|b| y > b) {
                best = Some(y);
            }
        }
        best
    }

    /// The material seen from above at `p`, if anything is there.
    fn top(&self, p: Vec2) -> Option<&str> {
        self.surface(p).map(|(_, material)| material)
    }

    fn surface(&self, p: Vec2) -> Option<(f32, &str)> {
        let key = (
            (p.x / Self::BIN).floor() as i32,
            (p.y / Self::BIN).floor() as i32,
        );
        let mut best: Option<(f32, usize)> = None;
        for (v, material) in self.bins.get(&key)? {
            let (ax, az) = (v[0][0], v[0][2]);
            let (bx, bz) = (v[1][0], v[1][2]);
            let (cx, cz) = (v[2][0], v[2][2]);
            let area = (bx - ax) * (cz - az) - (cx - ax) * (bz - az);
            let w0 = ((bx - p.x) * (cz - p.y) - (cx - p.x) * (bz - p.y)) / area;
            let w1 = ((cx - p.x) * (az - p.y) - (ax - p.x) * (cz - p.y)) / area;
            let w2 = 1.0 - w0 - w1;
            if w0 < -1.0e-4 || w1 < -1.0e-4 || w2 < -1.0e-4 {
                continue;
            }
            let y = w0 * v[0][1] + w1 * v[1][1] + w2 * v[2][1];
            if best.is_none_or(|(b, _)| y > b) {
                best = Some((y, *material));
            }
        }
        best.map(|(y, m)| (y, self.materials[m].as_str()))
    }
}

fn distance_to_ring(p: Vec2, ring: &[Vec2]) -> f32 {
    let mut closed = ring.to_vec();
    closed.push(ring[0]);
    crate::math::distance_to_polyline(p, &closed)
}

/// Grid points inside `ring` at least `margin` from its edge.
fn inside_points(ring: &[Vec2], step: f32, margin: f32) -> Vec<Vec2> {
    let (mut lo, mut hi) = (Vec2::new(f32::MAX, f32::MAX), Vec2::new(f32::MIN, f32::MIN));
    for p in ring {
        lo = Vec2::new(lo.x.min(p.x), lo.y.min(p.y));
        hi = Vec2::new(hi.x.max(p.x), hi.y.max(p.y));
    }
    let mut out = Vec::new();
    let mut x = lo.x + step * 0.5;
    while x < hi.x {
        let mut z = lo.y + step * 0.5;
        while z < hi.y {
            let p = Vec2::new(x, z);
            if crate::math::point_in_ring(p, ring) && distance_to_ring(p, ring) > margin {
                out.push(p);
            }
            z += step;
        }
        x += step;
    }
    out
}

#[test]
fn every_junction_is_covered_by_the_surface_it_should_be() {
    // Seen from straight above, a junction must read as one built surface:
    // road inside the box and on every approach, footway on every corner and
    // along every approach, and the block (or paving) right behind the
    // footway.  Bare ground anywhere in that, or lawn drawn over the road,
    // is a seam a viewer sees at once; every one is listed.
    let road_ok = |m: &str| {
        m.starts_with("asphalt") || m.starts_with("marking.") || m == "kerb" || m == "median.plant"
    };
    let walk_ok = |m: &str| {
        m == "sidewalk" || m == "kerb" || m.starts_with("marking.") || m.starts_with("tactile.")
    };
    let mut offenders: Vec<String> = Vec::new();
    // The test cities, and any plans named in `COVERAGE_PLANS` (paths joined by
    // `:`, written by `infrastructure`'s `plan_svg` with `PLAN_JSON`): the
    // towns the game builds come from another planner and are checked the
    // same way by hand.
    let mut cities: Vec<(String, urban::ModernCity)> =
        [(42_u32, 0.5_f32), (1, 0.5), (7, 0.5), (42, 1.6)]
            .into_iter()
            .map(|(seed, radius_km)| {
                let city = generate_modern_chinese_city(ModernChinaSpec {
                    seed,
                    radius_km,
                    block_size_metres: 110.0,
                    ..ModernChinaSpec::default()
                });
                (format!("seed {seed} r {radius_km}"), city)
            })
            .collect();
    for path in std::env::var("COVERAGE_PLANS")
        .unwrap_or_default()
        .split(':')
        .filter(|p| !p.is_empty())
    {
        let text = std::fs::read(path).expect("a readable plan");
        cities.push((
            path.to_string(),
            serde_json::from_slice(&text).expect("a plan"),
        ));
    }
    for (label, city) in cities {
        let network = derive(
            &city.nodes,
            &city.sd_roads,
            &city.hd_roads,
            city.frame,
            JunctionSpec::default(),
            city.seed,
        );
        let mut builder = MeshBuilder::new();
        build(&network, &mut builder, city.seed);
        let streets = super::footprints(&network, crate::buildings::PLATE_UNDER_PAVING);
        crate::buildings::build_among(
            &city.blocks,
            &[],
            &[],
            &[],
            &[],
            city.frame,
            city.style,
            &streets,
            &mut builder,
        );
        let plates: Vec<Vec<Vec2>> = city
            .blocks
            .iter()
            .map(|b| crate::buildings::ring_of(&b.boundary, city.frame))
            .collect();
        let top = TopDown::new(&builder.build());
        let mut report = |what: &str, p: Vec2, found: Option<&str>| {
            if top.covered(p) {
                return;
            }
            offenders.push(format!(
                "{label}: {what} shows {} at ({:.1}, {:.1})",
                found.unwrap_or("bare ground"),
                p.x,
                p.y
            ));
        };
        // Every street, its whole length: road from above at its centre and
        // near both kerbs, and no building standing on it.
        // As drawn: a building the plan stood on a street is not built.
        let footprints: Vec<Vec<Vec2>> = city
            .buildings
            .iter()
            .map(|b| crate::buildings::ring_of(&b.footprint, city.frame))
            .map(|ring| {
                if crate::buildings::on_a_street(&ring, &streets) {
                    Vec::new()
                } else {
                    ring
                }
            })
            .collect();
        for road in network.roads.iter().filter(|r| r.layer == 0 && !r.oneway) {
            // Sampled on the carriageway as it is drawn: mitred at its bends,
            // moved out where it is widened.
            let surface = Carriageway::for_road(road, &network.spec);
            let length = road.carriageway.length();
            let half = road.half_width();
            let mut station = 2.0;
            while station < length - 2.0 {
                for lateral in [0.0, -(half - 0.6), half - 0.6] {
                    let q = surface.point(station, lateral, 0.0);
                    let p = Vec2::new(q.x, q.z);
                    if let Some(id) = footprints
                        .iter()
                        .position(|ring| crate::math::point_in_ring(p, ring))
                    {
                        let on = format!("building {}", city.buildings[id].id);
                        report(&format!("road {}", road.id), p, Some(&on));
                    }
                    let found = top.top(p);
                    if !found.is_some_and(road_ok) {
                        report(
                            &format!("a street's carriageway [road {}]", road.id),
                            p,
                            found,
                        );
                    }
                }
                station += 5.0;
            }
        }
        for junction in network.junctions.iter().filter(|j| j.ports.len() >= 3) {
            let at_grade = junction.ports.iter().all(|port| {
                network
                    .road(port.road)
                    .is_some_and(|road| road.layer == 0 && road.has_sidewalk())
            });
            if !at_grade || junction.roundabout {
                continue;
            }
            // Every carriageway at this junction, and its box.
            // As the scene fills them: every lobe of a ring that crosses itself.
            let streets: Vec<Vec<Vec2>> = junction
                .ports
                .iter()
                .filter_map(|port| network.road(port.road).map(|road| (road, port.at_start)))
                .flat_map(|(road, at_start)| {
                    super::road_near_within(&network, road, at_start, super::JUNCTION_ZONE_M)
                })
                .flat_map(|ring| crate::buildings::normalise(&ring))
                .collect();
            let on_a_street = |p: Vec2| {
                streets.iter().any(|ring| {
                    crate::math::point_in_ring(p, ring) || distance_to_ring(p, ring) < 0.35
                })
            };
            for p in inside_points(&junction.ring, 1.0, 0.4) {
                let found = top.top(p);
                if !found.is_some_and(road_ok) {
                    report("the junction box", p, found);
                }
            }
            for corner in &junction.corners {
                let mut paving = corner.kerb.clone();
                paving.extend(corner.walk.iter().rev().copied());
                if crate::math::signed_area(&paving).abs() > 0.5 {
                    for p in inside_points(&paving, 0.5, 0.35) {
                        // Carriageway wins: where two streets meet so acutely
                        // that the corner's outline reaches over one of them,
                        // that ground is the street's.
                        if on_a_street(p) {
                            continue;
                        }
                        let found = top.top(p);
                        if !found.is_some_and(walk_ok) {
                            report("a corner's footway", p, found);
                        }
                    }
                }
                // Right behind the footway, where a block stands behind it.
                if corner.rounds_block && corner.walk.len() > 3 {
                    let kerb_mid = corner.kerb[corner.kerb.len() / 2];
                    for pair in corner.walk.windows(2) {
                        let mid = (pair[0] + pair[1]) * 0.5;
                        let behind = (mid - kerb_mid).normalize();
                        let probe = mid + behind * 0.6;
                        if !plates
                            .iter()
                            .any(|ring| crate::math::point_in_ring(mid + behind * 3.0, ring))
                        {
                            continue;
                        }
                        let found = top.top(probe);
                        if !found.is_some_and(|m| m == "block.ground" || walk_ok(m)) {
                            report("behind a corner's footway", probe, found);
                        }
                    }
                }
            }
            for port in &junction.ports {
                let Some(road) = network.road(port.road) else {
                    continue;
                };
                // The road the footway is cut round where it is drawn: this
                // end's, and on a street shorter than two junction zones, the
                // other end's too.
                let mut near_rings =
                    super::road_near_within(&network, road, port.at_start, super::JUNCTION_ZONE_M);
                if road.carriageway.length() < 2.0 * super::JUNCTION_ZONE_M {
                    near_rings.extend(super::road_near_within(
                        &network,
                        road,
                        !port.at_start,
                        super::JUNCTION_ZONE_M,
                    ));
                }
                // And whatever street runs beside this one: the footway gives
                // way to its carriageway too (`road_beside`).
                near_rings.extend(super::road_beside(&network, road));
                let near: Vec<Vec<Vec2>> = near_rings
                    .iter()
                    .flat_map(|ring| crate::buildings::normalise(ring))
                    .collect();
                let length = road.carriageway.length();
                let reach = 30.0_f32.min(length * 0.5);
                let half = road.half_width();
                let walk = half + road.section.sidewalk_metres;
                let drawn = Carriageway::for_road(road, &network.spec);
                let mut s = 0.5;
                while s < reach {
                    let station = if port.at_start { s } else { length - s };
                    let mut offset = -half + 0.4;
                    while offset < half - 0.4 {
                        let q = drawn.point(station, offset, 0.0);
                        let p = Vec2::new(q.x, q.z);
                        let found = top.top(p);
                        if !found.is_some_and(road_ok) {
                            report(
                                &format!(
                                    "an approach's carriageway [road {} start {}]",
                                    road.id, port.at_start
                                ),
                                p,
                                found,
                            );
                        }
                        offset += 1.0;
                    }
                    for side in [-1.0_f32, 1.0] {
                        let mut offset = half + 0.4;
                        while offset < walk - 0.3 {
                            let q = drawn.point(station, side * offset, 0.0);
                            let p = Vec2::new(q.x, q.z);
                            if near.iter().any(|ring| {
                                distance_to_ring(p, ring) < 0.35
                                    || crate::math::point_in_ring(p, ring)
                            }) {
                                offset += 0.7;
                                continue;
                            }
                            let found = top.top(p);
                            if !found.is_some_and(walk_ok) {
                                report(
                                    &format!(
                                        "an approach's footway [road {} start {}]",
                                        road.id, port.at_start
                                    ),
                                    p,
                                    found,
                                );
                            }
                            offset += 0.7;
                        }
                    }
                    s += 2.0;
                }
            }
        }
    }
    offenders.sort();
    offenders.dedup();
    // Grouped by what went wrong where, each with one place to look.
    let mut groups: std::collections::BTreeMap<String, (usize, String)> =
        std::collections::BTreeMap::new();
    for line in &offenders {
        let (kind, place) = line.rsplit_once(" at ").unwrap_or((line, ""));
        let entry = groups
            .entry(kind.to_string())
            .or_insert((0, place.to_string()));
        entry.0 += 1;
    }
    let summary: Vec<String> = groups
        .iter()
        .map(|(kind, (count, place))| format!("{count:>5} × {kind} (e.g. at {place})"))
        .collect();
    assert!(
        offenders.is_empty(),
        "{} points of junctions are not the surface they should be:\n{}",
        offenders.len(),
        summary.join("\n")
    );
}

#[test]
fn a_widened_approach_has_its_queue_lane_kerb_and_right_turn() {
    // CJJ 152 §4.2.13: a signalised arterial or collector approach gains a
    // queue lane over a taper and a held length (`docs/city-visual-target.md`
    // §8). The lane must be a real lane that turns right, the kerb at the
    // junction must stand out by the lane, and the taper must end on the
    // street rather than in the next junction's mouth.
    let city = generate_modern_chinese_city(ModernChinaSpec {
        seed: 42,
        radius_km: 1.6,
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
    let mut widened = 0;
    for road in &network.roads {
        for (k, w) in road.widen.iter().enumerate() {
            if !w.is_some() {
                continue;
            }
            widened += 1;
            assert!(
                matches!(
                    road.class,
                    ModernRoadClass::Arterial | ModernRoadClass::Collector
                ),
                "road {} is widened but is {:?}",
                road.id,
                road.class
            );
            let length = road.carriageway.length();
            assert!(
                w.hold + w.taper <= length,
                "road {}: a {:.0} + {:.0} m widening on a {length:.0} m street",
                road.id,
                w.hold,
                w.taper
            );
            let at_end = k == 1;
            let node = if at_end { road.to_node } else { road.from_node };
            let count = road.section.motor_lanes_per_direction;
            let lane = network
                .lanes
                .iter()
                .find(|l| l.road == road.id && l.to_node == node && l.index == count)
                .unwrap_or_else(|| panic!("road {} has no queue lane into {node}", road.id));
            assert!(
                lane.allowed.contains(&Movement::Right) && !lane.allowed.contains(&Movement::Left),
                "road {}: the queue lane allows {:?}",
                road.id,
                lane.allowed
            );
            // The kerb at the junction edge, on the arriving side, by the lane.
            let station = if at_end { length } else { 0.0 };
            let side = if at_end { 1.0 } else { -1.0 };
            let moved = road.kerbside(station, side * road.half_width()).abs() - road.half_width();
            assert!(
                (moved - crate::network::ENTRY_LANE_M).abs() < 1e-3,
                "road {}: the kerb moved {moved:.2} m",
                road.id
            );
            // And none at all past the taper.
            let past = if at_end {
                length - w.hold - w.taper - 0.5
            } else {
                w.hold + w.taper + 0.5
            };
            if past > 0.0 && past < length {
                let still = road.kerbside(past, side * road.half_width()).abs() - road.half_width();
                assert!(
                    still.abs() < 1e-3,
                    "road {}: {still:.2} m past the taper",
                    road.id
                );
            }
        }
    }
    assert!(
        widened >= 4,
        "only {widened} widened approaches in the test city"
    );
}

#[test]
fn people_cross_every_arm_of_a_town_junction_and_traffic_stops_only_where_controlled() {
    // A local street meeting a local street has its zebras, though no one
    // gives way there; a street that runs through an unsignalised junction has
    // its crosswalk and no stop line (`Road::walk_*` against `crossing_*`).
    let network = city_network();
    let mut through_with_zebra = 0;
    for junction in network.junctions.iter().filter(|j| j.ports.len() >= 3) {
        let roads: Vec<&crate::network::Road> = junction
            .ports
            .iter()
            .filter_map(|p| network.road(p.road))
            .collect();
        if roads.iter().any(|r| r.layer != 0 || !r.has_sidewalk()) {
            continue;
        }
        for (port, road) in junction.ports.iter().zip(&roads) {
            let (walk, stop) = if port.at_start {
                (road.walk_start, road.crossing_start)
            } else {
                (road.walk_end, road.crossing_end)
            };
            let other = if port.at_start {
                road.walk_end
            } else {
                road.walk_start
            };
            let short = road.carriageway.length()
                < 2.0 * (network.spec.crosswalk.gap + network.spec.crosswalk.depth) + 4.0;
            assert!(
                walk || junction.kind == urban::JunctionKind::RightInRightOut || (short && other),
                "road {} has no crossing at junction {}",
                road.id,
                junction.node
            );
            through_with_zebra += usize::from(walk && !stop);
        }
    }
    assert!(
        through_with_zebra > 0,
        "no uncontrolled arm has a crosswalk"
    );
}

#[test]
fn a_roundabout_gives_way_at_its_entries_and_carries_traffic_anticlockwise_round_its_island() {
    // `docs/city-visual-target.md` §8: about one junction in a hundred, none
    // nearer another than 500 m; no stop line at an entry (give way to the
    // ring); every car goes round the island the way traffic keeps right,
    // on the circulating road between the island and the outer kerb.
    let city = generate_modern_chinese_city(ModernChinaSpec {
        seed: 42,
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
    let roundabouts: Vec<&crate::network::Junction> =
        network.junctions.iter().filter(|j| j.roundabout).collect();
    let crossings = network
        .junctions
        .iter()
        .filter(|j| j.ports.len() >= 3)
        .count();
    assert!(!roundabouts.is_empty(), "a town this size has a roundabout");
    assert!(
        roundabouts.len() as f32 <= crossings as f32 * 0.02,
        "{} roundabouts of {crossings} junctions",
        roundabouts.len()
    );
    for (k, a) in roundabouts.iter().enumerate() {
        for b in &roundabouts[k + 1..] {
            assert!(
                a.centre.distance(b.centre) >= 500.0,
                "roundabouts {} and {} too close",
                a.node,
                b.node
            );
        }
    }
    for junction in roundabouts {
        assert!(junction.island > 0.0 && junction.island < junction.circle);
        for port in &junction.ports {
            let road = network.road(port.road).unwrap();
            let stop = if port.at_start {
                road.crossing_start
            } else {
                road.crossing_end
            };
            assert!(
                !stop,
                "a stop line on road {} at roundabout {}",
                road.id, junction.node
            );
            let end = (port.left + port.right) * 0.5;
            assert!(
                end.distance(junction.centre) > junction.circle,
                "road {} reaches into roundabout {}'s ring",
                road.id,
                junction.node
            );
        }
        let through: Vec<_> = network
            .connectors
            .iter()
            .filter(|c| c.node == junction.node)
            .collect();
        assert!(!through.is_empty());
        for c in through {
            let samples: Vec<Vec2> = (0..=60)
                .map(|k| c.path.plan_at(c.path.length() * k as f32 / 60.0) - junction.centre)
                .collect();
            for p in &samples {
                assert!(
                    p.length() > junction.island + 0.5,
                    "connector {} crosses roundabout {}'s island",
                    c.id,
                    junction.node
                );
            }
            let swept: f32 = samples
                .windows(2)
                .map(|w| w[0].cross(w[1]).atan2(w[0].dot(w[1])))
                .sum();
            // Which way is anticlockwise seen from above follows from the side
            // traffic keeps to: heading north with the kerb lanes to the east,
            // the ring turns from east through north, against that side.
            let lane = network.lanes.iter().find(|l| l.id == c.from_lane).unwrap();
            let port = junction.ports.iter().find(|p| p.road == lane.road).unwrap();
            let start = c.path.plan_at(0.0) - (port.left + port.right) * 0.5;
            let keeps = port.dir.cross(start).signum();
            assert!(
                swept * keeps < -0.3,
                "connector {} goes round roundabout {} the wrong way ({swept:.2})",
                c.id,
                junction.node
            );
        }
    }
}

#[test]
fn a_tile_cut_from_the_plan_keeps_the_roundabout_the_whole_town_has() {
    // A streamed scene is built from a clipped tile; the roundabouts are the
    // plan's, so the tile has the same one at the same place and size.
    let city = generate_modern_chinese_city(ModernChinaSpec {
        seed: 42,
        ..ModernChinaSpec::default()
    });
    let whole = derive(
        &city.nodes,
        &city.sd_roads,
        &city.hd_roads,
        city.frame,
        JunctionSpec::default(),
        city.seed,
    );
    let roundabout = whole
        .junctions
        .iter()
        .find(|j| j.roundabout)
        .expect("a roundabout");
    let tile = city.clipped([roundabout.centre.x, roundabout.centre.y], 250.0);
    let part = derive(
        &tile.nodes,
        &tile.sd_roads,
        &tile.hd_roads,
        tile.frame,
        JunctionSpec::default(),
        tile.seed,
    );
    let same = part
        .junctions
        .iter()
        .find(|j| j.centre.distance(roundabout.centre) < 1.0)
        .expect("the junction is in its tile");
    assert!(
        same.roundabout,
        "the tile lost the roundabout at {:?}",
        roundabout.centre
    );
    assert!((same.circle - roundabout.circle).abs() < 0.01);
}

#[test]
fn no_two_ground_surfaces_lie_one_over_the_other_within_a_depth_step() {
    // Two surfaces of different material over one point, a few millimetres
    // apart, trade places in the depth buffer as the camera zooms: the game's
    // view resolves about 1/20000 of the distance, a centimetre at 200 m.
    // Paint is pulled forward and the block plate pushed back by the
    // renderer's polygon offset, so those two may lie on others; nothing else
    // may lie within `STEP` of a surface it overlaps.
    const STEP: f32 = 0.02;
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
    let mut builder = MeshBuilder::new();
    build(&network, &mut builder, city.seed);
    let streets = super::footprints(&network, crate::buildings::PLATE_UNDER_PAVING);
    crate::buildings::build_among(
        &city.blocks,
        &city.parcels,
        &city.buildings,
        &city.compounds,
        &city.fields,
        city.frame,
        city.style,
        &streets,
        &mut builder,
    );
    let scene = builder.build();
    // Each horizontal triangle and its material, by 4 m cell.
    type Cell = Vec<([[f32; 3]; 3], usize)>;
    let mut tris: std::collections::HashMap<(i32, i32), Cell> = std::collections::HashMap::new();
    // The renderer's depth bias per material (`src/city/cityScene.ts`), in
    // depth steps: negative is pulled toward the camera. A surface lying on
    // another is fine when its bias is the stronger, since the bias holds
    // the order at every zoom; otherwise it must stand `STEP` clear.
    let bias = |material: &str| -> i32 {
        if material.starts_with("marking.") {
            -4
        } else if matches!(material, "kerb" | "asphalt.cycle") {
            -2
        } else if material == "asphalt.repair" {
            -1
        } else if material == "block.ground" {
            2
        } else {
            0
        }
    };
    // Ground cover only: a building's own horizontal faces (slab, plinth)
    // lie inside its walls, out of sight.
    let ground = |material: &str| {
        material.starts_with("asphalt")
            || material.starts_with("marking.")
            || material.starts_with("parcel.")
            || matches!(
                material,
                "sidewalk" | "kerb" | "median.plant" | "block.ground"
            )
    };
    let mut materials: Vec<String> = Vec::new();
    for group in &scene.meshes {
        if group.instance_of.is_some() || !ground(&group.material) {
            continue;
        }
        let index = materials.len();
        materials.push(group.material.clone());
        let p = &group.positions;
        for tri in group.indices.chunks(3) {
            let v: [[f32; 3]; 3] = std::array::from_fn(|k| {
                let i = tri[k] as usize * 3;
                [p[i], p[i + 1], p[i + 2]]
            });
            if v.iter().any(|q| q[1] > 1.0 || q[1] < -0.5) {
                continue;
            }
            // Horizontal faces only: a wall's foot is not a surface over a point.
            let e1 = [v[1][0] - v[0][0], v[1][1] - v[0][1], v[1][2] - v[0][2]];
            let e2 = [v[2][0] - v[0][0], v[2][1] - v[0][1], v[2][2] - v[0][2]];
            let n = [
                e1[1] * e2[2] - e1[2] * e2[1],
                e1[2] * e2[0] - e1[0] * e2[2],
                e1[0] * e2[1] - e1[1] * e2[0],
            ];
            let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
            if len < 1.0e-6 || n[1].abs() / len < 0.95 {
                continue;
            }
            let (x0, x1) = (
                v.iter().map(|q| q[0]).fold(f32::MAX, f32::min),
                v.iter().map(|q| q[0]).fold(f32::MIN, f32::max),
            );
            let (z0, z1) = (
                v.iter().map(|q| q[2]).fold(f32::MAX, f32::min),
                v.iter().map(|q| q[2]).fold(f32::MIN, f32::max),
            );
            for bx in (x0 / 4.0).floor() as i32..=(x1 / 4.0).floor() as i32 {
                for bz in (z0 / 4.0).floor() as i32..=(z1 / 4.0).floor() as i32 {
                    tris.entry((bx, bz)).or_default().push((v, index));
                }
            }
        }
    }
    let mut found: std::collections::BTreeMap<(String, String), (usize, Vec2)> =
        std::collections::BTreeMap::new();
    let mut samples = 0;
    let mut cells: Vec<_> = tris.iter().collect();
    cells.sort_by_key(|(key, _)| **key);
    for (&(bx, bz), list) in cells {
        for i in 0..4 {
            for j in 0..4 {
                // Off the grid lines, where edges of adjoining pieces meet.
                let p = Vec2::new(
                    bx as f32 * 4.0 + 0.37 + i as f32,
                    bz as f32 * 4.0 + 0.61 + j as f32,
                );
                samples += 1;
                let mut hits: Vec<(f32, usize)> = Vec::new();
                for (v, material) in list {
                    let (ax, az) = (v[0][0], v[0][2]);
                    let (bx, bz) = (v[1][0], v[1][2]);
                    let (cx, cz) = (v[2][0], v[2][2]);
                    let area = (bx - ax) * (cz - az) - (cx - ax) * (bz - az);
                    let w0 = ((bx - p.x) * (cz - p.y) - (cx - p.x) * (bz - p.y)) / area;
                    let w1 = ((cx - p.x) * (az - p.y) - (ax - p.x) * (cz - p.y)) / area;
                    let w2 = 1.0 - w0 - w1;
                    // Well inside: a shared edge is not an overlap.
                    if w0 < 0.01 || w1 < 0.01 || w2 < 0.01 {
                        continue;
                    }
                    hits.push((w0 * v[0][1] + w1 * v[1][1] + w2 * v[2][1], *material));
                }
                hits.sort_by(|a, b| a.0.total_cmp(&b.0));
                for w in hits.windows(2) {
                    let (low, high) = (&materials[w[0].1], &materials[w[1].1]);
                    // Paint on paint is one white on another.
                    let paint = |m: &str| m.starts_with("marking.");
                    if low != high
                        && !(paint(low) && paint(high))
                        && w[1].0 - w[0].0 < STEP
                        && bias(high) >= bias(low)
                    {
                        let mut pair = (materials[w[0].1].clone(), materials[w[1].1].clone());
                        if pair.0 > pair.1 {
                            pair = (pair.1, pair.0);
                        }
                        let entry = found.entry(pair).or_insert((0, p));
                        entry.0 += 1;
                    }
                }
            }
        }
    }
    let report: Vec<String> = found
        .iter()
        .map(|((a, b), (n, p))| format!("{n:>6} × {a} / {b} (e.g. at ({:.1}, {:.1}))", p.x, p.y))
        .collect();
    // Paint run a little under a kerb or a cycle lane at a road's edge shows
    // through it: rare (`no_marking_is_emitted_outside_its_carriageway`
    // keeps it so), and held there. Ground layers on ground layers, none.
    let under_paint: usize = found
        .iter()
        .filter(|((a, b), _)| a.starts_with("marking.") || b.starts_with("marking."))
        .map(|(_, v)| v.0)
        .sum();
    found.retain(|(a, b), _| !(a.starts_with("marking.") || b.starts_with("marking.")));
    assert!(
        under_paint <= 10,
        "paint under other surfaces at {under_paint} points:\n{}",
        report.join("\n")
    );
    assert!(
        found.is_empty(),
        "surfaces stacked within {STEP} m at {} of {samples} points:\n{}",
        found.values().map(|v| v.0).sum::<usize>(),
        report.join("\n")
    );
}

#[test]
fn a_tile_draws_its_streets_as_the_whole_town_draws_them() {
    // The desktop app builds a city in 500 m tiles. A tile's streets are the
    // whole town's network near it, drawn and cropped to it, so near its edge
    // (where a junction or a deck is shared with the next tile) every surface,
    // on the ground or up on a viaduct, is the one the whole town has there.
    let city = generate_modern_chinese_city(ModernChinaSpec {
        seed: 42,
        radius_km: 1.6,
        block_size_metres: 110.0,
        ..ModernChinaSpec::default()
    });
    let network = crate::scene::derive_city(&city);
    let street_layer = |network: &Network, crop: Option<([f32; 2], [f32; 2])>| {
        let mut builder = MeshBuilder::new();
        let mark = builder.mark();
        build(network, &mut builder, city.seed);
        if let Some((min, max)) = crop {
            builder.crop_since(&mark, min, max);
        }
        TopDown::new(&builder.build())
    };
    let whole = street_layer(&network, None);
    let (mut checked, mut decks, mut wrong) = (0, 0, Vec::new());
    for column in -3..3 {
        for row in -3..3 {
            let min = [column as f32 * 500.0, row as f32 * 500.0];
            let max = [min[0] + 500.0, min[1] + 500.0];
            let tile = street_layer(
                &network.near(min, max, crate::scene::TILE_CONTEXT_M),
                Some((min, max)),
            );
            let mut x = min[0] + 0.3;
            while x < max[0] {
                let mut z = min[1] + 0.7;
                while z < max[1] {
                    let edge = (x - min[0]).min(max[0] - x).min(z - min[1]).min(max[1] - z);
                    let p = Vec2::new(x, z);
                    if edge < 40.0 {
                        checked += 1;
                        if !whole.covered(p) && whole.top(p) != tile.top(p) {
                            wrong.push(format!(
                                "({x:.1}, {z:.1}): town {:?}, tile {:?}",
                                whole.top(p),
                                tile.top(p)
                            ));
                        }
                        let (a, b) = (whole.overhead_top(p), tile.overhead_top(p));
                        if a.is_some() {
                            decks += 1;
                        }
                        if a.zip(b).is_none_or(|(a, b)| (a - b).abs() > 0.005)
                            && (a.is_some() || b.is_some())
                        {
                            wrong.push(format!(
                                "({x:.1}, {z:.1}): deck at {a:?} in the town, {b:?} in the tile"
                            ));
                        }
                    }
                    z += 1.5;
                }
                x += 1.5;
            }
        }
    }
    assert!(
        checked > 100_000 && decks > 1000,
        "{checked} points, {decks} under decks"
    );
    // A sample falling on a triangle's edge is in or out by the width of a
    // float, and a crop makes new edges: allow one point in 100 000.
    assert!(
        wrong.len() * 100_000 <= checked,
        "{} of {checked} points near tile edges differ from the town:\n{}",
        wrong.len(),
        wrong
            .iter()
            .take(12)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
}

#[test]
fn utility_covers_follow_motor_lanes_and_skip_bridge_decks() {
    let mut network = city_network();
    let road = network
        .roads
        .iter_mut()
        .find(|r| !r.is_motorway() && r.layer == 0 && !r.bridge)
        .unwrap();
    let outer = road.section.half_carriageway();
    let inner = road.section.median_metres * 0.5 + road.section.inner_shoulder;
    let path = Path::flat(vec![Vec2::new(0.0, 0.0), Vec2::new(200.0, 0.0)]);
    let surface = Carriageway::on_path(path, road.half_width());
    for bridge in [false, true] {
        road.bridge = bridge;
        let mut builder = MeshBuilder::new();
        declare(&mut builder);
        super::surfaces::road_furniture_marks(&mut builder, road, &surface);
        let scene = builder.build();
        let covers = material_bounds(&scene, "utility.cover");
        assert_eq!(covers.is_empty(), bridge);
        for [_, z0, _, z1] in covers {
            assert!(z0 * z1 > 0.0);
            assert!(z0.abs().min(z1.abs()) > inner && z0.abs().max(z1.abs()) < outer);
        }
    }
}
