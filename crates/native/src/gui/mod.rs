//! Native viewport for the same world files and render pipeline as the CLI.
mod camera;
mod panels;
mod select;
mod track;
use edit::Edit;
use select::Selection;
use track::{Playback, Track};
mod live;
mod worker;
use super::*;
use eframe::egui::{self, Align, Color32 as C, Frame, RichText as Text, Stroke, Ui, vec2};
#[cfg(any(windows, target_os = "linux"))]
pub(crate) use live::capture::{capture, capture_track};
use std::{
    path::PathBuf,
    sync::{
        Arc,
        mpsc::{Receiver, Sender},
    },
    time::{SystemTime, UNIX_EPOCH},
};
use worker::{Event, FrameMode, Job, World};

const GREEN: C = C::from_rgb(95, 224, 203);
const BG: C = C::from_rgb(15, 19, 25);
const PANEL: C = C::from_rgb(24, 30, 39);
const MUTED: C = C::from_rgb(154, 172, 191);
const TEXT: C = C::from_rgb(229, 233, 235);

pub fn run(args: &[String]) -> Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1320., 850.])
            .with_min_inner_size([900., 620.]),
        ..Default::default()
    };
    let files = args.to_vec();
    eframe::run_native(
        "Terrain Lab  /  原生城市工作台",
        options,
        Box::new(move |cc| Ok(Box::new(Studio::new(&cc.egui_ctx, &files)))),
    )
    .map_err(|e| e.to_string().into())
}

fn unique_dir(base: &str) -> Result<PathBuf> {
    let p = PathBuf::from(base);
    fs::create_dir_all(&p)?;
    Ok(p.join(format!(
        "scene-{}",
        SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis()
    )))
}

struct Studio {
    send: Sender<Job>,
    events: Receiver<Event>,
    world: Option<Arc<World>>,
    view: View,
    live: live::Live,
    fallback: bool,
    scene: Option<(View, Arc<city_scene::scene::NativeScene>)>,
    texture: Option<egui::TextureHandle>,
    selection: Option<Selection>,
    draft: Option<Edit>,
    edits: Vec<Edit>,
    redo: Vec<Edit>,
    export: Option<Receiver<std::result::Result<PathBuf, String>>>,
    tab: usize,
    playing: bool,
    playback: Option<Playback>,
    clean: bool,
    fps: f32,
    notice: Option<String>,
    capture_on_ready: bool,
    id: u64,
    busy: bool,
    pending: Option<Job>,
    loading: bool,

    status: String,
    error: bool,
    mode: usize,
    dialog: bool,
    profile: usize,
    seed: u32,
    path: String,
}
impl Studio {
    fn new(ctx: &egui::Context, args: &[String]) -> Self {
        let path = args
            .first()
            .cloned()
            .unwrap_or_else(|| "district/city.json".into());
        let mut s = Self::empty(ctx, path);
        if !args.is_empty() || Path::new(&s.path).is_file() {
            s.start(Job::Open(
                s.path.clone().into(),
                args.get(1).map(Into::into),
            ));
        }
        s
    }
    fn empty(ctx: &egui::Context, path: String) -> Self {
        let mut fonts = egui::FontDefinitions::default();
        let data = egui::FontData::from_static(include_bytes!("../../assets/ui.otf"));
        fonts.font_data.insert("ui".into(), Arc::new(data));
        for family in fonts.families.values_mut() {
            family.push("ui".into())
        }
        ctx.set_fonts(fonts);
        ctx.style_mut(|s| {
            s.visuals = egui::Visuals::dark();
            s.visuals.panel_fill = PANEL;
            s.visuals.window_fill = PANEL;
            s.visuals.override_text_color = Some(TEXT);
            s.visuals.selection.bg_fill = C::from_rgb(37, 84, 84);
            s.visuals.widgets.inactive.bg_fill = C::from_rgb(41, 51, 64);
            s.visuals.widgets.inactive.weak_bg_fill = C::from_rgb(41, 51, 64);
            s.visuals.widgets.active.bg_fill = C::from_rgb(45, 104, 104);
            s.visuals.hyperlink_color = GREEN;
            s.visuals.slider_trailing_fill = true;
            s.visuals.widgets.noninteractive.bg_stroke =
                Stroke::new(1_f32, C::from_rgb(52, 59, 63));
            s.spacing.item_spacing = vec2(7., 8.);
            s.spacing.button_padding = vec2(10., 7.);
            s.spacing.slider_width = 117.;
            s.text_styles
                .insert(egui::TextStyle::Body, egui::FontId::proportional(14.));
            s.text_styles
                .insert(egui::TextStyle::Button, egui::FontId::proportional(14.));
        });
        let (send, events) = worker::spawn(ctx.clone());
        Self {
            send,
            events,
            world: None,
            view: View {
                lens: Default::default(),
                environment: Default::default(),
                render_scale: 0.,
                exposure: 0.,
                bounces: 2,
                samples: 1,
                eye: [0., 1.8, 0.],
                target: [32., 3., 0.],
                sun: [-0.6, 0.7, 0.45],
                width: 1280,
                height: 720,
                radius: 180.,
                fov: 54.,
            },
            live: Default::default(),
            fallback: false,
            scene: None,
            texture: None,
            selection: None,
            draft: None,
            edits: vec![],
            redo: vec![],
            export: None,
            tab: 0,
            playing: true,
            playback: None,
            clean: false,
            fps: 0.,
            notice: None,
            capture_on_ready: std::env::var_os("TERRAIN_CAPTURE_WINDOW").as_deref()
                == Some(std::ffi::OsStr::new("1")),
            id: 0,
            busy: false,
            pending: None,
            loading: false,

            status: "打开城市或生成一个新世界".into(),
            error: false,
            mode: 3,
            dialog: true,
            profile: 0,
            seed: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .subsec_nanos(),
            path,
        }
    }
    fn animating(&self, ctx: &egui::Context) -> bool {
        self.playing && !self.dialog && !self.fallback && ctx.input(|i| i.focused)
    }
    fn toggle_playback(&mut self) {
        self.playing = !self.playing;
        if self.playing
            && let Some(p) = &mut self.playback
            && p.frame >= p.track.last() as f64
        {
            p.frame = p.track.first() as f64;
            self.view = p.track.initial();
            self.live.restart();
            self.request(FrameMode::Live);
        }
    }
    fn start(&mut self, job: Job) {
        self.loading = matches!(job, Job::Open(..) | Job::Generate(..));
        self.dialog = false;
        self.status = match job {
            Job::Generate(..) => "正在生成地形和城市",
            Job::Open(..) => "正在载入城市",
            Job::Revise(..) => "正在重建街区",
            _ => "正在更新取景",
        }
        .into();
        self.busy = true;
        self.error = false;
        if self.send.send(job).is_err() {
            self.fail("渲染线程已停止".into())
        }
    }
    fn fail(&mut self, s: String) {
        self.status = s;
        self.error = true;
        self.busy = false;
        self.loading = false;
        self.pending = None;
    }
    fn request(&mut self, mode: FrameMode) {
        self.id += 1;

        let mode = if self.fallback && mode == FrameMode::Live {
            FrameMode::Preview
        } else {
            mode
        };
        if mode == FrameMode::Live {
            self.texture = None;

            if let Some((a, _)) = &self.scene
                && a.radius == self.view.radius
                && (a.target[0] - self.view.target[0]).hypot(a.target[2] - self.view.target[2])
                    <= a.radius * 0.24
            {
                self.pending = None;
                self.status = "OpenGL".into();
                return;
            }
        }
        let job = Job::Frame(self.id, self.view, mode);
        if self.busy {
            self.pending = Some(job);
            return;
        }
        self.start(job)
    }
    fn poll(&mut self, ctx: &egui::Context) {
        while let Ok(event) = self.events.try_recv() {
            self.busy = false;
            self.loading = false;
            match event {
                Event::Error(message) => {
                    if self.world.is_none() {
                        self.dialog = true;
                    }
                    let pending = self.pending.take();
                    self.fail(message.clone());
                    if let Some(job) = pending {
                        self.start(job);
                        self.notice = Some(message)
                    }
                }
                Event::Revised(w, edits, v, scene) => {
                    if edits.len() < self.edits.len() {
                        self.redo.push(self.edits.last().unwrap().clone());
                    } else if self.redo.last() == edits.last() {
                        self.redo.pop();
                    } else {
                        self.redo.clear();
                    }
                    self.edits = edits;
                    self.world = Some(w);
                    self.scene = Some((v, scene));
                    self.texture = None;
                    self.pending = None;
                    self.select(self.selection);
                    self.request(FrameMode::Live);
                }
                Event::Ready(w) => {
                    self.playback = w.track.clone().map(Playback::new);
                    if self.playback.is_some() {
                        self.playing = true;
                    }
                    self.edits.clear();
                    self.redo.clear();
                    self.selection = None;
                    self.draft = None;
                    self.tab = 0;
                    self.path = w.path.display().to_string();
                    self.view = w.view;
                    self.mode = 3;
                    self.world = Some(w);
                    self.texture = None;
                    self.scene = None;
                    self.request(FrameMode::Live);
                }
                Event::Scene(id, v, scene) => {
                    if id == self.id
                        || self.scene.is_none()
                        || matches!(self.pending, Some(Job::Frame(_, _, FrameMode::Live)))
                    {
                        self.scene = Some((v, scene));
                        self.texture = None;
                        if id == self.id {
                            self.view.eye = v.eye;
                        }
                        self.status = "OpenGL".into();
                    }
                    if let Some(job) = self.pending.take() {
                        self.start(job)
                    } else if self.fallback {
                        self.request(FrameMode::Preview)
                    }
                }
                Event::Image(id, v, img, sec) => {
                    if id != self.id {
                        if let Some(job) = self.pending.take() {
                            self.start(job)
                        }
                        continue;
                    }
                    let frame = egui::ColorImage::from_rgb(
                        [img.width() as usize, img.height() as usize],
                        img.as_raw(),
                    );
                    self.texture =
                        Some(ctx.load_texture("frame", frame, egui::TextureOptions::LINEAR));
                    self.view.eye = v.eye;
                    self.status = format!("CPU    {} × {}    {:.2} s", v.width, v.height, sec);
                    if let Some(job) = self.pending.take() {
                        self.start(job)
                    }
                }
            }
        }
    }
    fn focus(&mut self, p: [f32; 2], mode: usize) {
        if let Some(world) = &self.world {
            if camera::locate(&world.city, &mut self.view, p, mode) {
                self.playback = None;
                self.view.lens = Default::default();
                self.mode = mode;
                self.request(if mode == 0 {
                    FrameMode::Walk
                } else if mode == 1 {
                    FrameMode::Driver
                } else {
                    FrameMode::Live
                });
            } else {
                self.status = "附近没有可定位道路".into()
            }
        }
    }
    fn map(&mut self, ui: &mut Ui) {
        let Some(w) = &self.world else { return };
        let (rect, res) =
            ui.allocate_exact_size(vec2(ui.available_width(), 160.), egui::Sense::click());
        let paint = ui.painter_at(rect);
        paint.rect_filled(rect, 6., BG);
        let [x, _, z] = self.view.eye;
        let scale = rect.width() / 1250.;
        let project = |[a, b]: [f32; 2]| rect.center() + vec2(a - x, b - z) * scale;
        for r in &w.city.hd_roads {
            for seg in r.centreline.windows(2) {
                let p = project(w.city.frame.to_local(seg[0]));
                let q = project(w.city.frame.to_local(seg[1]));
                if rect.intersects(egui::Rect::from_two_pos(p, q)) {
                    paint.line_segment(
                        [p, q],
                        Stroke::new(
                            (r.width_metres * scale * 0.54).max(0.75),
                            C::from_rgb(74, 85, 93),
                        ),
                    );
                }
            }
        }
        let [tx, _, tz] = self.view.target;
        let d = vec2(tx - x, tz - z).normalized();
        let mid = rect.center();
        let left = vec2(-d.y, d.x);
        paint.add(egui::Shape::convex_polygon(
            vec![mid, mid + d * 43. + left * 25., mid + d * 43. - left * 25.],
            C::from_rgba_unmultiplied(95, 224, 203, 74),
            Stroke::NONE,
        ));
        paint.circle_filled(mid, 5., GREEN);
        paint.circle_stroke(mid, 8., Stroke::new(1_f32, GREEN));
        paint.text(
            rect.left_bottom() + vec2(8., -5.),
            egui::Align2::LEFT_BOTTOM,
            "100 m",
            egui::FontId::monospace(10.),
            TEXT,
        );
        paint.line_segment(
            [
                rect.left_bottom() + vec2(9., -19.),
                rect.left_bottom() + vec2(9. + scale * 100., -19.),
            ],
            Stroke::new(1.5_f32, TEXT),
        );
        if res.clicked()
            && let Some(pos) = res.interact_pointer_pos()
        {
            let v = (pos - mid) / scale;
            self.focus(
                [x + v.x, z + v.y],
                if self.mode == 3 { 0 } else { self.mode },
            )
        }
    }
    fn viewport(&mut self, ui: &mut Ui) {
        let rect = ui.available_rect_before_wrap();
        if self.texture.is_some() || self.scene.is_some() && !self.fallback {
            let area = if let Some(tex) = &self.texture {
                let size = tex.size_vec2();
                egui::Rect::from_center_size(
                    rect.center(),
                    size * (rect.width() / size.x).min(rect.height() / size.y),
                )
            } else if self.playback.is_some() {
                let size = vec2(self.view.width as f32, self.view.height as f32);
                egui::Rect::from_center_size(
                    rect.center(),
                    size * (rect.width() / size.x).min(rect.height() / size.y),
                )
            } else {
                // Preserve vertical field of view and export exactly the visible crop.
                self.view.height = (self.view.width as f32 * rect.height() / rect.width())
                    .round()
                    .clamp(64., 4096.) as u32;
                rect
            };
            let uv = egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1., 1.));
            let response = ui.allocate_rect(area, egui::Sense::click_and_drag());
            if !self.dialog && !self.loading && !ui.ctx().wants_keyboard_input() {
                let mut m = [0.; 3];
                let mut zoom = 0.;
                ui.input(|i| {
                    use egui::Key::*;
                    let key = |k| (i.key_down(k) && !i.modifiers.command) as i32 as f32;
                    let speed = if i.modifiers.shift { 26. } else { 5.5 };
                    m = [key(W) - key(S), key(D) - key(A), key(E) - key(Q)]
                        .map(|n| n * i.stable_dt.min(0.06) * speed);
                    if response.hovered() {
                        zoom = i.smooth_scroll_delta.y
                    }
                });
                if response.clicked()
                    && let Some(pos) = response.interact_pointer_pos()
                {
                    let item = select::Projection::new(self.view, area)
                        .pick(&self.world.as_ref().unwrap().city, pos);
                    self.select(item);
                    if item.is_some() {
                        self.clean = false;
                    }
                }
                let mut delta = response.drag_delta();
                if response.dragged_by(egui::PointerButton::Middle) {
                    let metres = 2. * self.view.eye[1] * (self.view.fov.to_radians() * 0.5).tan()
                        / area.height();
                    m[1] -= delta.x * metres;
                    m[0] += delta.y * metres;
                    delta = egui::Vec2::ZERO;
                }
                if zoom != 0. || delta != egui::Vec2::ZERO || m != [0.; 3] {
                    self.playback = None;
                    self.view.fov = (self.view.fov - zoom * 0.05).clamp(25., 95.);
                    camera::adjust(&mut self.view, delta, m);
                    self.request(FrameMode::Live);
                    ui.ctx().request_repaint();
                }
            }
            if let Some(tex) = &self.texture {
                ui.painter().image(tex.id(), area, uv, C::WHITE);
            } else if let Some((_, scene)) = &self.scene {
                let scene = scene.clone();
                let dt = ui.input(|i| i.unstable_dt).clamp(0.001, 0.1);
                let animate = self.animating(ui.ctx());
                let mut elapsed = if animate { dt } else { 0. };
                if animate && let Some(p) = &mut self.playback {
                    elapsed = p.advance(&mut self.view, dt);
                    if p.frame >= p.track.last() as f64 {
                        self.playing = false;
                    }
                    self.request(FrameMode::Live);
                }
                if animate {
                    ui.ctx().request_repaint();
                }
                self.fps += (1. / dt - self.fps) * (dt * 3.).min(1.);
                self.live.paint(ui, area, scene, self.view, elapsed);
                if !self.clean
                    && let Some(play) = &self.playback
                {
                    let label = format!(
                        "{}    {:06} / {:06}",
                        play.track.name,
                        play.frame.round() as u32,
                        play.track.last()
                    );
                    let r = egui::Rect::from_min_size(
                        area.left_top() + vec2(12., 12.),
                        vec2(330., 28.),
                    );
                    ui.painter().rect_filled(r, 5., BG.gamma_multiply(0.82));
                    ui.painter().text(
                        r.left_center() + vec2(10., 0.),
                        egui::Align2::LEFT_CENTER,
                        label,
                        egui::FontId::monospace(13.),
                        TEXT,
                    );
                    let span = (play.track.last() - play.track.first()).max(1) as f64;
                    let fraction = (play.frame - play.track.first() as f64) / span;
                    ui.painter().line_segment(
                        [
                            area.left_bottom(),
                            area.left_bottom() + vec2(area.width() * fraction as f32, 0.),
                        ],
                        Stroke::new(4., GREEN),
                    );
                }
            }
            if !self.clean
                && let Some(item) = self.selection
            {
                select::Projection::new(self.view, area).outline(
                    ui,
                    &self.world.as_ref().unwrap().city,
                    item,
                );
            }
        } else if self.busy {
            ui.centered_and_justified(|ui| {
                ui.label(Text::new(&self.status).size(19.).color(GREEN));
            });
        }
    }

    fn choose(&mut self, ctx: &egui::Context) {
        let mut open = self.dialog;
        egui::Window::new("城市项目")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, vec2(0., -20.))
            .default_width(435.)
            .show(ctx, |ui| {
                ui.set_min_width(405.);
                if self.error {
                    ui.colored_label(C::LIGHT_RED, &self.status);
                }
                ui.label("打开 city.json 或地图配置，也可以把文件拖入窗口");
                ui.horizontal(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut self.path).desired_width(303.));
                    if ui.button("打开").clicked() {
                        self.start(Job::Open(self.path.clone().into(), None))
                    }
                });
                ui.add_space(8.);
                ui.separator();
                ui.label(Text::new("生成新城市").size(17.).strong());
                ui.horizontal(|ui| {
                    for (i, label) in ["北京", "上海", "重庆", "奎屯"].iter().enumerate() {
                        ui.selectable_value(&mut self.profile, i, *label);
                    }
                });
                if self.profile == 3 {
                    ui.label("地图轮廓与程序补全，缺失层数和立面为估计值。");
                    ui.hyperlink_to(
                        "© OpenStreetMap contributors · ODbL 1.0",
                        "https://www.openstreetmap.org/copyright",
                    );
                } else {
                    ui.horizontal(|ui| {
                        ui.label("随机种子");
                        ui.add(egui::DragValue::new(&mut self.seed));
                        if ui.button("换一组").clicked() {
                            self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223)
                        }
                    });
                    ui.label(
                        Text::new("使用所选城市的风格生成独立街区，结果保存在 worlds 目录。")
                            .color(MUTED),
                    );
                }
                if ui
                    .add(
                        egui::Button::new(Text::new("开始生成").color(BG).strong())
                            .min_size(vec2(405., 38.))
                            .fill(GREEN),
                    )
                    .clicked()
                {
                    self.start(Job::Generate(self.profile, self.seed))
                }
            });
        self.dialog &= open || self.world.is_none();
    }
}

impl eframe::App for Studio {
    fn on_exit(&mut self, gl: Option<&eframe::glow::Context>) {
        if let Some(g) = gl {
            self.live.destroy(g)
        }
    }
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll(ctx);
        // Read the application's completed framebuffer, including the live
        // OpenGL callback. A composited desktop grab can be blank on Windows.
        let captured = ctx.input(|i| {
            i.events.iter().find_map(|event| match event {
                egui::Event::Screenshot { image, .. } => Some(image.clone()),
                _ => None,
            })
        });
        if let Some(frame) = captured {
            let save = || -> Result<PathBuf> {
                let dir = unique_dir("render-out")?;
                fs::create_dir(&dir)?;
                let path = dir.join("window.png");
                let pixels: Vec<u8> = frame
                    .pixels
                    .iter()
                    .flat_map(|p| [p.r(), p.g(), p.b()])
                    .collect();
                image::save_buffer(
                    &path,
                    &pixels,
                    frame.width() as u32,
                    frame.height() as u32,
                    image::ColorType::Rgb8,
                )?;
                Ok(path)
            };
            self.notice = Some(match save() {
                Ok(path) => format!("窗口截图已保存到 {}", path.display()),
                Err(err) => format!("窗口截图失败 · {err}"),
            });
        }
        let failure = self.live.error.lock().unwrap().take();
        if let Some(msg) = failure {
            eprintln!("OpenGL preview failed: {msg}");
            self.fallback = true;
            self.request(FrameMode::Preview);
        }
        if !self.busy
            && let Some(file) =
                ctx.input(|i| i.raw.dropped_files.first().and_then(|f| f.path.clone()))
        {
            let bytes = file
                .metadata()
                .ok()
                .filter(|m| m.is_file() && m.len() <= 2 * 1024 * 1024)
                .and_then(|_| fs::read(&file).ok());
            if self.world.is_some()
                && let Some(data) = bytes.as_deref()
                && serde_json::from_slice::<Value>(data).is_ok_and(|v| v.get("keys").is_some())
            {
                match Track::read(data) {
                    Ok(t) => {
                        self.view = t.initial();
                        self.playback = Some(Playback::new(Arc::new(t)));
                        self.playing = true;
                        self.live.restart();
                        self.mode = 3;
                        self.request(FrameMode::Live);
                    }
                    Err(e) => self.fail(e.to_string()),
                }
            } else if self.world.is_some()
                && let Some(view) =
                    bytes.and_then(|data| serde_json::from_slice::<View>(&data).ok())
            {
                if let Err(e) = view.validate() {
                    self.fail(e.to_string());
                } else {
                    self.playback = None;
                    self.view = view;
                    self.mode = 3;
                    self.request(FrameMode::Live);
                }
            } else {
                self.start(Job::Open(file, None));
            }
        }
        self.layout(ctx);
        if self.dialog {
            self.choose(ctx)
        }
        if (self.capture_on_ready && self.scene.is_some() && !self.fallback)
            || ctx.input(|i| i.key_pressed(egui::Key::F12))
        {
            self.capture_on_ready = false;
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
            ctx.request_repaint();
        }
    }
}
