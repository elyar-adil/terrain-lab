//! Shared camera environment. Weather, residual surface water and settled
//! snow are independent so the same scene can also depict a clearing sky.
use crate::Result;
use serde::{Deserialize, Serialize};
pub mod lights;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Season {
    Spring,
    #[default]
    Summer,
    Autumn,
    Winter,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct Environment {
    pub season: Season,
    pub cloud_cover: f32,
    pub visibility_metres: f32,
    pub rain: f32,
    pub snow: f32,
    pub snow_cover: f32,
    pub wetness: f32,
}

impl Default for Environment {
    fn default() -> Self {
        Self {
            season: Season::Summer,
            cloud_cover: 0.32,
            visibility_metres: 15000.,
            rain: 0.,
            snow: 0.,
            snow_cover: 0.,
            wetness: 0.,
        }
    }
}

impl Environment {
    pub fn validate(self) -> Result<()> {
        if !(80.0..=100_000.).contains(&self.visibility_metres) {
            return Err("environment.visibilityMetres must be in 80..100000".into());
        }
        for (name, x) in [
            ("cloudCover", self.cloud_cover),
            ("rain", self.rain),
            ("snow", self.snow),
            ("snowCover", self.snow_cover),
            ("wetness", self.wetness),
        ] {
            if !(0.0..=1.).contains(&x) {
                return Err(format!("environment.{name} must be in 0..1").into());
            }
        }
        Ok(())
    }

    pub fn clouds(self) -> f32 {
        self.cloud_cover.max(self.rain.max(self.snow).sqrt() * 0.92)
    }

    pub fn film(self) -> f32 {
        self.wetness.max(self.rain.sqrt())
    }

    /// Contrast of a dark object at the specified visibility range falls
    /// to 2 percent. Falling snow and rain add their own extinction.
    pub fn extinction(self) -> f32 {
        3.912 / self.visibility_metres + self.rain * 0.002 + self.snow * 0.0045
    }

    #[cfg(feature = "gui")]
    pub fn grip(self) -> f32 {
        (1. - 0.8 * self.snow_cover - 0.28 * self.film() - 0.14 * self.snow).max(0.38)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::View;
    use serde_json::json;

    #[test]
    fn daylight_legacy_and_night_round_trip() {
        let mut input = json!({
            "eye":[10,1.5,0], "target":[30,2,0], "sun":[0.3,1,0.4],
            "width":1280, "height":720, "fov":49, "radius":180
        });
        let old: View = serde_json::from_value(input.clone()).unwrap();
        old.validate().unwrap();
        assert_eq!(old.environment, Environment::default());
        assert_eq!(old.render_scale, 0.);
        input["renderScale"] = json!(0.75);
        assert!(
            serde_json::from_value::<View>(input.clone())
                .unwrap()
                .validate()
                .is_err()
        );
        input["renderScale"] = json!(1.5);
        input["sun"][1] = json!(-0.5);
        input["environment"] = json!({"season":"winter","snow":0.35,"snowCover":0.6});
        let view: View = serde_json::from_value(input).unwrap();
        view.validate().unwrap();
        let restored: View = serde_json::from_slice(&serde_json::to_vec(&view).unwrap()).unwrap();
        assert_eq!(restored.sun, view.sun);
        assert_eq!(restored.environment, view.environment);
        assert_eq!(restored.environment.season, Season::Winter);
        assert_eq!(restored.render_scale, 1.5);
    }

    #[test]
    fn reject_typos_and_bad_ranges() {
        for input in [
            json!({"snow":1.01}),
            json!({"visibilityMetres":0}),
            json!({"rain":-0.2}),
        ] {
            assert!(
                serde_json::from_value::<Environment>(input)
                    .unwrap()
                    .validate()
                    .is_err()
            );
        }
        for input in [json!({"fog":1}), json!({"season":"december"})] {
            assert!(serde_json::from_value::<Environment>(input).is_err());
        }
    }

    #[test]
    fn rain_leaves_the_surface_wet_and_reduces_contrast() {
        let dry = Environment::default();
        let rain = Environment { rain: 0.55, ..dry };
        let clearing = Environment {
            wetness: rain.film(),
            ..dry
        };
        assert!(rain.clouds() > dry.clouds());
        assert!(rain.extinction() > dry.extinction());
        assert_eq!(clearing.film(), rain.film());
        assert_eq!(clearing.extinction(), dry.extinction());
        #[cfg(feature = "gui")]
        assert!(rain.grip() < dry.grip());
    }
}
