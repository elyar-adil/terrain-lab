//! Reproducible GPU captures of the desktop viewport using its own render path.
//! The hidden window on WGL is only used to request a desktop context.
use super::*;
use image::RgbImage;
use std::time::Instant;

#[cfg(windows)]
fn with_gl<T>(w: i32, h: i32, render: impl FnOnce(&Gl) -> Result<T>) -> Result<T> {
    use glutin::{
        config::ConfigTemplateBuilder,
        context::{ContextApi, ContextAttributesBuilder, Version},
        display::GetGlDisplay,
        prelude::*,
        surface::SurfaceAttributesBuilder,
    };
    use glutin_winit::{DisplayBuilder, GlWindow};
    use winit::{
        dpi::PhysicalSize, event_loop::EventLoop, platform::windows::EventLoopBuilderExtWindows,
        raw_window_handle::HasWindowHandle, window::Window,
    };
    let events = EventLoop::builder().with_any_thread(true).build()?;
    let attrs = Window::default_attributes()
        .with_visible(false)
        .with_inner_size(PhysicalSize::new(w as u32, h as u32));
    let (window, config) = DisplayBuilder::new()
        .with_window_attributes(Some(attrs))
        .build(&events, ConfigTemplateBuilder::new(), |configs| {
            configs
                .min_by_key(|cfg| cfg.num_samples())
                .expect("no OpenGL display config")
        })?;
    let window = window.ok_or("no WGL window")?;
    let display = config.display();
    let request = ContextAttributesBuilder::new()
        .with_context_api(ContextApi::OpenGl(Some(Version::new(3, 3))))
        .build(Some(window.window_handle()?.as_raw()));
    let attrs = window.build_surface_attributes(SurfaceAttributesBuilder::new())?;
    // The window and its display outlive the rendering callback.
    unsafe {
        let ctx = display.create_context(&config, &request)?;
        let surface = display.create_window_surface(&config, &attrs)?;
        let _current = ctx.make_current(&surface)?;
        let gl = Gl::from_loader_function_cstr(|name| display.get_proc_address(name));
        render(&gl)
    }
}

#[cfg(target_os = "linux")]
fn with_gl<T>(w: i32, h: i32, render: impl FnOnce(&Gl) -> Result<T>) -> Result<T> {
    use khronos_egl as egl;
    unsafe {
        let egl = egl::DynamicInstance::<egl::EGL1_4>::load_required()?;
        let d = egl
            .get_display(egl::DEFAULT_DISPLAY)
            .ok_or("no EGL display")?;
        egl.initialize(d)?;
        egl.bind_api(egl::OPENGL_API)?;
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
            )?
            .ok_or("no desktop EGL config")?;
        let surface =
            egl.create_pbuffer_surface(d, config, &[egl::WIDTH, w, egl::HEIGHT, h, egl::NONE])?;
        let ctx = egl.create_context(d, config, None, &[egl::NONE])?;
        egl.make_current(d, Some(surface), Some(surface), Some(ctx))?;
        let g = Gl::from_loader_function(|s| {
            egl.get_proc_address(s)
                .map_or(std::ptr::null(), |p| p as *const _)
        });
        let result = render(&g);
        egl.make_current(d, None, None, None)?;
        egl.destroy_context(d, ctx)?;
        egl.destroy_surface(d, surface)?;
        egl.terminate(d)?;
        result
    }
}

fn check(g: &Gl) -> Result<()> {
    match unsafe { g.get_error() } {
        gl::NO_ERROR => Ok(()),
        code => Err(format!("OpenGL error {code:#x}").into()),
    }
}

fn read(g: &Gl, w: i32, h: i32) -> Result<RgbImage> {
    let mut img = RgbImage::new(w as u32, h as u32);
    unsafe {
        g.pixel_store_i32(gl::PACK_ALIGNMENT, 1);
        g.read_pixels(
            0,
            0,
            w,
            h,
            gl::RGB,
            gl::UNSIGNED_BYTE,
            gl::PixelPackData::Slice(Some(img.as_mut())),
        );
    }
    check(g)?;
    image::imageops::flip_vertical_in_place(&mut img);
    Ok(img)
}

// Screen-space diagnostics only. Use luma in 8-bit code values, not scene radiance.
fn luma_std_dev(image: &RgbImage) -> f64 {
    let (mut sum, mut squares) = (0., 0.);
    for &image::Rgb([r, g, b]) in image.pixels() {
        let y = 0.2126 * r as f64 + 0.7152 * g as f64 + 0.0722 * b as f64;
        sum += y;
        squares += y * y;
    }
    let n = image.width() as f64 * image.height() as f64;
    (squares / n - (sum / n).powi(2)).max(0.).sqrt()
}

fn changed_fraction(first: &RgbImage, last: &RgbImage) -> f64 {
    let changed = first
        .pixels()
        .zip(last.pixels())
        .filter(|(a, b)| (0..3).any(|c| a[c].abs_diff(b[c]) >= 5))
        .count();
    changed as f64 / (first.width() as f64 * first.height() as f64)
}

pub(crate) fn capture(
    scene: &Arc<NativeScene>,
    view: &View,
    frames: usize,
) -> Result<(RgbImage, Value)> {
    let mut pose = *view;
    let (image, _, metrics) = flythrough(scene, &mut pose, frames)?;
    Ok((image, metrics))
}

/// Save the requested pose, then measure a repeatable dolly with a small pan.
/// Frame times include GPU completion, exclude first upload, readback and PNG.
pub(super) fn flythrough(
    scene: &Arc<NativeScene>,
    pose: &mut View,
    frames: usize,
) -> Result<(RgbImage, Option<RgbImage>, Value)> {
    if frames > 10000 {
        return Err("live frame count must be in 0..=10000".into());
    }
    let (w, h) = (pose.width as i32, pose.height as i32);
    with_gl(w, h, |g| {
        let renderer_name = unsafe { g.get_parameter_string(gl::RENDERER) };
        let mut renderer = Renderer::new(g)?;
        let result = (|| -> Result<_> {
            let mut draw = |v, dt| -> Result<f64> {
                let now = Instant::now();
                renderer.paint(g, scene, v, [0, 0, w, h], dt)?;
                unsafe { g.finish() };
                let ms = now.elapsed().as_secs_f64() * 1000.;
                check(g)?;
                Ok(ms)
            };
            let first = draw(*pose, 0.)?;
            let image = read(g, w, h)?;
            let mut metrics = json!({
                "driver":renderer_name, "width":w, "height":h,
                "sensorSize": sensor_size(w,h,pose.render_scale),
                "firstMs":first, "frames":frames, "lumaStdDev": luma_std_dev(&image),
            });
            let last = if frames > 0 {
                let mut times = Vec::with_capacity(frames);
                for i in 0..frames {
                    let sign = if (i / 90) % 2 == 0 { 1. } else { -1. };
                    camera::adjust(pose, egui::vec2(sign * 0.74, 0.), [sign * 0.1, 0., 0.]);
                    times.push(draw(*pose, 1. / 60.)?);
                }
                times.sort_by(f64::total_cmp);
                metrics["fps"] = json!(1000. * frames as f64 / times.iter().sum::<f64>());
                metrics["p50Ms"] = json!((times[(frames - 1) / 2] + times[frames / 2]) / 2.);
                metrics["p95Ms"] = json!(times[(frames * 95).div_ceil(100) - 1]);
                let last = read(g, w, h)?;
                metrics["changed"] = json!(last != image);
                metrics["changedFraction"] = json!(changed_fraction(&image, &last));
                Some(last)
            } else {
                None
            };
            Ok((image, last, metrics))
        })();
        renderer.destroy(g);
        result
    })
}

/// Render an indexed interval without resetting the simulation on a new
/// district or when the caller requests sparse diagnostic frames.
pub(crate) fn capture_track(
    path: &Path,
    track_path: &Path,
    out: &Path,
    range: Option<(u32, u32, u32)>,
) -> Result<Value> {
    let data = fs::read(track_path)?;
    let track = Track::read(&data)?;
    let (first, last, stride) = range.unwrap_or((track.first(), track.last(), 1));
    if first < track.first() || last > track.last() || last < first || stride == 0 {
        return Err("range must be inside the shot and stride must be positive".into());
    }
    let city: ModernCity = serde_json::from_slice(&fs::read(path)?)?;
    let network = city_scene::scene::derive_city(&city);
    let fleet = project_fleet(&city, path, &network)?;
    let mut view = track.initial();
    let (w, h) = (view.width as i32, view.height as i32);
    fs::create_dir(out)?;
    let mut rows = Vec::new();
    let mut scene = None;
    let mut centre = None::<[f32; 3]>;
    let mut loads = 0usize;
    let mut times = Vec::new();
    let driver = with_gl(w, h, |g| {
        let mut renderer = Renderer::new(g)?;
        let result = (|| -> Result<String> {
            let mut prev = track.first();
            for n in (first..=last).step_by(stride as usize) {
                track.pose(&mut view, n as f64);
                view.validate()?;
                let [x, _, z] = view.target;
                let reload = centre.is_none_or(|p| (p[0] - x).hypot(p[2] - z) > view.radius * 0.24);
                if reload {
                    scene = Some(Arc::new(streamed_district(&city, &fleet, path, &view)?.0));
                    centre = Some(view.target);
                    loads += 1;
                }
                let scene = scene.as_ref().unwrap();
                // Advance skipped frames with the same fixed integrator used
                // on a full run. This also respects its one-second dt limit.
                let dt = (1. / track.fps) as f32;
                if n - prev > 1 {
                    renderer.upload(g, scene, view)?;
                    renderer.weather_time += (n - prev - 1) as f64 * dt as f64;
                    if let Some(m) = renderer.motion.as_mut() {
                        for _ in prev + 1..n {
                            m.sample(dt, view.environment.grip());
                        }
                    }
                }
                let start = Instant::now();
                renderer.paint(
                    g,
                    scene,
                    view,
                    [0, 0, w, h],
                    if prev == n { 0. } else { dt },
                )?;
                unsafe { g.finish() };
                let ms = start.elapsed().as_secs_f64() * 1000.;
                check(g)?;
                if !reload {
                    times.push(ms);
                }
                let image = format!("{n:06}.png");
                read(g, w, h)?.save(out.join(&image))?;
                rows.push(json!({"frame":n,"image":image,"view":view,"drawMs":ms,
                    "districtLoaded":reload,"signalSeconds":renderer.seconds}));
                prev = n;
            }
            Ok(unsafe { g.get_parameter_string(gl::RENDERER) })
        })();
        renderer.destroy(g);
        result
    })?;
    times.sort_by(f64::total_cmp);
    let mut gpu = json!({"driver":driver,"width":w,"height":h,"steadyFrames":times.len()});
    gpu["sensorSize"] = json!(sensor_size(w, h, view.render_scale));
    if !times.is_empty() {
        gpu["p95Ms"] = json!(times[(times.len() * 95).div_ceil(100) - 1]);
        gpu["p50Ms"] = json!(times[(times.len() - 1) / 2]);
        gpu["fps"] = json!(1000. * times.len() as f64 / times.iter().sum::<f64>());
    }
    let mut report = json!({"ok":true, "name":track.name,"first":first,"last":last,
        "fps":track.fps,"stride":stride,"frameCount":rows.len(),"districts":loads,"gpu":gpu});
    let summary = report.clone();
    report["frames"] = Value::Array(rows);
    fs::write(out.join("track.json"), data)?;
    fs::write(out.join("frames.json"), serde_json::to_vec(&report)?)?;
    Ok(summary)
}

#[test]
fn diagnostics_distinguish_flat_frames_and_rounding_noise_from_motion() {
    let flat = RgbImage::from_pixel(64, 64, image::Rgb([255; 3]));
    assert!(luma_std_dev(&flat) < 0.001);
    let mut shifted = RgbImage::from_pixel(64, 64, image::Rgb([252; 3]));
    assert_eq!(changed_fraction(&flat, &shifted), 0.);
    for y in 0..32 {
        for x in 0..64 {
            shifted.put_pixel(x, y, image::Rgb([0; 3]));
        }
    }
    assert_eq!(changed_fraction(&flat, &shifted), 0.5);
    assert!((luma_std_dev(&shifted) - 126.).abs() < 0.001);
}

#[test]
#[ignore = "requires desktop GL"]
fn stationary_weather_and_pause() -> Result<()> {
    use crate::environment::Season;
    use city_scene::mesh::MeshGroup;
    // No actors, camera movement or stream changes can mask a stale frame.
    // Odd dimensions exercise the final 2x2 footprint of the glow pyramid.
    let (w, h) = (509, 291);
    let v: View = serde_json::from_value(json!({
        "eye":[0.,1.7,0.], "target":[0.,0.8,-20.],
        "width":w,"height":h,"sun":[0.4,1.,0.2],"fov":44.,"radius":120.
    }))?;
    let mut scene = NativeScene::default();
    scene.geometry.meshes.push(MeshGroup {
        material: "sidewalk".into(),
        positions: vec![-80., 0., 10., 80., 0., 10., 80., 0., -95., -80., 0., -95.],
        indices: vec![0, 1, 2, 0, 2, 3],
        normals: [0., 1., 0.].repeat(4),
        colors: None,
        uvs: None,
        instance_of: None,
        dynamic: false,
        alpha_cutout: false,
        cast_shadow: false,
        receive_shadow: true,
    });
    // Illuminate drops with an actual fixture, above the field of view.
    scene.geometry.meshes.push(MeshGroup {
        material: "furniture/lamp".into(),
        positions: vec![-0.2, 6., -3., 0.2, 6., -3., 0.2, 6., -3.2, -0.2, 6., -3.2],
        indices: vec![0, 2, 1, 0, 3, 2],
        normals: [0., -1., 0.].repeat(4),
        colors: Some([211, 219, 214, 255].repeat(4)),
        uvs: None,
        instance_of: None,
        dynamic: false,
        alpha_cutout: false,
        cast_shadow: false,
        receive_shadow: true,
    });
    let scene = Arc::new(scene);
    with_gl(w, h, |g| {
        let mut renderer = Renderer::new(g)?;
        let result = (|| -> Result<()> {
            let mut grab = |pose: View, dt| -> Result<RgbImage> {
                renderer.paint(g, &scene, pose, [0, 0, w, h], dt)?;
                read(g, w, h)
            };
            let day = grab(v, 0.)?;
            let mut quality = v;
            quality.render_scale = 1.;
            let native = grab(quality, 0.)?;
            assert_eq!(native.dimensions(), day.dimensions());
            quality.render_scale = 1.5;
            quality.lens.k1 = -0.08;
            let distorted = grab(quality, 0.)?;
            assert!(changed_fraction(&day, &distorted) > 0.05);
            let mut night = v;
            night.sun[1] = -0.5;
            let dark = grab(night, 0.)?;
            assert!(changed_fraction(&day, &dark) > 0.8);
            assert!(dark == grab(night, 0.)?);
            let mut winter = v;
            winter.environment.season = Season::Winter;
            winter.environment.snow_cover = 1.;
            assert!(changed_fraction(&day, &grab(winter, 0.)?) > 0.24);
            winter.environment.snow = 0.9;
            let snow = grab(winter, 0.)?;
            let moving = grab(winter, 0.125)?;
            assert!(changed_fraction(&moving, &snow) > 0.0001);
            assert!(moving == grab(winter, 0.)?);
            let mut rain = night;
            rain.render_scale = 1.;
            rain.environment.rain = 0.9;
            let wet = grab(rain, 0.)?;
            let falling = grab(rain, 0.125)?;
            assert!(changed_fraction(&wet, &falling) > 0.0001);
            assert!(falling == grab(rain, 0.)?);
            let mut rainy_day = v;
            rainy_day.environment.rain = 0.9;
            let daytime = grab(rainy_day, 0.)?;
            assert!(changed_fraction(&daytime, &grab(rainy_day, 0.125)?) > 0.0001);
            assert!(day == grab(v, 0.)?);
            Ok(())
        })();
        renderer.destroy(g);
        result
    })
}
