//! Presentation clock for the complete city. The two state buffers are
//! indexed by the immutable order of the original fleet, even after a re-tile.
use city_scene::traffic::{AgentPose, CYCLE_SECONDS, TICK, TrafficSim};
use std::sync::Arc;

pub(super) struct Motion {
    pub template: Arc<TrafficSim>,
    pub sim: TrafficSim,
    previous: Vec<AgentPose>,
    pub visible: Vec<AgentPose>,
    pub time: f32,
    sampled: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn district_reload_preserves_elapsed_time_and_the_fractional_tick() {
        let city = urban::generate_modern_chinese_city(urban::ModernChinaSpec {
            radius_km: 0.5,
            seed: 42,
            ..Default::default()
        });
        let net = city_scene::scene::derive_city(&city);
        let src = crate::city_fleet(&net, city.seed);
        let mut active = None;
        Motion::attach(&mut active, Some(&src));
        let mut reference = Motion::new(src.clone());
        assert!(!reference.visible.is_empty());
        for dt in [0.008, 0.016, 0.033, 0.1, 0., 0.014, 0.002, 0.06] {
            reference.sample(dt, 1.);
            Motion::attach(&mut active, Some(&src));
            let m = active.as_mut().unwrap();
            m.sample(dt, 1.);
            assert_eq!(reference.time, m.time);
            for (a, b) in reference.visible.iter().zip(&m.visible) {
                assert_eq!(
                    (a.x, a.z, a.heading, a.odometer),
                    (b.x, b.z, b.heading, b.odometer)
                );
            }
        }
        assert!(reference.visible.iter().any(|a| a.odometer > 0.4));
        Motion::attach(&mut active, None);
        assert!(active.is_none());
    }
}

impl Motion {
    pub fn new(template: Arc<TrafficSim>) -> Self {
        let mut sim = (*template).clone();
        let previous = sim.poses().copied().collect::<Vec<_>>();
        let time = sim.time();
        // Keep the next tick in hand so even the first 60 Hz display
        // update advances by half a step without a startup freeze.
        sim.advance(TICK, |_| {});
        Self {
            template,
            sim,
            visible: previous.clone(),
            previous,
            time,
            sampled: false,
        }
    }

    pub fn sample(&mut self, dt: f32, grip: f32) {
        if dt <= 0. && self.sampled {
            return;
        }
        self.sim.set_grip(grip);
        let alpha = self.sim.advance(dt, |sim| {
            self.previous.clear();
            self.previous.extend(sim.poses().copied());
        });
        for ((out, a), b) in self
            .visible
            .iter_mut()
            .zip(&self.previous)
            .zip(self.sim.poses())
        {
            *out = a.interpolate(*b, alpha);
        }
        self.time = (self.sim.time() - TICK * (1. - alpha)).rem_euclid(CYCLE_SECONDS);
        self.sampled = true;
    }

    pub fn attach(motion: &mut Option<Self>, template: Option<&Arc<TrafficSim>>) {
        if let Some(src) = template {
            if !motion
                .as_ref()
                .is_some_and(|m| Arc::ptr_eq(src, &m.template))
            {
                *motion = Some(Self::new(src.clone()));
            }
        } else {
            *motion = None;
        }
    }
}
