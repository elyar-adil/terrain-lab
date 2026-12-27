//! Register a roll-corrected photograph to the same XZ plane used by View.
use super::{Result, View, default_bounces, default_samples};
use serde::Deserialize;
use serde_json::{Value, json};
use std::fs;

type Pair = [f64; 2];

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Reference {
    width: u32,
    height: u32,
    horizon_y: f64,
    fov: Option<f64>,
    vanishing_x: Option<Pair>,
    controls: Vec<Control>,
    #[serde(default)]
    probes: Vec<Probe>,
    #[serde(default)]
    ground_y: f64,
    frame: Option<urban::CityFrameInfo>,
    sun: Option<[f32; 3]>,
    radius: Option<f32>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Control {
    pixel: Pair,
    xz: Pair,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Probe {
    pixel: Pair,
    top_y: Option<f64>,
}

struct Lens {
    centre: Pair,
    horizon: f64,
    focal: f64,
    sin: f64,
    cos: f64,
}

impl Lens {
    fn new(r: &Reference) -> Result<Self> {
        let [cx, cy] = [r.width as f64 * 0.5, r.height as f64 * 0.5];
        let offset = r.horizon_y - cy;
        let focal = match (r.fov, r.vanishing_x) {
            (Some(deg), None) if (15.0..=110.0).contains(&deg) => {
                cy / (deg.to_radians() * 0.5).tan()
            }
            // The two rays through horizontal, orthogonal vanishing points have zero dot product.
            (None, Some([a, b])) => (-((a - cx) * (b - cx) + offset * offset)).sqrt(),
            _ => {
                return Err(
                    "provide exactly one of fov (15..110 vertical degrees) or vanishingX".into(),
                );
            }
        };
        if !focal.is_finite() || focal <= 0. {
            return Err("vanishing points do not imply a positive focal length".into());
        }
        let (sin, cos) = offset.atan2(focal).sin_cos();
        Ok(Self {
            centre: [cx, cy],
            horizon: r.horizon_y,
            focal,
            sin,
            cos,
        })
    }

    // Horizontal ray displacement [right, backwards] per metre of camera height.
    fn ground(&self, [u, v]: Pair) -> Result<Pair> {
        let [cx, cy] = self.centre;
        let down = self.cos * (v - self.horizon);
        if down < 0.5 {
            return Err("ground pixels must lie clearly below horizonY".into());
        }
        Ok([
            (u - cx) / down,
            -(self.focal * self.cos + (v - cy) * self.sin) / down,
        ])
    }

    // Return the elevation of a point vertically above the probe's base.
    fn height(&self, base: Pair, top_y: f64, eye_height: f64) -> Result<f64> {
        let forward = -self.ground(base)?[1] * eye_height;
        let up = self.centre[1] - top_y;
        let depth = self.cos * self.focal - self.sin * up;
        if top_y >= base[1] || forward <= 0. || depth <= 0.5 {
            return Err(
                "topY must project above its base on a vertical in front of the camera".into(),
            );
        }
        let h = eye_height + forward * (self.sin * self.focal + self.cos * up) / depth;
        if !(0.0..=1e6).contains(&h) {
            return Err("height estimate out of bounds".into());
        }
        Ok(h)
    }
}

fn subtract([x, z]: Pair, [a, b]: Pair) -> Pair {
    [x - a, z - b]
}

fn transform([a, b]: Pair, [x, z]: Pair) -> Pair {
    [a * x - b * z, b * x + a * z]
}

// Least-squares similarity between the ground rays and the city's XZ frame.
// One complex coefficient represents the horizontal rotation times eye height.
fn fit(lens: &Lens, controls: &[Control]) -> Result<(Pair, Pair)> {
    if controls.len() < 2 {
        return Err("need at least two different ground controls".into());
    }
    let (mut ray_mean, mut city_mean) = ([0.; 2], [0.; 2]);
    for c in controls {
        let q = lens.ground(c.pixel)?;
        for i in 0..2 {
            ray_mean[i] += q[i] / controls.len() as f64;
            city_mean[i] += c.xz[i] / controls.len() as f64;
        }
    }
    let (mut dot, mut cross, mut variance) = (0., 0., 0.);
    for c in controls {
        let [x, z] = subtract(lens.ground(c.pixel)?, ray_mean);
        let [u, v] = subtract(c.xz, city_mean);
        dot += x * u + z * v;
        cross += x * v - z * u;
        variance += x * x + z * z;
    }
    if variance < 1e-12 {
        return Err("ground controls need distinct pixels".into());
    }
    let rotation = [dot / variance, cross / variance];
    Ok((rotation, subtract(city_mean, transform(rotation, ray_mean))))
}

fn calibrate(r: &Reference) -> Result<(View, Value)> {
    let lens = Lens::new(r)?;
    let ([a, b], [x, z]) = fit(&lens, &r.controls)?;
    let height = a.hypot(b);
    if !(0.05..=1e6).contains(&height) {
        return Err("ground controls imply an invalid eye height, check metres and pixels".into());
    }
    let y = r.ground_y + height;
    let radius = r.radius.unwrap_or(240.);
    // Keep both the camera and the near street inside the target-centred detail cut.
    let distance = (radius as f64 * 0.5).min(32. + height);
    let view = View {
        lens: Default::default(),
        environment: Default::default(),
        render_scale: 0.,
        eye: [x as f32, y as f32, z as f32],
        target: [
            (x + distance * b / height) as f32,
            (y + distance * lens.sin / lens.cos) as f32,
            (z - distance * a / height) as f32,
        ],
        sun: r.sun.unwrap_or([-0.65, 0.72, 0.38]),
        width: r.width,
        height: r.height,
        fov: (2. * (lens.centre[1] / lens.focal).atan()).to_degrees() as f32,
        radius,
        exposure: 0.,
        bounces: default_bounces(),
        samples: default_samples(),
    };
    view.validate()?;
    let local = |pixel| -> Result<Pair> {
        let [dx, dz] = transform([a, b], lens.ground(pixel)?);
        Ok([x + dx, z + dz])
    };
    let mut squared_error = 0.;
    for c in &r.controls {
        let [dx, dz] = subtract(local(c.pixel)?, c.xz);
        squared_error += dx * dx + dz * dz;
    }
    let rms = (squared_error / r.controls.len() as f64).sqrt();
    if !rms.is_finite() {
        return Err("invalid control coordinates".into());
    }
    let mut probes = Vec::new();
    for p in &r.probes {
        let xz = local(p.pixel)?;
        if xz.iter().any(|x| !x.is_finite() || x.abs() > 1e6) {
            return Err("probe falls outside city coordinate limits".into());
        }
        let mut estimate = json!({"xz":xz});
        if let Some(frame) = r.frame {
            estimate["point"] = json!(frame.to_world(xz[0] as f32, xz[1] as f32));
        }
        if let Some(top) = p.top_y {
            estimate["heightMetres"] = json!(lens.height(p.pixel, top, height)?);
        }
        probes.push(estimate);
    }
    Ok((
        view,
        json!({
            "ok":true, "view":view, "controlRmsMetres":rms,
            "controlCount":r.controls.len(), "probes":probes,
        }),
    ))
}

pub(super) fn run(input: &str, output: &str) -> Result<Value> {
    let (view, report) = calibrate(&serde_json::from_slice(&fs::read(input)?)?)?;
    fs::write(output, serde_json::to_vec_pretty(&view)?)?;
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example() -> Reference {
        serde_json::from_str(include_str!("../reference.json")).unwrap()
    }

    #[test]
    fn recovers_pitched_rotated_street_camera_and_vertical() {
        let (v, report) = calibrate(&example()).unwrap();
        for (p, expected) in v.eye.iter().zip([840.2, 1.78, -107.]) {
            assert!((p - expected).abs() < 0.001);
        }
        let d = super::super::raster::vec(v.target) - super::super::raster::vec(v.eye);
        assert!((d.x / d.z - 17.8 / 57.).abs() < 0.00001);
        assert!((d.y / d.z - 1.22 / 57.).abs() < 0.00001);
        let p = &report["probes"][0];
        assert!((p["heightMetres"].as_f64().unwrap() - 14.).abs() < 0.001);
        assert!((p["xz"][0].as_f64().unwrap() - 859.52189).abs() < 0.001);
        assert!((p["xz"][1].as_f64().unwrap() + 75.31933).abs() < 0.001);
        assert!(report["controlRmsMetres"].as_f64().unwrap() < 0.001);
    }

    #[test]
    fn vanishing_points_and_frame_conversion() {
        let r: Reference = serde_json::from_value(json!({
            "width": 1200, "height": 900, "horizonY": 450, "vanishingX": [375, 1500],
            "controls": [
                {"pixel":[375, 675], "xz":[-2, -4]},
                {"pixel":[825, 675], "xz":[2, -4]}
            ],
            "groundY": 13,
            "frame":{"origin":{"x_km":5,"y_km":2},"rotationRadians":std::f32::consts::FRAC_PI_2},
            "probes":[{"pixel":[600,540]}]
        }))
        .unwrap();
        let (v, report) = calibrate(&r).unwrap();
        assert_eq!(v.fov, 90.);
        assert_eq!(v.eye, [0., 15., 0.]);
        assert_eq!(v.target, [0., 15., -34.]);
        let p = &report["probes"][0]["point"];
        assert!((p["x_km"].as_f64().unwrap() - 5.01).abs() < 0.00001);
        assert!((p["y_km"].as_f64().unwrap() - 2.).abs() < 0.00001);
    }

    #[test]
    fn downward_camera_recovers_centre_and_reports_misaligned_controls() {
        // f = 400 px, pitch = -atan(3/4), eye 6 m above a flat ground plane.
        // The optical axis meets the ground 8 m ahead.
        let mut r: Reference = serde_json::from_value(json!({
            "width": 1000, "height": 800, "horizonY": 100, "vanishingX": [0, 1000],
            "controls": [
                {"pixel":[300,400], "xz":[-5,-8]},
                {"pixel":[700,400], "xz":[5,-8]},
                {"pixel":[500,400], "xz":[0,-8]}
            ],
            "probes":[{"pixel":[500,400], "topY":100}]
        }))
        .unwrap();
        let (v, report) = calibrate(&r).unwrap();
        assert!((v.eye[1] - 6.).abs() < 1e-5);
        assert!((report["probes"][0]["heightMetres"].as_f64().unwrap() - 6.).abs() < 1e-5);
        r.controls[2].xz[1] += 3.;
        let (_, report) = calibrate(&r).unwrap();
        assert!((report["controlRmsMetres"].as_f64().unwrap() - 2_f64.sqrt()).abs() < 1e-5);
    }

    #[test]
    fn rejects_ambiguous_lens_invalid_rays_and_collapsed_baselines() {
        let mut r = example();
        r.vanishing_x = Some([0., 20.]);
        assert!(calibrate(&r).is_err());
        r.fov = None;
        assert!(calibrate(&r).is_err());
        let mut r = example();
        r.probes[0].pixel[1] = r.horizon_y;
        assert!(calibrate(&r).is_err());
        r.probes.clear();
        r.controls.truncate(2);
        r.controls[1].pixel = r.controls[0].pixel;
        assert!(calibrate(&r).is_err());
        r.controls.truncate(1);
        assert!(calibrate(&r).is_err());
    }
}
