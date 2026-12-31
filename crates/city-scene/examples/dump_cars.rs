//! Writes the car prototypes as one JSON file for the standalone viewer
//! (`scripts/car-viewer`): every part of every design, positions, normals and
//! indices, so a car can be judged alone and close without building a city.
//!   cargo run --release -p city-scene --example dump_cars -- cars.json [fleet-seed]
use std::fmt::Write as _;

fn main() {
    let mut args = std::env::args().skip(1);
    let path = args.next().unwrap_or_else(|| "cars.json".to_owned());
    let fleet: u64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(1);
    let measured_path = std::env::var_os("TERRAIN_MEASURED_REFERENCE");
    let measured = measured_path.is_some();
    let started = std::time::Instant::now();
    let mut builder = city_scene::MeshBuilder::new();
    if let Some(path) = measured_path {
        use city_scene::car::measured_reference::*;
        #[derive(serde::Deserialize)]
        struct Reference {
            envelope: Envelope,
            profile: Option<VisibleProfile>,
        }
        let config: Reference =
            serde_json::from_slice(&std::fs::read(path).expect("read private measured profile"))
                .expect("parse private measured profile");
        let profile = config
            .profile
            .unwrap_or_else(|| initial_visible_profile(config.envelope));
        build_preview(&mut builder, config.envelope, &profile);
    } else {
        city_scene::car::build_prototypes(&mut builder, fleet);
    }
    let variants = if measured {
        1
    } else {
        city_scene::car::CAR_VARIANTS
    };
    let elapsed = started.elapsed();
    let scene = builder.build();
    let mut out = String::from("{\"variants\":");
    write!(out, "{},\"tints\":[", variants).unwrap();
    for variant in 0..variants {
        if variant > 0 {
            out.push(',');
        }
        out.push('{');
        for (index, (part, tint)) in city_scene::car::part_tints(fleet, variant)
            .iter()
            .enumerate()
        {
            if index > 0 {
                out.push(',');
            }
            write!(out, "\"{part}\":[{},{},{}]", tint[0], tint[1], tint[2]).unwrap();
        }
        out.push('}');
    }
    out.push_str("],\"meshes\":{");
    let mut total = 0;
    let mut bytes = 0;
    let mut first = true;
    for mesh in &scene.meshes {
        if !mesh.material.starts_with("car/") || (measured && mesh.material == "car/plate") {
            continue;
        }
        if !first {
            out.push(',');
        }
        first = false;
        let join = |values: &mut dyn Iterator<Item = String>| values.collect::<Vec<_>>().join(",");
        write!(
            out,
            "\"{}\":{{\"p\":[{}],\"n\":[{}],\"i\":[{}],\"uv\":[{}]}}",
            mesh.material,
            join(&mut mesh.positions.iter().map(|v| format!("{v:.5}"))),
            join(&mut mesh.normals.iter().map(|v| format!("{v:.4}"))),
            join(&mut mesh.indices.iter().map(|v| v.to_string())),
            join(&mut mesh.uvs.iter().flatten().map(|v| format!("{v:.4}"))),
        )
        .unwrap();
        bytes += mesh.positions.len() * 8 + mesh.indices.len() * 4;
        if !mesh.material.contains("far.") {
            total += mesh.indices.len() / 3;
        }
        eprintln!(
            "{:28} {:7} triangles",
            mesh.material,
            mesh.indices.len() / 3
        );
    }
    out.push_str("}}");
    eprintln!(
        "near models: {} triangles in all, {} per design; {:.1} MB of buffers; built in {elapsed:.0?}",
        total,
        total / variants,
        bytes as f32 / 1.0e6
    );
    std::fs::write(&path, out).expect("write json");
}
