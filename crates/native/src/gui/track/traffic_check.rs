//! DISTRICT=<generated Kuitun project> cargo test -p terrain-lab --features gui
//! kuitun_drive_clearance -- --ignored --nocapture
//! Optional KUITUN_WEIGHT compares another demand distribution in memory.
use super::Track;
use crate::{ModernCity, Result};
use city_scene::{
    car::{Dimensions, dimensions},
    traffic::{AgentPose, TICK, TrafficProfile, TrafficSim},
};
use rayon::prelude::*;
use std::{env, fs, path::PathBuf};

struct Camera {
    frame: u32,
    tick: usize,
    alpha: f32,
    x: f32,
    z: f32,
    forward: [f32; 2],
}

#[derive(Default, Debug)]
struct Score {
    eye_hits: usize,
    overlaps: usize,
    close: usize,
    ahead: usize,
    worst: Option<(f32, u32, usize)>,
}

impl Score {
    fn add(&mut self, gap: f32, distance: f32, ahead: bool, frame: u32, id: usize) {
        self.eye_hits += usize::from(distance <= 0.);
        self.overlaps += usize::from(gap <= 0.);
        self.close += usize::from(gap < 0.5);
        self.ahead += usize::from(ahead);
        if self.worst.is_none_or(|(g, _, _)| gap < g) {
            self.worst = Some((gap, frame, id));
        }
    }

    fn rank(&self) -> (usize, usize, usize, std::cmp::Reverse<usize>) {
        (
            self.eye_hits,
            self.overlaps,
            self.close,
            std::cmp::Reverse(self.ahead),
        )
    }
}

// Signed separation on the four planar OBB axes. Model the unknown filming
// vehicle as a 4.6 x 1.9 m saloon centred at the camera, facing the shot.
// Also measure the point camera independently of this assumption.
fn gaps(cam: &Camera, pose: AgentPose, car: Dimensions) -> (f32, f32) {
    let [fx, fz] = cam.forward;
    let (s, c) = pose.heading.sin_cos();
    let shift = (car.nose - car.tail) * 0.5;
    let x = pose.x + c * shift - cam.x;
    let z = pose.z - s * shift - cam.z;
    let length = (car.nose + car.tail) * 0.5;
    let width = car.width * 0.5;
    let along = (x * c - z * s).abs() - length;
    let across = (x * s + z * c).abs() - width;
    let co = (fx * c - fz * s).abs();
    let si = (fx * s + fz * c).abs();
    let gap = (along - 2.3 * co - 0.95 * si)
        .max(across - 2.3 * si - 0.95 * co)
        .max((x * fx + z * fz).abs() - 2.3 - length * co - width * si)
        .max((z * fx - x * fz).abs() - 0.95 - length * si - width * co);
    (gap, along.max(across))
}

#[test]
#[ignore = "needs the mapped Kuitun project and simulates three minutes of traffic"]
fn kuitun_drive_clearance() -> Result<()> {
    let dir =
        PathBuf::from(env::var_os("DISTRICT").ok_or("set DISTRICT to the generated project")?);
    let city: ModernCity = serde_json::from_slice(&fs::read(dir.join("city.json"))?)?;
    let config: serde_json::Value = serde_json::from_slice(&fs::read(dir.join("config.json"))?)?;
    let mut profile: TrafficProfile = serde_json::from_value(config["traffic"].clone())?;
    profile.validate()?;
    if let Ok(weight) = env::var("KUITUN_WEIGHT") {
        profile
            .demand
            .first_mut()
            .ok_or("traffic profile has no demand zone")?
            .weight = weight.parse()?;
        profile.validate()?;
    }
    eprintln!("demand: {:?}", profile.demand);
    let track = Track::read(include_bytes!("../../../shots/kuitun-drive.json"))?;
    let baseline = (profile.warmup_seconds * 30.).round() as usize;
    // Changing the simulated warmup must never offset the observations.
    let tracks = std::mem::take(&mut profile.tracks);
    profile.warmup_seconds = 0.;
    let net = city_scene::scene::derive_city(&city);
    let signals = city_scene::street::signal_plan(&net);
    let mut sim = TrafficSim::moving(&net, signals, city.seed, profile)?;
    eprintln!(
        "{} vehicles, signal offset {}s",
        sim.agent_count(),
        sim.time()
    );
    let sizes: Vec<_> = (0..sim.agent_count())
        .map(|i| dimensions(city.seed as u64, sim.identity(i).variant))
        .collect();
    // Motion starts with one look-ahead tick and accumulates the f32 frame
    // interval in f64. Dry road grip must stay identical during warmup and play.
    let mut v = track.initial();
    assert_eq!(v.environment.grip(), 1.);
    let mut clock = TICK as f64 * 30. - 1.;
    let mut tick = 0;
    let mut cameras = Vec::new();
    // Include the short tail after the nominal 499 s cut as well.
    let last = track.last();
    for frame in track.first()..=last {
        track.pose(&mut v, frame as f64);
        let [x, _, z] = v.eye;
        let (dx, dz) = (v.target[0] - x, v.target[2] - z);
        let d = dx.hypot(dz);
        cameras.push(Camera {
            frame,
            tick,
            alpha: clock as f32,
            x,
            z,
            forward: [dx / d, dz / d],
        });
        clock += (1. / track.fps) as f32 as f64 * 30.;
        while clock >= 1. - 1e-7 {
            tick += 1;
            clock = (clock - 1.).max(0.);
        }
    }
    // One integration for every allowed warmup. Keep only tick pairs in
    // the bounding rectangle of the shot expanded by the sight distance.
    let bounds = |f: fn(&Camera) -> f32| {
        let lo = cameras.iter().map(f).fold(f32::INFINITY, f32::min);
        let hi = cameras.iter().map(f).fold(f32::NEG_INFINITY, f32::max);
        lo - 70. ..=hi + 70.
    };
    let (xs, zs) = (bounds(|c| c.x), bounds(|c| c.z));
    let mut history = Vec::new();
    let mut prev: Vec<_> = sim.poses().copied().collect();
    let last_start = (120 * 30).max(baseline);
    for n in 0..=last_start + cameras.last().unwrap().tick {
        sim.advance(TICK, |_| {});
        let mut local = Vec::new();
        for (i, (a, &b)) in prev.iter_mut().zip(sim.poses()).enumerate() {
            if xs.contains(&a.x) && zs.contains(&a.z) {
                local.push((i, *a, b));
            }
            *a = b;
        }
        history.push(local);
        if n % 900 == 0 {
            eprintln!("simulated {}s", n / 30);
        }
    }
    let observed_sizes: Vec<_> = tracks
        .iter()
        .map(|track| {
            let p = track.pose(0.);
            let variant = if track.taxi {
                0
            } else {
                city_scene::car::car_variant_at(p.x, p.z)
            };
            dimensions(city.seed as u64, variant)
        })
        .collect();
    let mut nearest = f32::INFINITY;
    let observed: Vec<Vec<_>> = cameras
        .iter()
        .map(|cam| {
            tracks
                .iter()
                .zip(&observed_sizes)
                .map(|(actor, &size)| {
                    let pose = actor.pose((cam.frame - track.first()) as f32 / track.fps as f32);
                    nearest = nearest.min(gaps(cam, pose, size).0);
                    let (s, c) = pose.heading.sin_cos();
                    Camera {
                        x: pose.x,
                        z: pose.z,
                        forward: [c, -s],
                        ..*cam
                    }
                })
                .collect()
        })
        .collect();
    if !tracks.is_empty() {
        eprintln!("camera to tracked vehicle minimum gap {nearest:.3}m");
        assert!(nearest > 0., "tracked vehicle overlaps the filming car");
    }
    let mut scores: Vec<_> = (0..=last_start)
        .into_par_iter()
        .map(|start| {
            let mut all = Score::default();
            let mut core = Score::default();
            for (frame_index, cam) in cameras.iter().enumerate() {
                let [fx, fz] = cam.forward;
                let (mut gap, mut point, mut id, mut ahead) =
                    (f32::INFINITY, f32::INFINITY, 0, false);
                for &(i, a, b) in &history[start + cam.tick] {
                    let x = a.x + cam.alpha * (b.x - a.x) - cam.x;
                    let z = a.z + cam.alpha * (b.z - a.z) - cam.z;
                    for actor in &observed[frame_index] {
                        if (x + cam.x - actor.x).abs() < 9. && (z + cam.z - actor.z).abs() < 9. {
                            let (g, _) = gaps(actor, a.interpolate(b, cam.alpha), sizes[i]);
                            if g < gap {
                                gap = g;
                                id = i;
                            }
                        }
                    }
                    let forward = fx * x + fz * z;
                    let side = (fx * z - fz * x).abs();
                    // Presence of traffic on or near the path, not an occlusion test.
                    ahead |= (7. ..=60.).contains(&forward) && side < 4.;
                    if forward.abs() > 12. || side > 12. {
                        continue;
                    }
                    let (g, p) = gaps(cam, a.interpolate(b, cam.alpha), sizes[i]);
                    if g < gap {
                        gap = g;
                        id = i;
                    }
                    point = point.min(p);
                }
                all.add(gap, point, ahead, cam.frame, id);
                if (13500..=14940).contains(&cam.frame) {
                    core.add(gap, point, ahead, cam.frame, id);
                }
            }
            (start, all, core)
        })
        .collect();
    let show = |(n, a, c): &(usize, Score, Score)| {
        eprintln!("warmup={:.3}s full={a:?} core={c:?}", *n as f32 / 30.);
    };
    eprintln!(
        "baseline, full {}–{}, core 13500–14940",
        track.first(),
        last
    );
    show(&scores[baseline]);
    let overlaps = scores[baseline].1.overlaps;
    if let Some((_, frame, id)) = scores[baseline].1.worst {
        let cam = &cameras[(frame - track.first()) as usize];
        let poses = |n: usize| {
            history[n]
                .iter()
                .find(|(i, _, _)| *i == id)
                .map(|(_, a, _)| (a.x, a.z, a.speed))
        };
        eprintln!(
            "worst vehicle {id}, taxi={}, x/z/speed at first, baseline and last warmup {:?}, {:?}, {:?}",
            sim.identity(id).taxi,
            poses(cam.tick),
            poses(cam.tick + baseline),
            poses(cam.tick + last_start)
        );
    }
    for core in [false, true] {
        scores.sort_by_key(|(_, a, c)| {
            if core {
                (c.rank(), a.rank())
            } else {
                (a.rank(), c.rank())
            }
        });
        eprintln!("best candidates, prioritise core={core}");
        show(&scores[0]);
        eprintln!("best integer seconds with at least 1.5m separation throughout the shot");
        for s in scores
            .iter()
            .filter(|(n, a, _)| n % 30 == 0 && a.worst.is_some_and(|(g, _, _)| g >= 1.5))
            .take(3)
        {
            show(s)
        }
    }
    if env::var_os("KUITUN_WEIGHT").is_none() {
        assert_eq!(
            overlaps, 0,
            "configured traffic overlaps the filming car or a tracked vehicle"
        );
    }
    Ok(())
}
