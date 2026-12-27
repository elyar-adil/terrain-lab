use super::*;

#[test]
fn sensor_size_respects_minimum_resolution_and_explicit_scales() {
    assert_eq!(sensor_size(1280, 720, 0.), [2560, 1440]);
    assert_eq!(sensor_size(1920, 1080, 0.), [2560, 1440]);
    assert_eq!(sensor_size(3840, 2160, 0.), [3840, 2160]);
    assert_eq!(sensor_size(1280, 720, 1.), [1280, 720]);
    assert_eq!(sensor_size(1280, 720, 1.5), [1920, 1080]);
    assert_eq!(sensor_size(1919, 1079, 2.), [3838, 2158]);
}

#[test]
fn pane_intervals_and_metric_headers_are_disjoint() {
    use city_scene::facades::cn_grammar::{OfficeSkin, office_elevation};
    let scene = NativeScene {
        elevations: [OfficeSkin::Curtain, OfficeSkin::Grid, OfficeSkin::Ribbon]
            .into_iter()
            .map(|skin| office_elevation(39, skin, [0.33, 0.41, 0.42]))
            .collect(),
        ..Default::default()
    };
    let data = openings(&scene);
    assert_eq!(data.len(), scene.elevations.len() * ROW_WIDTH);
    for (e, row) in scene.elevations.iter().zip(data.chunks_exact(ROW_WIDTH)) {
        let (panes, header) = row.split_at(1024);
        assert_eq!(header[0][..3], [e.width, e.storey_m, e.weather]);
        assert_eq!(header[1][..3], e.frame);
        assert_eq!(header[2][..3], e.tint);
        assert_eq!(header[3][..3], e.trim);
        assert!(panes.iter().any(|p| p[1] > p[0] && p[3] > p[2]));
    }
}

#[test]
#[cfg(any(windows, target_os = "linux"))]
#[ignore = "needs desktop GL and a generated district with traffic"]
fn street_flythrough() {
    let dir = PathBuf::from(std::env::var("DISTRICT").unwrap());
    let path = dir.join("city.json");
    let city: ModernCity = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    let mut v: View = serde_json::from_slice(&fs::read(dir.join("view.json")).unwrap()).unwrap();
    let [x, _, z] = v.target;
    if std::env::var_os("USE_VIEW").is_none() {
        assert!(camera::locate(&city, &mut v, [x, z], 0));
    }
    let network = city_scene::scene::derive_city(&city);
    let scene = Arc::new(district(&city, &network, &path, &v).unwrap().0);
    if std::env::var_os("USE_VIEW").is_none() {
        camera::space_walker(&mut v, &scene.geometry);
    }
    let (w, h) = (960, 600);
    v.width = w;
    v.height = h;
    assert!(
        scene
            .geometry
            .instances
            .iter()
            .any(|g| g.key.starts_with("car/body") && !g.instances.is_empty())
    );
    let (first, last, metrics) = capture::flythrough(&scene, &mut v, 6).unwrap();
    eprintln!("{metrics}");
    first.save(dir.join("live-0.png")).unwrap();
    last.unwrap().save(dir.join("live-6.png")).unwrap();
    assert!(metrics["lumaStdDev"].as_f64().unwrap() > 2., "flat frame");
    assert!(
        metrics["changedFraction"].as_f64().unwrap() > 0.01,
        "stale frame"
    );
    assert!(metrics["fps"].as_f64().unwrap() > 0.);
    assert!(metrics["p95Ms"].as_f64().unwrap() >= metrics["p50Ms"].as_f64().unwrap());
    fs::write(dir.join("street.json"), serde_json::to_vec(&v).unwrap()).unwrap();
    raster::frame(&scene.geometry, &scene.elevations, &v, true)
        .save(dir.join("cpu.png"))
        .unwrap();
}

/// Texture and silhouette review at a fixed distance from an actual instance.
/// Keep the district fixed while moving the inspection camera.
#[test]
#[ignore = "needs a generated district"]
fn street_details() {
    let dir = PathBuf::from(std::env::var("DISTRICT").unwrap());
    let path = dir.join("city.json");
    let city: ModernCity = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    let mut v: View = serde_json::from_slice(&fs::read(dir.join("view.json")).unwrap()).unwrap();
    let net = city_scene::scene::derive_city(&city);
    let scene = district(&city, &net, &path, &v).unwrap().0;
    let anchor = raster::vec(v.target);
    v.width = 800;
    v.height = 500;
    for (prefix, name, offset, height, fov) in
        [("furniture/lantern", "lantern", [0.45, 2.8, 2.15], 3.15, 31.)]
    {
        let i = scene
            .geometry
            .instances
            .iter()
            .filter(|g| g.key.starts_with(prefix))
            .flat_map(|g| &g.instances)
            .min_by(|a, b| {
                let distance = |o: &Instance| (o.x - anchor.x).hypot(o.z - anchor.z);
                distance(a).total_cmp(&distance(b))
            })
            .unwrap();
        let (s, c) = i.rotation_y.sin_cos();
        let [x, y, z] = offset;
        v.eye = [i.x + x * c + z * s, i.y + y, i.z + z * c - x * s];
        v.target = [i.x, i.y + height, i.z];
        v.fov = fov;
        v.sun = [0.86 * c + 0.55 * s, 0.68, 0.55 * c - 0.86 * s];
        v.exposure = 0.15;
        eprintln!("{name} {}", serde_json::to_string(&v).unwrap());
        let img = if std::env::var_os("FULL").is_some() {
            raster::render(&scene.geometry, &scene.elevations, &v)
        } else {
            raster::frame(&scene.geometry, &scene.elevations, &v, true)
        };
        img.save(dir.join(format!("{name}.png"))).unwrap();
    }
}
