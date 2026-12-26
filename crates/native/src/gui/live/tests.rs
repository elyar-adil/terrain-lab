use super::*;
use khronos_egl as egl;

#[test]
#[ignore = "needs EGL and a generated district"]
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
    assert!(
        !scene
            .geometry
            .instances
            .iter()
            .any(|g| g.key.starts_with("car/"))
    );
    let (w, h) = (960, 600);
    unsafe {
        let egl = egl::DynamicInstance::<egl::EGL1_4>::load_required().unwrap();
        let d = egl.get_display(egl::DEFAULT_DISPLAY).unwrap();
        egl.initialize(d).unwrap();
        egl.bind_api(egl::OPENGL_API).unwrap();
        let config = egl
            .choose_first_config(
                d,
                &[
                    egl::SURFACE_TYPE,
                    egl::PBUFFER_BIT,
                    egl::RENDERABLE_TYPE,
                    egl::OPENGL_BIT,
                    egl::RED_SIZE,
                    8,
                    egl::GREEN_SIZE,
                    8,
                    egl::BLUE_SIZE,
                    8,
                    egl::NONE,
                ],
            )
            .unwrap()
            .unwrap();
        let surface = egl
            .create_pbuffer_surface(d, config, &[egl::WIDTH, w, egl::HEIGHT, h, egl::NONE])
            .unwrap();
        let ctx = egl.create_context(d, config, None, &[egl::NONE]).unwrap();
        egl.make_current(d, Some(surface), Some(surface), Some(ctx))
            .unwrap();
        let g = Gl::from_loader_function(|s| {
            egl.get_proc_address(s)
                .map_or(std::ptr::null(), |p| p as *const _)
        });
        eprintln!("{}", g.get_parameter_string(gl::RENDERER));
        let mut renderer = Renderer::new(&g).unwrap();
        let mut first = vec![];
        let mut elapsed = 0.;
        for i in 0..=6 {
            let start = std::time::Instant::now();
            renderer.paint(&g, &scene, v, [0, 0, w, h]).unwrap();
            g.finish();
            if i > 0 {
                elapsed += start.elapsed().as_secs_f32();
            }
            assert_eq!(g.get_error(), gl::NO_ERROR);
            if i == 0 || i == 6 {
                let mut img = image::RgbImage::new(w as u32, h as u32);
                g.read_pixels(
                    0,
                    0,
                    w,
                    h,
                    gl::RGB,
                    gl::UNSIGNED_BYTE,
                    gl::PixelPackData::Slice(Some(img.as_mut())),
                );
                image::imageops::flip_vertical_in_place(&mut img);
                assert!(img.as_raw().iter().any(|&x| x > 90));
                img.save(dir.join(format!("live-{i}.png"))).unwrap();
                if i == 0 {
                    first = img.into_raw()
                } else {
                    assert_ne!(&first, img.as_raw())
                }
            }
            camera::adjust(&mut v, egui::vec2(6., 0.), [0.3, 0., 0.]);
        }
        eprintln!("{} FPS", 6. / elapsed);
        renderer.destroy(&g);
        egl.make_current(d, None, None, None).unwrap();
        egl.destroy_context(d, ctx).unwrap();
        egl.destroy_surface(d, surface).unwrap();
        egl.terminate(d).unwrap();
    }
    v.width = w as u32;
    v.height = h as u32;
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
