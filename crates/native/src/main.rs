//! Headless agent entry point. Stdout is one JSON record per invocation.
mod context;
#[cfg(feature = "gui")]
mod gui;
mod raster;
use city_scene::scene::{SceneBudget, native_scene};
use infrastructure::{CityPlanner, generate_infrastructure_with};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{env, fs, path::Path};
use terrain_core::SimulationConfig;
use urban::ModernCity;
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct View {
    #[serde(default)]
    exposure: f32,
    #[serde(default = "default_bounces")]
    bounces: u8,
    #[serde(default = "default_samples")]
    samples: u8,
    eye: [f32; 3],
    target: [f32; 3],
    sun: [f32; 3],
    width: u32,
    height: u32,
    fov: f32,
    radius: f32,
}
fn default_bounces() -> u8 {
    2
}
fn default_samples() -> u8 {
    1
}
impl View {
    fn validate(&self) -> Result<()> {
        use raster::vec;
        let d = vec(self.target) - vec(self.eye);
        let s = vec(self.sun);
        if !(-4.0..=4.).contains(&self.exposure)
            || self.bounces > 4
            || !(1..=32).contains(&self.samples)
            || !(64..=4096).contains(&self.width)
            || !(64..=4096).contains(&self.height)
            || !(15.0..=110.0).contains(&self.fov)
            || !(60.0..=600.0).contains(&self.radius)
            || d.x.hypot(d.z) < 0.01
            || s.y <= 0.0
            || s.x.hypot(s.z) < 0.001
            || self
                .eye
                .iter()
                .chain(&self.target)
                .chain(&self.sun)
                .any(|x| x.abs() > 1e6)
        {
            return Err(
                "invalid camera, sun, samples (1..32), bounces (0..4) or render bounds".into(),
            );
        }
        Ok(())
    }
}
fn generate(config: &str, dir: &Path, index: usize) -> Result<Value> {
    let cfg: SimulationConfig = serde_json::from_slice(&fs::read(config)?)?;
    generate_world(cfg, dir, index)
}
fn generate_world(cfg: SimulationConfig, dir: &Path, index: usize) -> Result<Value> {
    let terrain = terrain_core::generate(&cfg, |_, _| {})?;
    let world = generate_infrastructure_with(&terrain, &cfg, CityPlanner::Fabric)?;
    let city = world
        .modern_cities
        .get(index)
        .ok_or("settlement index out of range")?;
    let [x, z] = city
        .buildings
        .iter()
        .filter(|b| !b.footprint.is_empty())
        .max_by(|a, b| a.height_metres.total_cmp(&b.height_metres))
        .map(|b| city.frame.to_local(b.footprint[0]))
        .unwrap_or_default();
    let view = View {
        exposure: 0.,
        bounces: default_bounces(),
        samples: default_samples(),
        eye: [x - 114., 105., z + 145.],
        target: [x, 18., z],
        sun: [-0.65, 0.72, 0.38],
        width: 1280,
        height: 800,
        fov: 54.,
        radius: 320.,
    };
    fs::create_dir(dir)?;
    fs::write(dir.join("city.json"), serde_json::to_vec(city)?)?;
    fs::write(dir.join("config.json"), serde_json::to_vec_pretty(&cfg)?)?;
    fs::write(dir.join("view.json"), serde_json::to_vec_pretty(&view)?)?;
    let heights: Vec<_> = terrain
        .height
        .iter()
        .flat_map(|x| x.to_le_bytes())
        .collect();
    fs::write(dir.join("height.f32"), heights)?;
    let satellite =
        terrain_core::render_satellite(&terrain, &cfg, terrain.size.max(256), |_, _| {})?;
    terrain_core::save_png(&satellite, dir.join("terrain.png"))?;
    Ok(
        json!({"ok":true,"world":dir,"settlement":index,"settlements":world.modern_cities.len(),"size":terrain.size,"roads":city.hd_roads.len(),"buildings":city.buildings.len()}),
    )
}
fn district(
    city: &ModernCity,
    network: &city_scene::network::Network,
    path: &Path,
    view: &View,
) -> Result<(
    city_scene::scene::NativeScene,
    city_scene::scene::SceneStats,
)> {
    let [x, _, z] = view.target;
    let r = view.radius;
    let mut local = city.clipped([x, z], r);
    // Settlements favour irrigated, locally wet pixels even in a dry basin.
    // Use the regional water deficit for planting on arid worlds. Keep the
    // hydrology and the original plan unchanged, including standalone plans.
    let config = path.with_file_name("config.json");
    if path.with_file_name("height.f32").is_file() && config.is_file() {
        let cfg: SimulationConfig = serde_json::from_slice(&fs::read(config)?)?;
        if matches!(cfg.preset, terrain_core::TerrainPreset::Arid) && cfg.evaporation > cfg.rainfall
        {
            let supply = cfg.rainfall.max(0.) / cfg.evaporation.max(1.);
            local.climate.moisture *= supply;
            local.street_mix = city_scene::trees::street_mix(&local.climate);
        }
    }
    if local.hd_roads.is_empty() && local.buildings.is_empty() {
        return Err("empty district".into());
    }
    let roads = network.near([x - r, z - r], [x + r, z + r], 10.);
    // Keep the scene budget's traffic default.  The city generator already
    // routes vehicles over the same lane and connector graph used for paint,
    // signals and stop lines.  Disabling the fleet here made the native
    // renderer show an implausibly empty city even though the traffic solver
    // and vehicle geometry were present and validated.
    let (mut raw, stats) = native_scene(&local, roads, SceneBudget::default());
    context::surround(
        city,
        &local,
        path.parent().unwrap_or(Path::new(".")),
        view,
        &mut raw.geometry,
    )?;
    Ok((raw, stats))
}
fn run() -> Result<Value> {
    let args: Vec<_> = env::args().skip(1).collect();
    const USAGE: &str = "terrain-lab generate CONFIG.json NEW_DIR [INDEX] | render CITY.json VIEW.json IMAGE.png | gui [CITY.json [VIEW.json]] (feature gui)";
    match args.first().map(String::as_str) {
        #[cfg(feature = "gui")]
        Some("gui") if args.len() <= 3 => {
            gui::run(&args[1..])?;
            Ok(json!({"ok":true}))
        }
        Some("gui") => Err("usage: cargo run --release -p terrain-lab --features gui -- gui [CITY.json [VIEW.json]]".into()),
        Some("--help") => Ok(
            json!({"ok":true,"usage":USAGE,"coordinates":"city-local metres, Y up","format":"png"}),
        ),
        Some("generate") if (3..=4).contains(&args.len()) => {
            let index = args.get(3).map(|s| s.parse()).transpose()?.unwrap_or(0);
            generate(&args[1], Path::new(&args[2]), index)
        }
        Some("render") if args.len() == 4 => {
            let view: View = serde_json::from_slice(&fs::read(&args[2])?)?;
            view.validate()?;
            let path = Path::new(&args[1]);
            let city: ModernCity = serde_json::from_slice(&fs::read(path)?)?;
            let network = city_scene::scene::derive_city(&city);
            let (raw, stats) = district(&city, &network, path, &view)?;
            raster::render(&raw.geometry, &raw.elevations, &view)
                .save_with_format(&args[3], image::ImageFormat::Png)?;
            Ok(
                json!({"ok":true,"image":args[3],"stats":stats,"bounces":view.bounces,"samples":view.samples}),
            )
        }
        _ => Err(USAGE.into()),
    }
}
fn main() {
    match run() {
        Ok(v) => println!("{v}"),
        Err(e) => {
            println!("{}", json!({"ok":false,"error":e.to_string()}));
            std::process::exit(1)
        }
    }
}
