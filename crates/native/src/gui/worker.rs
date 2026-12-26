//! All generator and renderer work stays off the native event thread.
use super::*;
use city_scene::scene::NativeScene;
use std::sync::{
    Arc,
    mpsc::{self, Receiver, Sender},
};

pub struct World {
    pub path: PathBuf,
    pub city: ModernCity,
    pub view: View,
}

#[derive(Clone, Copy, PartialEq)]
pub enum FrameMode {
    Live,
    Preview,
    Walk,
    Driver,
    Final,
}

pub enum Job {
    Open(PathBuf, Option<PathBuf>),
    Generate(usize, u32),
    Frame(u64, View, FrameMode),
}

pub enum Event {
    Ready(Arc<World>),
    Scene(u64, View, Arc<NativeScene>),
    Image(u64, View, bool, image::RgbImage, f32),
    Error(String),
}

fn load(path: PathBuf, camera: Option<PathBuf>) -> Result<World> {
    let city: ModernCity = serde_json::from_slice(&fs::read(&path)?)?;
    let view = if let Some(cam) = camera.or_else(|| {
        let p = path.with_file_name("view.json");
        p.exists().then_some(p)
    }) {
        serde_json::from_slice::<View>(&fs::read(cam)?)?
    } else {
        let p = city
            .buildings
            .iter()
            .find_map(|b| b.footprint.first())
            .ok_or("Empty city")?;
        let [x, z] = city.frame.to_local(*p);
        View {
            eye: [x - 80., 86., z + 100.],
            target: [x, 6., z],
            sun: [-0.65, 0.72, 0.38],
            width: 1280,
            height: 720,
            fov: 54.,
            radius: 220.,
            samples: 1,
            bounces: 2,
            exposure: 0.,
        }
    };
    view.validate()?;
    Ok(World { city, path, view })
}

fn generate_city(profile: usize, seed: u32) -> Result<World> {
    let mut json: Value = serde_json::from_str(include_str!("../../beijing.json"))?;
    json["seed"] = json!(seed);
    json["cityProfile"] = json!(["beijing", "shanghai", "chongqing", "kuitun"][profile]);
    json["landform"] = json!(["plains", "coastal", "hills", "plains"][profile]);
    if profile == 3 {
        json["preset"] = json!("arid");
        json["rainfall"] = json!(320);
    }
    let path = unique_dir("worlds")?;
    generate_world(serde_json::from_value(json)?, &path, 0)?;
    load(path.join("city.json"), None)
}

#[derive(Default)]
struct Worker {
    world: Option<Arc<World>>,
    network: Option<city_scene::network::Network>,
    cache: Option<([f32; 3], f32, Arc<NativeScene>)>,
}
impl Worker {
    fn execute(&mut self, job: Job) -> Result<Event> {
        let w = match job {
            Job::Open(path, cam) => load(path, cam)?,
            Job::Generate(profile, seed) => generate_city(profile, seed)?,
            Job::Frame(id, mut view, mode) => {
                let quality = mode == FrameMode::Final;
                view.validate()?;
                let w = self.world.as_ref().ok_or("No city loaded")?;
                let start = std::time::Instant::now();
                if mode == FrameMode::Preview {
                    let scale = (840. / view.width as f32)
                        .min(535. / view.height as f32)
                        .min(1.);
                    view.width = ((view.width as f32 * scale) as u32).max(64);
                    view.height = ((view.height as f32 * scale) as u32).max(64);
                }
                let target = view.target;
                // Never reuse a shifted clipping window for a final frame:
                // exported JSON must reproduce the CLI output.
                if self.cache.as_ref().is_none_or(|(p, r, _)| {
                    *r != view.radius
                        || (matches!(mode, FrameMode::Walk | FrameMode::Driver | FrameMode::Final)
                            && *p != target)
                        || (p[0] - target[0]).hypot(p[2] - target[2]) > view.radius * 0.24
                }) {
                    self.cache = None;
                    let network = self
                        .network
                        .get_or_insert_with(|| city_scene::scene::derive_city(&w.city));
                    let (scene, _) = district(&w.city, network, &w.path, &view)?;
                    self.cache = Some((target, view.radius, Arc::new(scene)));
                }
                let scene = &self.cache.as_ref().unwrap().2;
                if mode == FrameMode::Driver {
                    camera::space_driver(&mut view, &scene.geometry);
                }
                if mode == FrameMode::Walk {
                    camera::space_walker(&mut view, &scene.geometry);
                }
                if matches!(mode, FrameMode::Live | FrameMode::Walk | FrameMode::Driver) {
                    view.target = self.cache.as_ref().unwrap().0;
                    return Ok(Event::Scene(id, view, scene.clone()));
                }
                let img = raster::frame(&scene.geometry, &scene.elevations, &view, !quality);
                return Ok(Event::Image(
                    id,
                    view,
                    quality,
                    img,
                    start.elapsed().as_secs_f32(),
                ));
            }
        };
        self.cache = None;
        self.network = None;
        let world = Arc::new(w);
        self.world = Some(world.clone());
        Ok(Event::Ready(world))
    }
}

pub fn spawn(ctx: egui::Context) -> (Sender<Job>, Receiver<Event>) {
    let (send, jobs) = mpsc::channel();
    let (events, recv) = mpsc::channel();
    std::thread::spawn(move || {
        let mut worker = Worker::default();
        while let Ok(job) = jobs.recv() {
            let event = worker
                .execute(job)
                .unwrap_or_else(|e| Event::Error(e.to_string()));
            if events.send(event).is_err() {
                break;
            }
            ctx.request_repaint();
        }
    });
    (send, recv)
}
