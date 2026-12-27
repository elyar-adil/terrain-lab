//! CPU counterparts to the environment shader. Direct and diffuse light,
//! horizon and surface absorption are evaluated in linear colour space.
use super::{V, hash, mul, street::noise};
use crate::environment::{
    Environment, Season,
    lights::{Cells, Lamp, Optic},
};
use city_scene::mesh::SceneGeometry;

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

#[derive(Clone, Copy)]
pub(super) struct Sky {
    pub env: Environment,
    sun: V,
    day: f32,
    mist: f32,
    overcast: f32,
    pub power: f32,
    pub lamps: f32,
    pub solar: V,
}

impl Sky {
    pub fn new(sun: V, env: Environment) -> Self {
        let h = sun.y;
        let day = smooth(-0.155, 0.105, h);
        let mist = smooth(0.0009, 0.011, env.extinction());
        let overcast = mist.max(smooth(0.34, 0.96, env.clouds()));
        let power = 0.036 + 0.964 * day * (0.70 + 0.30 * smooth(-0.02, 0.35, h));
        let lamps = 1. - smooth(-0.08, 0.03, h);
        let direct = smooth(-0.005, 0.13, h) * (1. - 0.975 * overcast);
        let solar =
            V::new(1.9, 0.77, 0.25).lerp(V::new(2.17, 2.06, 1.94), smooth(0.025, 0.44, h)) * direct;
        Self {
            env,
            sun,
            day,
            mist,
            overcast,
            power,
            lamps,
            solar,
        }
    }
    pub fn horizon(self, d: V) -> V {
        let mu = d.dot(self.sun).clamp(-1., 1.);
        let t = smooth(0., 0.29, self.sun.y);
        let dusk = V::new(0.38, 0.35, 0.51).lerp(V::new(1.8, 0.74, 0.28), (0.5 + 0.5 * mu).powi(3));
        let clear = dusk.lerp(V::new(0.93, 1.54, 2.48), t);
        let stratus = V::new(0.30, 0.29, 0.29).lerp(V::new(0.72, 0.81, 0.91), t);
        let glow = V::new(0.022, 0.026, 0.045).lerp(V::new(0.055, 0.046, 0.049), self.env.clouds());
        glow.lerp(clear.lerp(stratus, self.overcast), self.day)
    }
    pub fn radiance(self, d: V) -> V {
        if d.y < 0. {
            return V::new(0.061, 0.058, 0.053) * self.power;
        }
        let mu = d.dot(self.sun).clamp(-1., 1.);
        let aerosol =
            (0.74 * self.env.clouds()).max(smooth(0.00013, 0.0015, self.env.extinction()));
        let haze = (-(d.y * (10.8 - 5.9 * aerosol)).powf(1.92 - 0.92 * aerosol)).exp();
        let mut air = V::new(0.007, 0.189, 2.57) * (0.98 + 0.38 * mu * mu)
            + V::new(0.002, 0.949, 1.23) * (-3.2 * d.y).exp();
        let red = 0.048 + 0.162 * smooth(0.05, 0.7, aerosol);
        air = air.lerp(V::new(red, 0.48, 1.06), 0.74 * aerosol);
        air = V::new(0.15, 0.19, 0.38).lerp(air, smooth(0.025, 0.44, self.sun.y));
        air = air.lerp(V::new(0.34, 0.41, 0.52), self.overcast);
        air = V::new(0.002, 0.005, 0.014).lerp(air, self.day);
        air = air.lerp(self.horizon(d), haze.max(self.mist));
        let lobe = (0.012 + 0.02 * aerosol) / (1.51 - 1.49 * mu).max(0.014).powf(1.5);
        air + self.solar * (0.5 * lobe + 75. * smooth(0.999975, 0.999998, mu))
    }
    pub fn display(self, d: V, exposure: f32) -> V {
        let c = self.radiance(d) * exposure;
        let mut rgb = super::lighting::display(c);
        let clear = smooth(1.6, 3.2, c.z / c.y.max(0.001)) * smooth(2., 4., c.z * 1.40);
        rgb.z += 0.74 * clear * rgb.z * (1. - rgb.z / 255.);
        rgb
    }
    // The normalised diffuse irradiance deliberately excludes the tiny
    // solar disc, already sampled explicitly by the shadow pass.
    pub fn ambient(self, d: V) -> V {
        let clear = if d.y < 0. {
            V::new(0.065, 0.061, 0.049)
        } else {
            V::new(0.48, 0.55, 0.67).lerp(V::new(0.26, 0.36, 0.52), d.y.sqrt())
        };
        let cloud = V::new(0.61, 0.68, 0.76) * (0.76 + 0.36 * d.y);
        let night_tint = V::new(0.61, 0.75, 1.).lerp(V::new(1., 1., 1.), self.day);
        mul(clear.lerp(cloud, self.overcast), night_tint) * self.power
    }
    pub fn window(self, p: V, n: V, uv: V) -> V {
        if self.lamps <= 0. {
            return V::default();
        }
        let face = (0.5 * p.dot(n)).round();
        let x = (uv.x / 2.65).floor() + face;
        let y = uv.y.floor() + uv.z.round();
        if hash(x, y) > 0.36 {
            return V::default();
        }
        let colour = V::new(1., 0.48, 0.19).lerp(V::new(1., 0.84, 0.58), hash(x + 7., y + 3.));
        colour * (self.lamps * (0.073 + 0.55 * hash(y + 3., x + 5.).powi(2)))
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Cover {
    #[default]
    None,
    Road,
    Walk,
    Canopy,
    Deciduous,
    Grass,
    Roof,
}

impl Cover {
    pub fn material(mat: &str) -> Self {
        match mat {
            "sidewalk" | "parcel.paving" | "block.ground" | "kerb" | "tactile.guide"
            | "tactile.warn" | "bridge.stone" | "bridge.concrete" => Self::Walk,
            "tuft" | "median.plant" | "parcel.green" | "flowers/pink" | "flowers/red"
            | "flowers/yellow" | "hinterland" | "hedge" | "hedge.clipped" => Self::Grass,
            "roof" | "roof.tile" | "roof.terracotta" | "garden.stone" => Self::Roof,
            m if m.starts_with("asphalt") || m.starts_with("marking.") => Self::Road,
            m if m.ends_with("#leaf") || m.ends_with("#mass") => {
                if mat
                    .strip_prefix("tree/")
                    .and_then(|s| s.split('/').next())
                    .and_then(city_scene::species::by_key)
                    .is_some_and(|s| !s.evergreen && !s.canopy.is_plant_form())
                {
                    Self::Deciduous
                } else {
                    Self::Canopy
                }
            }
            _ => Self::None,
        }
    }

    /// Returns display-space albedo and the fraction with a reflecting film.
    pub fn albedo(self, mut c: V, p: V, n: V, env: Environment) -> (V, f32) {
        if self == Self::None {
            return (c, 0.);
        }
        if self == Self::Deciduous && env.season != Season::Summer {
            let t = 0.64 * noise(0.14 * p.x, 0.14 * p.z)
                + 0.36 * noise(1.35 * p.x - 0.55 * p.y, 1.35 * p.z - 0.55 * p.y);
            if env.season == Season::Spring {
                c = mul(
                    c,
                    V::new(0.93, 1.01, 0.84).lerp(V::new(1.43, 1.21, 0.88), t),
                );
            } else {
                let value = c.dot(V::new(0.31, 0.68, 0.01)).clamp(10., 210.);
                let tint =
                    V::new(1.46, 0.54, 0.21).lerp(V::new(1.82, 1.51, 0.35), smooth(0.26, 0.84, t));
                c = c.lerp(tint * value, smooth(0.14, 0.51, t));
            }
        } else if self == Self::Grass {
            let autumn = match env.season {
                Season::Autumn => 0.38,
                Season::Winter => 0.86,
                _ => 0.,
            };
            if env.season == Season::Spring {
                c = mul(c, V::new(0.98, 1.09, 0.92));
            }
            c = c.lerp(
                V::new(0.96, 0.80, 0.54) * c.dot(V::new(0.42, 0.71, 0.12)),
                autumn * smooth(0.95, 1.12, c.y / c.x.max(0.1)),
            );
        }
        if n.y < 0.2 || (env.snow_cover == 0. && env.film() == 0.) {
            return (c, 0.);
        }
        let coarse = noise(0.28 * p.x, 0.28 * p.z);
        let flecks = noise(3.9 * p.x, 3.9 * p.z);
        let fine = noise(31. * p.x, 31. * p.z);
        let uneven = 0.56 * coarse + 0.29 * flecks + 0.15 * fine;
        let slope = smooth(0.25, 0.93, n.y);
        let clearing = match self {
            Self::Road => 0.425,
            Self::Walk => 0.21,
            _ => 0.,
        };
        let depth = env.snow_cover * (1.25 - clearing) * (0.41 + 0.59 * slope);
        let settled = smooth(0.10, 0.41, depth - 0.73 * uneven) * (0.34 + 0.66 * slope);
        let mut snow = V::new(209., 222., 237.) * (0.90 + 0.18 * flecks + 0.08 * (fine - 0.5));
        if clearing > 0. {
            snow = snow * (0.78 + 0.17 * coarse)
        }
        c = c.lerp(snow, settled);
        let wet = env.film() * (1. - settled);
        let absorption = match self {
            Self::Road => 0.28,
            Self::Walk => 0.20,
            _ => 0.13,
        };
        c = c * (1. - wet * absorption * (0.74 + 0.46 * flecks));
        let film = if clearing > 0. {
            wet * slope * (0.14 + 0.74 * smooth(0.19, 0.44, wet - 0.95 * uneven))
        } else {
            0.
        };
        (c, film)
    }
}

pub(super) struct StreetLights {
    cells: Cells,
    lamps: Vec<Lamp>,
}
impl StreetLights {
    pub fn gather(g: &SceneGeometry, anchor: [f32; 3]) -> Self {
        let lamps = Lamp::collect(g);
        let mut cells = Cells::new(anchor);
        for (i, l) in lamps.iter().enumerate() {
            cells.add(l.position, l.radius, i as u32);
        }
        Self { cells, lamps }
    }
    pub fn illuminate(&self, p: V, n: V, eye: V, colour: V, gloss: f32) -> V {
        let reflection = n * (2. * n.dot(eye)) - eye;
        let mut lit = V::default();
        for &id in self.cells.cell(p) {
            if id == 0 {
                break;
            }
            let lamp = self.lamps[(id - 1) as usize];
            let l = lamp.position - p;
            let d2 = l.dot(l);
            let r = d2 / (lamp.radius * lamp.radius);
            if r >= 1. || d2 < 0.0001 {
                continue;
            }
            let dir = l / d2.sqrt();
            let flux = match lamp.optic {
                Optic::Globe if (-4.0..7.5).contains(&l.y) => {
                    V::new(1., 0.68, 0.39) * (12. * smooth(-4., 2., l.y) / (d2 + 5.))
                }
                Optic::Road if (0.0..15.0).contains(&l.y) => {
                    V::new(1., 0.83, 0.61) * (85. * smooth(0.04, 0.44, dir.y) / (d2 + 5.))
                }
                Optic::Spot(axis) => {
                    V::new(1., 0.81, 0.56) * (45. * smooth(0.69, 0.92, -dir.dot(axis)) / (d2 + 4.))
                }
                _ => continue,
            };
            let specular = gloss * dir.dot(reflection).max(0.).powi(43);
            let diffuse = colour * dir.dot(n).max(0.);
            lit = lit
                + mul(flux, diffuse + V::new(specular, specular, specular))
                    * (1. - smooth(0.49, 1., r));
        }
        lit
    }
}

#[cfg(test)]
mod tests {
    use super::super::UP;
    use super::*;
    #[test]
    fn sun_below_horizon_does_not_light_undersides() {
        let s = Sky::new(V::new(0.8, -0.6, 0.), Environment::default());
        assert_eq!(s.solar, V::default());
        assert_eq!(s.lamps, 1.);
        assert!(s.radiance(UP).length() < 0.04);
        assert!(s.radiance(UP).is_finite());
    }
    #[test]
    fn precipitation_retains_paint_and_does_not_cover_cars() {
        let env = Environment {
            snow_cover: 1.,
            wetness: 0.3,
            ..Default::default()
        };
        let c = V::new(60., 70., 80.);
        let p = V::new(6.1, 0.1, -3.2);
        assert_eq!(Cover::None.albedo(c, p, UP, env), (c, 0.));
        assert_eq!(Cover::Walk.albedo(c, p, -UP, env), (c, 0.));
        assert!(Cover::Roof.albedo(c, p, UP, env).0.y > c.y + 65.);
        assert!(Cover::Road.albedo(c, p, UP, env).0.y < Cover::Roof.albedo(c, p, UP, env).0.y);
    }
    #[test]
    fn garden_optics_illuminate_only_the_forward_cone() {
        let mut lights = StreetLights {
            cells: Cells::new([0.; 3]),
            lamps: vec![Lamp {
                position: V::default(),
                radius: 13.,
                optic: Optic::Spot(UP),
            }],
        };
        lights.cells.add(V::default(), 13., 0);
        let shade = |p: V, n: V| lights.illuminate(p, n, n, V::new(1., 1., 1.), 0.);
        assert!(shade(UP * 3., -UP).length() > 1.);
        assert_eq!(shade(UP * (-3.), UP), V::default());
        assert_eq!(shade(UP * 14., -UP), V::default());
    }
}
