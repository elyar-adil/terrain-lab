//! Native viewport for the same world files and render pipeline as the CLI.
mod camera;
mod live;
mod worker;
use super::*;
use eframe::egui::{self, Align, Color32 as C, Frame, RichText as Text, Stroke, Ui, vec2};
use std::{
    path::PathBuf,
    sync::{
        Arc,
        mpsc::{Receiver, Sender},
    },
    time::{SystemTime, UNIX_EPOCH},
};
use worker::{Event, FrameMode, Job, World};

const GREEN: C = C::from_rgb(198, 241, 115);
const BG: C = C::from_rgb(16, 19, 22);
const PANEL: C = C::from_rgb(28, 32, 36);
const MUTED: C = C::from_rgb(159, 169, 177);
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
    last: Option<(View, image::RgbImage)>,
    id: u64,
    busy: bool,
    pending: Option<Job>,
    loading: bool,
    quality: bool,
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
            s.visuals.selection.bg_fill = C::from_rgb(65, 84, 53);
            s.visuals.widgets.inactive.bg_fill = C::from_rgb(48, 55, 60);
            s.visuals.widgets.inactive.weak_bg_fill = C::from_rgb(48, 55, 60);
            s.visuals.widgets.active.bg_fill = GREEN;
            s.visuals.widgets.noninteractive.bg_stroke =
                Stroke::new(1_f32, C::from_rgb(52, 59, 63));
            s.spacing.item_spacing = vec2(8., 9.);
            s.spacing.button_padding = vec2(12., 7.);
            s.spacing.slider_width = 123.;
            s.text_styles
                .insert(egui::TextStyle::Body, egui::FontId::proportional(14.));
            s.text_styles
                .insert(egui::TextStyle::Button, egui::FontId::proportional(14.));
        });
        let (send, events) = worker::spawn(ctx.clone());
        let path = args
            .first()
            .cloned()
            .unwrap_or_else(|| "district/city.json".into());
        let mut s = Self {
            send,
            events,
            world: None,
            view: View {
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
            last: None,
            id: 0,
            busy: false,
            pending: None,
            loading: false,
            quality: false,
            status: "打开城市或生成一个新世界".into(),
            error: false,
            mode: 3,
            dialog: true,
            profile: 0,
            seed: 284735,
            path,
        };
        if !args.is_empty() || Path::new(&s.path).is_file() {
            s.start(Job::Open(
                s.path.clone().into(),
                args.get(1).map(Into::into),
            ));
        }
        s
    }
    fn start(&mut self, job: Job) {
        self.loading = !matches!(job, Job::Frame(..));
        self.quality = matches!(job, Job::Frame(_, _, FrameMode::Final));
        self.dialog = false;
        self.status = match job {
            Job::Generate(..) => "正在生成地形和城市",
            Job::Open(..) => "正在载入城市",
            Job::Frame(_, _, FrameMode::Final) => "正在计算全局光照",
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
        self.last = None;
        let mode = if self.fallback && mode == FrameMode::Live {
            FrameMode::Preview
        } else {
            mode
        };
        if mode == FrameMode::Live {
            self.texture = None;
            self.quality = false;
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
                Event::Error(message) => self.fail(message),
                Event::Ready(w) => {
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
                Event::Image(id, v, hq, img, sec) => {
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
                    self.status = format!(
                        "{}    {} × {}    {:.2} s",
                        if hq { "全局光照" } else { "快速取景" },
                        v.width,
                        v.height,
                        sec
                    );
                    self.last = Some((v, img));
                    if let Some(job) = self.pending.take() {
                        self.start(job)
                    }
                }
            }
        }
    }
    fn save(&mut self) -> Result<()> {
        let (v, img) = self.last.as_ref().ok_or("No frame")?;
        let dir = unique_dir("captures")?;
        fs::create_dir(&dir)?;
        img.save(dir.join(if self.quality {
            "frame.png"
        } else {
            "preview.png"
        }))?;
        fs::write(
            dir.join("view.json"),
            serde_json::to_vec_pretty(if self.quality { v } else { &self.view })?,
        )?;
        if let Some(w) = &self.world {
            fs::write(dir.join("source.txt"), w.path.to_string_lossy().as_bytes())?;
        }
        self.status = format!("已保存到 {}", dir.display());
        Ok(())
    }
    fn focus(&mut self, p: [f32; 2], mode: usize) {
        if let Some(world) = &self.world {
            if camera::locate(&world.city, &mut self.view, p, mode) {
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
            ui.allocate_exact_size(vec2(ui.available_width(), 139.), egui::Sense::click());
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
            C::from_rgba_unmultiplied(180, 235, 95, 65),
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
    fn controls(&mut self, ui: &mut Ui) {
        let Some(w) = &self.world else { return };
        let start = w.view;
        ui.label(Text::new("街区定位").strong().size(16.));
        ui.label(
            Text::new(format!(
                "{} 栋建筑    {} 条道路",
                w.city.buildings.len(),
                w.city.hd_roads.len()
            ))
            .color(MUTED),
        );
        self.map(ui);
        ui.horizontal(|ui| {
            for (i, label) in ["步行", "车载", "航拍"].iter().enumerate() {
                let active = self.mode == i;
                let btn =
                    egui::Button::new(Text::new(*label).color(if active { BG } else { TEXT }))
                        .min_size(vec2(75., 32.));
                if ui.add(if active { btn.fill(GREEN) } else { btn }).clicked() {
                    let [x, _, z] = self.view.eye;
                    self.focus([x, z], i)
                }
            }
        });
        ui.add_space(5.);
        ui.separator();
        ui.horizontal(|ui| {
            ui.label(Text::new("相机与光照").strong().size(16.));
            ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                if ui.link("重置").clicked() {
                    self.view = start;
                    self.mode = 3;
                    self.request(FrameMode::Live);
                }
            });
        });
        let v = &mut self.view;
        let [x, y, z] = v.sun;
        let mut az = x.atan2(z).to_degrees().rem_euclid(360.);
        let mut el = y.atan2(x.hypot(z)).to_degrees();
        let mut dirty = false;
        let mut sun_dirty = false;
        for (label, val, range, unit) in [
            ("视场角", &mut v.fov, 25.0..=95., "°"),
            ("曝光", &mut v.exposure, -2.0..=2., " EV"),
            ("太阳高度", &mut el, 5.0..=88., "°"),
            ("太阳方位", &mut az, 0.0..=360., "°"),
            ("渲染半径", &mut v.radius, 75.0..=330., " m"),
        ] {
            ui.horizontal(|ui| {
                ui.add_sized([60., 24.], egui::Label::new(Text::new(label).color(MUTED)));
                let slider = egui::Slider::new(val, range)
                    .fixed_decimals(if unit == " EV" { 1 } else { 0 })
                    .suffix(unit);
                if ui
                    .add(slider.clamping(egui::SliderClamping::Edits))
                    .changed()
                {
                    dirty = true;
                    sun_dirty |= unit == "°" && label != "视场角";
                }
            });
        }
        if sun_dirty {
            let (s, c) = el.to_radians().sin_cos();
            v.sun = [az.to_radians().sin() * c, s, az.to_radians().cos() * c];
        }
        if dirty {
            self.request(FrameMode::Live);
        }
        ui.add_space(4.);
        ui.separator();
        ui.label(Text::new("全局光照出图").strong().size(16.));
        ui.horizontal(|ui| {
            for width in [960, 1280, 1920] {
                if ui
                    .selectable_label(self.view.width == width, format!("{} px", width))
                    .clicked()
                {
                    self.view.height = (self.view.height as f32 * width as f32
                        / self.view.width as f32)
                        .round()
                        .clamp(64., 4096.) as u32;
                    self.view.width = width;
                }
            }
        });
        ui.horizontal(|ui| {
            ui.label(Text::new("采样").color(MUTED));
            ui.add(egui::DragValue::new(&mut self.view.samples).range(1..=32));
            ui.label(Text::new("反弹").color(MUTED));
            ui.add(egui::DragValue::new(&mut self.view.bounces).range(0..=4));
        });
        let btn = egui::Button::new(Text::new("渲染当前机位").color(BG).strong().size(15.))
            .fill(GREEN)
            .min_size(vec2(ui.available_width(), 40.));
        if ui.add_enabled(!self.busy, btn).clicked() {
            self.request(FrameMode::Final)
        }
    }
    fn viewport(&mut self, ui: &mut Ui) {
        let rect = ui.available_rect_before_wrap();
        if self.texture.is_some() || self.scene.is_some() && !self.fallback {
            let size = self.texture.as_ref().map_or(
                vec2(self.view.width as f32, self.view.height as f32),
                |tex| tex.size_vec2(),
            );
            let scale = (rect.width() / size.x).min(rect.height() / size.y);
            let area = egui::Rect::from_center_size(rect.center(), size * scale);
            let uv = egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1., 1.));
            let response = ui.allocate_rect(area, egui::Sense::drag());
            if !self.dialog
                && !self.loading
                && !(self.quality && self.busy)
                && !ui.ctx().wants_keyboard_input()
            {
                let mut m = [0.; 3];
                let mut zoom = 0.;
                ui.input(|i| {
                    use egui::Key::*;
                    let key = |k| i.key_down(k) as i32 as f32;
                    let speed = if i.modifiers.shift { 26. } else { 5.5 };
                    m = [key(W) - key(S), key(D) - key(A), key(E) - key(Q)]
                        .map(|n| n * i.stable_dt.min(0.06) * speed);
                    if response.hovered() {
                        zoom = i.smooth_scroll_delta.y
                    }
                });
                let delta = response.drag_delta();
                if zoom != 0. || delta != egui::Vec2::ZERO || m != [0.; 3] {
                    self.view.fov = (self.view.fov - zoom * 0.05).clamp(25., 95.);
                    camera::adjust(&mut self.view, delta, m);
                    self.request(FrameMode::Live);
                    ui.ctx().request_repaint();
                }
            }
            if let Some(tex) = &self.texture {
                ui.painter().image(tex.id(), area, uv, C::WHITE);
            } else if let Some((_, scene)) = &self.scene {
                self.live.paint(ui, area, scene.clone(), self.view)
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
                ui.label("打开本地 city.json，也可以把文件拖入窗口");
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
        self.dialog &= open;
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
            // Custom camera names are common when agents export several
            // views per city. Only inspect small files on the UI thread.
            if let Some(w) = &self.world
                && file
                    .metadata()
                    .is_ok_and(|m| m.is_file() && m.len() <= 16384)
                && fs::read(&file).is_ok_and(|data| serde_json::from_slice::<View>(&data).is_ok())
            {
                self.start(Job::Open(w.path.clone(), Some(file)));
            } else {
                self.start(Job::Open(file, None));
            }
        }
        egui::TopBottomPanel::top("header")
            .frame(
                Frame::NONE
                    .fill(PANEL)
                    .inner_margin(egui::Margin::symmetric(18, 12)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(vec2(30., 30.), egui::Sense::hover());
                    for i in 0..3 {
                        let p = rect.left_top() + vec2(0., i as f32 * 5. + 1.);
                        ui.painter().add(egui::Shape::line(
                            vec![
                                p + vec2(1., 9.),
                                p + vec2(10., 2.),
                                p + vec2(18., 7.),
                                p + vec2(27., 0.),
                            ],
                            Stroke::new(2.45_f32, GREEN),
                        ));
                    }
                    ui.label(Text::new("Terrain Lab").strong().size(20.));
                    ui.label(Text::new("  /   原生城市工作台").color(MUTED).size(15.));
                    ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                        if self.world.is_some()
                            && !self.fallback
                            && ui
                                .add_enabled(
                                    !self.busy,
                                    egui::Button::new(if self.texture.is_some() {
                                        "OpenGL"
                                    } else {
                                        "快速取景"
                                    }),
                                )
                                .clicked()
                        {
                            self.request(if self.texture.is_some() {
                                FrameMode::Live
                            } else {
                                FrameMode::Preview
                            });
                        }
                        if ui
                            .add_enabled(
                                self.last.is_some() && !self.busy,
                                egui::Button::new(if self.quality {
                                    "导出成片和机位"
                                } else {
                                    "导出预览和机位"
                                }),
                            )
                            .clicked()
                            && let Err(e) = self.save()
                        {
                            self.fail(e.to_string())
                        }
                        if ui
                            .add_enabled(!self.busy, egui::Button::new("打开 / 新建"))
                            .clicked()
                        {
                            self.dialog = true
                        }
                    });
                });
            });
        egui::TopBottomPanel::bottom("info")
            .frame(
                Frame::NONE
                    .fill(PANEL)
                    .inner_margin(egui::Margin::symmetric(18, 10)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if self.busy {
                        ui.spinner();
                    } else {
                        ui.colored_label(if self.error { C::LIGHT_RED } else { GREEN }, "●");
                    }
                    ui.label(Text::new(&self.status).color(if self.error {
                        C::LIGHT_RED
                    } else {
                        TEXT
                    }));
                    if let Some(w) = &self.world {
                        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                            ui.label(
                                Text::new(format!(
                                    "CITY  {}     {}",
                                    w.city.seed,
                                    if self.texture.is_some() || self.fallback {
                                        "CPU"
                                    } else {
                                        "OpenGL"
                                    }
                                ))
                                .monospace()
                                .color(MUTED),
                            )
                            .on_hover_text(w.path.display().to_string());
                        });
                    }
                });
            });
        if self.world.is_some() {
            egui::SidePanel::right("inspector")
                .exact_width(292.)
                .resizable(false)
                .frame(Frame::NONE.fill(PANEL).inner_margin(16))
                .show(ctx, |ui| {
                    ui.add_enabled_ui(!self.loading && !(self.busy && self.quality), |ui| {
                        egui::ScrollArea::vertical().show(ui, |ui| self.controls(ui))
                    });
                });
        }
        egui::CentralPanel::default()
            .frame(Frame::NONE.fill(BG).inner_margin(18))
            .show(ctx, |ui| {
                if self.world.is_some() {
                    ui.horizontal(|ui| {
                        ui.label(
                            Text::new(if self.quality {
                                "全局光照"
                            } else if self.texture.is_none() && !self.fallback {
                                "OpenGL"
                            } else {
                                "快速取景"
                            })
                            .color(GREEN),
                        );
                        ui.label(
                            Text::new("    拖动转向    WASD 移动    Q / E 升降    滚轮变焦")
                                .color(MUTED)
                                .size(13.),
                        );
                        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                            let [x, y, z] = self.view.eye;
                            ui.label(
                                Text::new(format!("{x:.1}   {y:.2}   {z:.1} m"))
                                    .monospace()
                                    .color(MUTED),
                            );
                        });
                    });
                }
                self.viewport(ui);
            });
        if self.dialog {
            self.choose(ctx)
        }
    }
}
