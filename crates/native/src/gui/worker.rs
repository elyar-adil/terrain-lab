//! All generator and renderer work stays off the native event thread.
use super::*;
use city_scene::scene::NativeScene;
use std::sync::{
    Arc,
    mpsc::{self, Receiver, Sender},
};

pub struct World {
    pub path: PathBuf,
    pub attribution: Option<String>,
    pub track: Option<Arc<Track>>,
    pub city: ModernCity,
    pub view: View,
}

#[derive(Clone, Copy, PartialEq)]
pub enum FrameMode {
    Live,
    Preview,
    Walk,
    Driver,
}

pub enum Job {
    Open(PathBuf, Option<PathBuf>),
    Generate(usize, u32),
    Revise(Vec<edit::Edit>, View),
    Frame(u64, View, FrameMode),
}

pub enum Event {
    Ready(Arc<World>),
    Revised(Arc<World>, Vec<edit::Edit>, View, Arc<NativeScene>),
    Scene(u64, View, Arc<NativeScene>),
    Image(u64, View, image::RgbImage, f32),
    Error(String),
}

fn load(path: PathBuf, camera: Option<PathBuf>) -> Result<World> {
    let data = fs::read(&path)?;
    if mapped::is_config(&data) {
        let dir = unique_dir("worlds")?;
        mapped::generate(Some(&path), &dir)?;
        return load(dir.join("city.json"), camera);
    }
    let city: ModernCity = serde_json::from_slice(&data)?;
    let attribution = fs::read(path.with_file_name("provenance.json"))
        .ok()
        .and_then(|data| serde_json::from_slice::<Value>(&data).ok())
        .and_then(|v| v["attribution"].as_str().map(String::from));
    let mut track = None;
    let view = if let Some(cam) = camera.or_else(|| {
        let p = path.with_file_name("view.json");
        p.exists().then_some(p)
    }) {
        let bytes = fs::read(cam)?;
        match serde_json::from_slice::<View>(&bytes) {
            Ok(view) => view,
            Err(_)
                if serde_json::from_slice::<Value>(&bytes)?
                    .get("keys")
                    .is_some() =>
            {
                let shot = Track::read(&bytes)?;
                let view = shot.initial();
                track = Some(Arc::new(shot));
                view
            }
            Err(e) => return Err(e.into()),
        }
    } else {
        let p = city
            .buildings
            .iter()
            .find_map(|b| b.footprint.first())
            .ok_or("Empty city")?;
        let [x, z] = city.frame.to_local(*p);
        View {
            lens: Default::default(),
            environment: Default::default(),
            render_scale: 0.,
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
    Ok(World {
        city,
        track,
        path,
        view,
        attribution,
    })
}

fn generate_city(profile: usize, seed: u32) -> Result<World> {
    if profile == 3 {
        let path = unique_dir("worlds")?;
        mapped::generate(None, &path)?;
        return load(path.join("city.json"), None);
    }
    let mut json: Value = serde_json::from_str(include_str!("../../beijing.json"))?;
    json["seed"] = json!(seed);
    json["cityProfile"] = json!(["beijing", "shanghai", "chongqing"][profile]);
    json["landform"] = json!(["plains", "coastal", "hills"][profile]);
    let path = unique_dir("worlds")?;
    generate_world(serde_json::from_value(json)?, &path, 0)?;
    load(path.join("city.json"), None)
}

#[derive(Default)]
struct Worker {
    base: Option<Arc<World>>,
    world: Option<Arc<World>>,
    fleet: Option<Arc<TrafficSim>>,
    road_edits: Vec<edit::Edit>,
    cache: Option<([f32; 3], f32, Arc<NativeScene>)>,
}
impl Worker {
    fn execute(&mut self, job: Job) -> Result<Event> {
        let w = match job {
            Job::Open(path, cam) => load(path, cam)?,
            Job::Generate(profile, seed) => generate_city(profile, seed)?,
            Job::Revise(edits, view) => {
                let base = self.base.as_ref().ok_or("No project")?;
                let mut city = base.city.clone();
                for op in &edits {
                    op.clone().apply(&mut city)?;
                }
                let w = Arc::new(World {
                    city,
                    track: base.track.clone(),
                    path: base.path.clone(),
                    attribution: base.attribution.clone(),
                    view: base.view,
                });
                let roads: Vec<_> = edits
                    .iter()
                    .cloned()
                    .filter(|op| matches!(op, edit::Edit::Road { .. }))
                    .collect();
                let fleet = match &self.fleet {
                    Some(f) if self.road_edits == roads => f.clone(),
                    _ => project_fleet(&w.city, &w.path, &city_scene::scene::derive_city(&w.city))?,
                };
                let (scene, _) = streamed_district(&w.city, &fleet, &w.path, &view)?;
                let scene = Arc::new(scene);
                // Publish only once the complete revision is renderable.
                self.fleet = Some(fleet);
                self.road_edits = roads;
                self.cache = Some((view.target, view.radius, scene.clone()));
                self.world = Some(w.clone());
                return Ok(Event::Revised(w, edits, view, scene));
            }
            Job::Frame(id, mut view, mode) => {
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

                if self.cache.as_ref().is_none_or(|(p, r, _)| {
                    *r != view.radius
                        || (matches!(mode, FrameMode::Walk | FrameMode::Driver) && *p != target)
                        || (p[0] - target[0]).hypot(p[2] - target[2]) > view.radius * 0.24
                }) {
                    self.cache = None;
                    if self.fleet.is_none() {
                        self.fleet = Some(project_fleet(
                            &w.city,
                            &w.path,
                            &city_scene::scene::derive_city(&w.city),
                        )?);
                    }
                    let fleet = self.fleet.as_ref().unwrap();
                    let (scene, _) = streamed_district(&w.city, fleet, &w.path, &view)?;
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
                let img = raster::frame(&scene.geometry, &scene.elevations, &view, true);
                return Ok(Event::Image(id, view, img, start.elapsed().as_secs_f32()));
            }
        };
        self.cache = None;
        self.fleet = None;
        self.road_edits.clear();
        let world = Arc::new(w);
        self.base = Some(world.clone());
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

/// Snapshot the project and camera. This queue never stalls district streaming.
pub fn export(
    ctx: egui::Context,
    world: Arc<World>,
    view: View,
    edits: Vec<edit::Edit>,
    image: bool,
) -> Receiver<std::result::Result<PathBuf, String>> {
    let (send, recv) = mpsc::channel();
    std::thread::spawn(move || {
        let run = || -> Result<PathBuf> {
            let dir = unique_dir(if image { "captures" } else { "worlds" })?;
            edit::save(&world.city, &world.path, &view, &dir, &edits)?;
            fs::write(
                dir.join("source.txt"),
                world.path.to_string_lossy().as_bytes(),
            )?;
            if image {
                let network = city_scene::scene::derive_city(&world.city);
                let (scene, _) = district(&world.city, &network, &world.path, &view)?;
                raster::render(&scene.geometry, &scene.elevations, &view)
                    .save(dir.join("frame.png"))?;
            }
            Ok(dir)
        };
        let _ = send.send(run().map_err(|e| e.to_string()));
        ctx.request_repaint();
    });
    recv
}
