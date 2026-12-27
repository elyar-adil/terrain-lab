//! A continuous, indexed shot. Coordinates are city-local metres. No reference
//! image is read by the renderer, including in the interactive player.
use super::*;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Track {
    pub name: String,
    pub fps: f64,
    pub view: View,
    pub source_frames: Option<u32>,
    pub keys: Vec<Key>,
    // Metadata is opaque here. Only the separate evaluator reads annotations.
    #[serde(default, rename = "annotations")]
    _annotations: Vec<Value>,
    #[serde(default, rename = "exclude")]
    _exclude: Vec<Value>,
    #[serde(default, rename = "calibration")]
    _calibration: Value,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Key {
    frame: u32,
    eye: [f32; 3],
    target: [f32; 3],
    roll_degrees: Option<f32>,
}

impl Track {
    pub fn read(data: &[u8]) -> Result<Self> {
        let t: Self = serde_json::from_slice(data)?;
        if t.name.trim().is_empty()
            || !(1.0..=240.).contains(&t.fps)
            || t.keys.is_empty()
            || t.keys.windows(2).any(|k| k[0].frame >= k[1].frame)
            || t.source_frames.is_some_and(|n| t.last() >= n)
        {
            return Err(
                "track needs a name, fps in 1..240 and strictly increasing source frame numbers"
                    .into(),
            );
        }
        t.view.validate()?;
        for k in &t.keys {
            let mut v = t.view;
            t.pose(&mut v, k.frame as f64);
            v.validate()?;
        }
        Ok(t)
    }
    pub fn first(&self) -> u32 {
        self.keys[0].frame
    }
    pub fn last(&self) -> u32 {
        self.keys[self.keys.len() - 1].frame
    }
    pub fn initial(&self) -> View {
        let mut v = self.view;
        self.pose(&mut v, self.first() as f64);
        v
    }

    // Cubic Hermite with nonuniform time intervals, in video frames. A
    // one-sided secant at either end avoids speeding up from a fake stop.
    pub fn pose(&self, v: &mut View, frame: f64) {
        let n = self.keys.len();
        let j = self.keys.partition_point(|k| (k.frame as f64) < frame);
        let a = j.saturating_sub(1);
        let b = j.min(n - 1);
        let k = &self.keys;
        let get = |f: &dyn Fn(&Key) -> f32| {
            if a == b || k[b].frame as f64 == frame {
                return f(&k[b]);
            }
            let dt = (k[b].frame - k[a].frame) as f32;
            let t = (frame - k[a].frame as f64) as f32 / dt;
            let p = a.saturating_sub(1);
            let q = (b + 1).min(n - 1);
            let (x, y) = (f(&k[a]), f(&k[b]));
            let s = (y - f(&k[p])) * dt / (k[b].frame - k[p].frame) as f32;
            let e = (f(&k[q]) - x) * dt / (k[q].frame - k[a].frame) as f32;
            let u = 1. - t;
            x + (y - x) * (3. - 2. * t) * t * t + (s * u - e * t) * t * u
        };
        for i in 0..3 {
            v.eye[i] = get(&|k| k.eye[i]);
            v.target[i] = get(&|k| k.target[i]);
        }
        if (v.eye[0] - v.target[0]).hypot(v.eye[2] - v.target[2]) < 0.01 {
            // A coincident sight line can occur on a 180 degree reversal.
            for i in 0..3 {
                v.target[i] = v.eye[i] + (k[a].target[i] - k[a].eye[i]);
            }
        }
        let roll = |k: &Key| k.roll_degrees.unwrap_or(self.view.lens.roll_degrees);
        let base = roll(&k[a]);
        let angle = get(&|k| (roll(k) - base + 180.).rem_euclid(360.) - 180.);
        v.lens.roll_degrees = (base + angle + 180.).rem_euclid(360.) - 180.;
    }
}

pub(super) struct Playback {
    pub track: Arc<Track>,
    pub frame: f64,
}

impl Playback {
    pub fn new(track: Arc<Track>) -> Self {
        Self {
            frame: track.first() as f64,
            track,
        }
    }
    pub fn advance(&mut self, view: &mut View, dt: f32) -> f32 {
        let from = self.frame;
        self.frame = (from + dt as f64 * self.track.fps).min(self.track.last() as f64);
        self.track.pose(view, self.frame);
        ((self.frame - from) / self.track.fps) as f32
    }
}

#[cfg(test)]
mod traffic_check;

#[cfg(test)]
mod tests {
    use super::*;
    fn basic() -> Value {
        json!({
            "name":"camera","fps":30, "sourceFrames":500,
            "view":{"width":1280,"height":720,"fov":51,"radius":300,
                "eye":[0,2,0],"target":[20,2,0],"sun":[1,1,1]},
            "keys":[{"frame":12,"eye":[0,2,0],"target":[20,2,0]},
                    {"frame":15,"eye":[1,2,0],"target":[21,2,0]},
                    {"frame":27,"eye":[5,2,0],"target":[25,2,0]}]
        })
    }
    #[test]
    fn viewport_resumes_after_focus_and_drag_releases_the_track() {
        use egui::{Event, PointerButton, pos2};
        let ctx = egui::Context::default();
        let mut app = Studio::empty(&ctx, String::new());
        let track = Arc::new(Track::read(&serde_json::to_vec(&basic()).unwrap()).unwrap());
        app.view = track.initial();
        app.scene = Some((
            app.view,
            Arc::new(city_scene::scene::NativeScene::default()),
        ));
        app.playback = Some(Playback::new(track));
        app.dialog = false;
        let step = |app: &mut Studio, focused, events| {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(pos2(0., 0.), vec2(960., 640.))),
                focused,
                events,
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| app.viewport(ui));
            });
        };
        step(&mut app, false, vec![]);
        assert_eq!(app.playback.as_ref().unwrap().frame, 12.);
        step(&mut app, true, vec![]);
        let advanced = app.playback.as_ref().unwrap().frame;
        assert!(advanced > 12. && app.view.eye[0] > 0.);
        step(&mut app, false, vec![]);
        assert_eq!(app.playback.as_ref().unwrap().frame, advanced);
        app.toggle_playback();
        step(&mut app, true, vec![]);
        assert_eq!(app.playback.as_ref().unwrap().frame, advanced);
        let pos = pos2(320., 310.);
        step(&mut app, true, vec![Event::PointerMoved(pos)]);
        step(
            &mut app,
            true,
            vec![Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed: true,
                modifiers: Default::default(),
            }],
        );
        let target = app.view.target;
        step(
            &mut app,
            true,
            vec![Event::PointerMoved(pos + vec2(80., 10.))],
        );
        assert!(app.playback.is_none());
        assert_ne!(app.view.target, target);
    }
    #[test]
    fn continuous_player_and_indexed_capture_share_a_clock() {
        let t = Arc::new(Track::read(&serde_json::to_vec(&basic()).unwrap()).unwrap());
        let mut v = t.initial();
        let mut play = Playback::new(t.clone());
        for i in 0..30 {
            let mut indexed = t.view;
            t.pose(&mut indexed, 12. + i as f64 * 0.5);
            assert!((v.eye[0] - i as f32 / 6.).abs() < 0.00001);
            assert!((v.eye[0] - indexed.eye[0]).abs() < 0.00001);
            play.advance(&mut v, 1. / 60.);
        }
        assert_eq!(play.frame, 27.);
        assert_eq!(v.eye, [5., 2., 0.]);
        assert_eq!(play.advance(&mut v, 1.), 0.);
    }

    #[test]
    fn rejects_invalid_time_bases_and_duplicate_frames() {
        for (field, num) in [("fps", 0), ("sourceFrames", 27), ("fps", 242)] {
            let mut j = basic();
            j[field] = json!(num);
            assert!(Track::read(&serde_json::to_vec(&j).unwrap()).is_err());
        }
        let mut j = basic();
        j["keys"][1]["frame"] = json!(12);
        assert!(Track::read(&serde_json::to_vec(&j).unwrap()).is_err());
    }
}
