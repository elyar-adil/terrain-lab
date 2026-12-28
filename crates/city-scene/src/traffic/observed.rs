//! Sparse metric observations drive the same procedural chassis, wheels,
//! paint and lights as routed vehicles. Time is relative to playback start.
use super::{AgentPose, Vec2, heading_for};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VehicleTrack {
    pub source: String,
    pub taxi: bool,
    pub colour: u8,
    /// [time (seconds), centre x (m), centre z (m)] on a level road.
    pub keys: Vec<[f32; 3]>,
}

impl VehicleTrack {
    pub(super) fn validate(&self) -> Result<(), &'static str> {
        if self.source.trim().is_empty()
            || self.keys.len() < 2
            || self
                .keys
                .iter()
                .flatten()
                .any(|x| !x.is_finite() || x.abs() > 100000.)
            || self.keys.windows(2).any(|p| p[1][0] - p[0][0] < 0.01)
        {
            return Err("vehicle track requires source and increasing finite metric keys");
        }
        Ok(())
    }

    /// Non-uniform cubic Hermite spline. Analytic derivatives keep yaw,
    /// braking and front axle steering independent of display frame rate.
    pub fn pose(&self, seconds: f32) -> AgentPose {
        let keys = &self.keys;
        if keys.len() < 2 {
            return AgentPose::default();
        }
        let last = keys.len() - 1;
        let j = keys.partition_point(|k| k[0] <= seconds).clamp(1, last);
        let i = j - 1;
        let pos = |i: usize| Vec2::new(keys[i][1], keys[i][2]);
        let slope = |a: usize, b: usize| (pos(b) - pos(a)) / (keys[b][0] - keys[a][0]);
        let dt = keys[j][0] - keys[i][0];
        let u = ((seconds - keys[i][0]) / dt).clamp(0., 1.);
        let v = slope(i.saturating_sub(1), j) * dt;
        let w = slope(i, (j + 1).min(last)) * dt;
        let delta = pos(j) - pos(i);
        let a = v + w - delta * 2.;
        let b = delta * 3. - v * 2. - w;
        let p = pos(i) + ((a * u + b) * u + v) * u;
        let vel = (a * (3. * u * u) + b * (2. * u) + v) / dt;
        let acc = (a * (6. * u) + b * 2.) / (dt * dt);
        let moving = seconds >= keys[0][0] && seconds < keys[last][0];
        let speed = if moving { vel.length() } else { 0. };
        AgentPose {
            x: p.x,
            z: p.y,
            heading: heading_for(if vel.length() > 0.001 { vel } else { delta }),
            curvature: (-vel.cross(acc) / vel.length().powi(3).max(0.1)).clamp(-0.27, 0.27),
            speed,
            stopped: speed < 0.2,
            acceleration: if moving { acc.dot(vel.normalize()) } else { 0. },
            colour: self.colour,
            ..Default::default()
        }
    }
}

#[test]
fn sparse_vehicle_path_respects_time_position_and_heading() {
    let mut track = VehicleTrack {
        source: "survey".into(),
        taxi: true,
        colour: 0,
        keys: vec![[0., 0., 0.], [2., 10., 0.], [3., 15., 0.]],
    };
    assert!(track.validate().is_ok());
    let p = track.pose(1.5);
    assert_eq!((p.x, p.z, p.speed, p.heading), (7.5, 0., 5., 0.));
    assert_eq!(track.pose(2.).x, 10.);
    assert_eq!(track.pose(4.).x, 15.);
    assert!(track.pose(4.).stopped);
    track.keys[2][0] = 2.;
    assert!(track.validate().is_err());
}
