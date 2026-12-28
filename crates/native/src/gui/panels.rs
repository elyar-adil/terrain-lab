use super::*;
use egui::{Button, Key, Layout, Margin};
use urban::ModernRoadClass as Class;

fn primary(label: &str, w: f32) -> Button<'_> {
    Button::new(Text::new(label).strong().color(BG))
        .fill(GREEN)
        .min_size(vec2(w, 33.))
}
fn segment(ui: &mut Ui, label: &str, on: bool, width: f32) -> bool {
    let color = if on { GREEN } else { MUTED };
    ui.add(
        Button::new(Text::new(label).color(color))
            .min_size(vec2(width, 32.))
            .fill(if on { C::from_rgb(31, 66, 68) } else { BG }),
    )
    .clicked()
}
fn heading(ui: &mut Ui, label: &str) {
    ui.add_space(6.);
    ui.label(Text::new(label).size(16.).strong());
}
fn hint(ui: &mut Ui, text: impl Into<String>) {
    ui.label(Text::new(text.into()).size(13.).color(MUTED));
}
fn class_name(c: Class) -> &'static str {
    match c {
        Class::Arterial => "主干路",
        Class::Collector => "次干路",
        Class::Local => "支路",
        Class::Expressway => "快速路",
    }
}

fn environment_controls(ui: &mut Ui, view: &mut View, full: f32) -> bool {
    use crate::environment::{Environment, Season};
    let before = (view.sun, view.environment);
    let e = &mut view.environment;
    let quarter = (full - 3. * ui.spacing().item_spacing.x) / 4.;
    let [x, y, z] = view.sun;
    let mut el = y.atan2(x.hypot(z)).to_degrees();
    heading(ui, "日照");
    ui.horizontal(|ui| {
        for (label, angle, active) in [
            ("白天", 58., el >= 15.),
            ("傍晚", 7., (-0.5..15.).contains(&el)),
            ("暮色", -4.5, (-8.0..-0.5).contains(&el)),
            ("夜晚", -22., el < -8.),
        ] {
            if segment(ui, label, active, quarter) {
                el = angle;
                let (s, c) = el.to_radians().sin_cos();
                view.sun = [x / x.hypot(z) * c, s, z / x.hypot(z) * c];
            }
        }
    });
    hint(ui, format!("太阳高度 {el:.1}°    在镜头面板调整角度"));
    heading(ui, "季节");
    ui.horizontal(|ui| {
        for (label, season) in [
            ("春", Season::Spring),
            ("夏", Season::Summer),
            ("秋", Season::Autumn),
            ("冬", Season::Winter),
        ] {
            if segment(ui, label, e.season == season, quarter) {
                e.season = season;
            }
        }
    });
    heading(ui, "天气");
    ui.horizontal(|ui| {
        for (label, cover, range, rain, snow) in [
            ("晴朗", 0.12, 26000., 0., 0.),
            ("阴天", 0.95, 8500., 0., 0.),
            ("降雨", 0.88, 3700., 0.68, 0.),
            ("降雪", 0.91, 2400., 0., 0.58),
        ] {
            let preset = Environment {
                season: if snow > 0. { Season::Winter } else { e.season },
                cloud_cover: cover,
                visibility_metres: range,
                rain,
                snow,
                snow_cover: if snow > 0. { 0.74 } else { 0. },
                wetness: rain,
            };
            if segment(ui, label, *e == preset, quarter) {
                *e = preset;
            }
        }
    });
    ui.add_space(8.);
    for (label, value) in [
        ("云量", &mut e.cloud_cover),
        ("雨量", &mut e.rain),
        ("雪量", &mut e.snow),
        ("地表湿度", &mut e.wetness),
        ("积雪", &mut e.snow_cover),
    ] {
        ui.horizontal(|ui| {
            ui.add_sized([60., 26.], egui::Label::new(Text::new(label).color(MUTED)));
            let mut pct = *value * 100.;
            if ui
                .add(
                    egui::Slider::new(&mut pct, 0.0..=100.)
                        .fixed_decimals(0)
                        .suffix("%"),
                )
                .changed()
            {
                *value = pct / 100.;
            }
        });
    }
    ui.horizontal(|ui| {
        ui.add_sized(
            [60., 26.],
            egui::Label::new(Text::new("能见度").color(MUTED)),
        );
        ui.add(
            egui::Slider::new(&mut e.visibility_metres, 80.0..=100000.)
                .logarithmic(true)
                .fixed_decimals(0)
                .suffix(" m"),
        );
    });
    ui.add_space(6.);
    ui.separator();
    heading(ui, "地表状态");
    hint(
        ui,
        format!(
            "湿度 {:0.0}%    相对抓地力 {:0.0}%",
            e.film() * 100.,
            e.grip() * 100.
        ),
    );
    hint(
        ui,
        "降雨会增加湿度。减少雨量并保留湿度，可模拟雨后。选择降雪会切换到冬季。",
    );
    if ui.button("重置天气").clicked() {
        *e = Environment::default();
    }
    before != (view.sun, view.environment)
}

impl Studio {
    pub(super) fn select(&mut self, item: Option<Selection>) {
        self.selection = item;
        self.draft = self.current();
        self.tab = usize::from(item.is_some());
    }
    fn current(&self) -> Option<Edit> {
        let city = &self.world.as_ref()?.city;
        Some(match self.selection? {
            Selection::Building(i) => {
                let b = &city.buildings[i];
                Edit::Building {
                    id: b.id,
                    floors: b.floors,
                    recipe: b.recipe.clone(),
                }
            }
            Selection::Road(i) => {
                let r = &city.hd_roads[i];
                Edit::Road {
                    id: r.id,
                    class: r.class,
                }
            }
        })
    }
    fn history(&mut self, forward: bool) {
        if self.busy {
            return;
        }
        let mut edits = self.edits.clone();
        if forward {
            let Some(op) = self.redo.last() else { return };
            edits.push(op.clone());
        } else if edits.pop().is_none() {
            return;
        }
        self.start(Job::Revise(edits, self.view))
    }
    fn export_project(&mut self, ctx: &egui::Context, image: bool) {
        if self.export.is_none()
            && !self.busy
            && let Some(world) = &self.world
        {
            self.export = Some(worker::export(
                ctx.clone(),
                world.clone(),
                self.view,
                self.edits.clone(),
                image,
            ));
            self.notice = Some(
                if image {
                    "正在后台渲染全局光照"
                } else {
                    "正在保存项目副本"
                }
                .into(),
            );
        }
    }
    fn toolbar(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        ui.horizontal_centered(|ui| {
            let (rect, _) = ui.allocate_exact_size(vec2(29., 29.), egui::Sense::hover());
            for (x, h) in [(1., 11.), (10., 25.), (19., 18.)] {
                ui.painter().rect_filled(
                    egui::Rect::from_min_size(rect.left_bottom() + vec2(x, -h - 2.), vec2(6., h)),
                    1.,
                    GREEN,
                );
            }
            ui.label(Text::new("Terrain Lab").strong().size(19.));
            ui.add_space(9.);
            ui.add_enabled_ui(!self.busy && self.export.is_none(), |ui| {
                if ui.button("城市项目").clicked() {
                    self.dialog = true
                }
            });
            if self.world.is_none() {
                return;
            }
            if ui
                .add_enabled(!self.busy && !self.edits.is_empty(), Button::new("撤销"))
                .on_hover_text("Ctrl + Z")
                .clicked()
            {
                self.history(false)
            }
            if ui
                .add_enabled(!self.busy && !self.redo.is_empty(), Button::new("重做"))
                .on_hover_text("Ctrl + Y")
                .clicked()
            {
                self.history(true)
            }
            if ui.available_width() > 590. {
                hint(ui, format!("{} 项修改", self.edits.len()));
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui
                    .add_enabled(
                        self.export.is_none() && !self.busy,
                        primary("保存副本", 94.),
                    )
                    .on_hover_text("Ctrl + S")
                    .clicked()
                {
                    self.export_project(&ctx, false)
                }
                if ui.button("沉浸视图").on_hover_text("Tab").clicked() {
                    self.clean = true
                }
                if !self.fallback
                    && ui
                        .button(if self.playback.is_some() {
                            if self.playing {
                                "暂停镜头"
                            } else {
                                "播放镜头"
                            }
                        } else if self.playing {
                            "暂停车流"
                        } else {
                            "播放车流"
                        })
                        .on_hover_text("Space")
                        .clicked()
                {
                    self.toggle_playback()
                }
            });
        });
    }
    fn inspector(&mut self, ui: &mut Ui) {
        let Some(w) = self.world.clone() else { return };
        let full = ui.available_width();
        let third = (full - 14.) / 3.;
        ui.horizontal(|ui| {
            let quarter = (full - 3. * ui.spacing().item_spacing.x) / 4.;
            for (i, label) in ["镜头", "编辑", "环境", "出图"].iter().enumerate() {
                if segment(ui, label, self.tab == i, quarter) {
                    self.tab = i
                }
            }
        });
        ui.add_space(4.);
        match self.tab {
            0 => {
                heading(ui, "街区定位");
                hint(
                    ui,
                    format!(
                        "{} 栋建筑    /    {} 条道路",
                        w.city.buildings.len(),
                        w.city.hd_roads.len()
                    ),
                );
                self.map(ui);
                ui.horizontal(|ui| {
                    for (i, label) in ["步行", "车载", "航拍"].iter().enumerate() {
                        if segment(ui, label, self.mode == i, third) {
                            let [x, _, z] = self.view.eye;
                            self.focus([x, z], i);
                        }
                    }
                });
                ui.add_space(6.);
                ui.separator();
                ui.horizontal(|ui| {
                    ui.label(Text::new("相机与光照").size(16.).strong());
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.link("重置").clicked() {
                            self.playback = w.track.clone().map(Playback::new);
                            if self.playback.is_some() {
                                self.live.restart();
                            }
                            self.view = w.view;
                            self.mode = 3;
                            self.request(FrameMode::Live)
                        }
                    });
                });
                let v = &mut self.view;
                let [x, y, z] = v.sun;
                let mut az = x.atan2(z).to_degrees().rem_euclid(360.);
                let mut el = y.atan2(x.hypot(z)).to_degrees();
                let mut dirty = false;
                let mut sun = false;
                for (tag, val, range, unit) in [
                    ("视场角", &mut v.fov, 15.0..=110., "°"),
                    ("曝光", &mut v.exposure, -4.0..=4., " EV"),
                    ("太阳高度", &mut el, -89.0..=89., "°"),
                    ("太阳方位", &mut az, 0.0..=360., "°"),
                    ("渲染半径", &mut v.radius, 60.0..=600., " m"),
                ] {
                    ui.horizontal(|ui| {
                        ui.add_sized([60., 26.], egui::Label::new(Text::new(tag).color(MUTED)));
                        let slider = egui::Slider::new(val, range)
                            .suffix(unit)
                            .fixed_decimals(usize::from(unit == " EV"))
                            .clamping(egui::SliderClamping::Edits);
                        if ui.add(slider).changed() {
                            dirty = true;
                            sun |= tag.starts_with("太阳");
                        }
                    });
                }
                if sun {
                    let (s, c) = el.to_radians().sin_cos();
                    v.sun = [az.to_radians().sin() * c, s, az.to_radians().cos() * c];
                }
                ui.horizontal(|ui| {
                    ui.add_sized(
                        [60., 26.],
                        egui::Label::new(Text::new("超采样").color(MUTED)),
                    );
                    let mut auto = v.render_scale == 0.;
                    if ui.checkbox(&mut auto, "自动").changed() {
                        v.render_scale = if auto { 0. } else { 1. };
                        dirty = true;
                    }
                    if !auto {
                        let mut slider = ui.style().spacing.slider_width;
                        slider = slider.min((ui.available_width() - 48.).max(44.));
                        ui.spacing_mut().slider_width = slider;
                        dirty |= ui
                            .add(
                                egui::Slider::new(&mut v.render_scale, 1.0..=2.)
                                    .step_by(0.1)
                                    .fixed_decimals(1)
                                    .suffix("×"),
                            )
                            .changed();
                    }
                });
                if dirty {
                    self.request(FrameMode::Live)
                }
                ui.add_space(6.);
                ui.separator();
                heading(ui, "坐标  /  m");
                let [x, y, z] = self.view.eye;
                ui.label(
                    Text::new(format!("X {x:.1}  Y {y:.2}  Z {z:.1}"))
                        .monospace()
                        .color(MUTED),
                );
                hint(ui, format!("城市种子   {}", w.city.seed));
            }
            1 => {
                let Some(mut op) = self.draft.clone() else {
                    heading(ui, "选择对象");
                    hint(
                        ui,
                        "单击视口中的建筑或地面双向道路。航拍视角方便查看完整街区。",
                    );
                    if ui.button("切换至航拍").clicked() {
                        let [x, _, z] = self.view.eye;
                        self.focus([x, z], 2)
                    }
                    return;
                };
                match &mut op {
                    Edit::Building { id, floors, recipe } => {
                        heading(ui, &format!("建筑   #{id}"));
                        if let Some(Selection::Building(i)) = self.selection {
                            let b = &w.city.buildings[i];
                            hint(
                                ui,
                                format!(
                                    "地块 #{}     当前 {} 层    {:.1} m",
                                    b.parcel_id, b.floors, b.height_metres
                                ),
                            );
                            ui.separator();
                            heading(ui, "楼层数");
                            ui.add(egui::Slider::new(floors, 1..=80).suffix(" 层"));
                            if recipe.is_none() && ui.button("自定义立面").clicked() {
                                *recipe = Some(urban::BuildingRecipe {
                                    skin: urban::FacadeSkin::Grid,
                                    storey_metres: (b.height_metres / b.floors.max(1) as f32)
                                        .clamp(2.5, 12.),
                                    bay_metres: 3.6,
                                    cladding: [0.59, 0.56, 0.51],
                                    tint: [0.46, 0.59, 0.67],
                                    weather: 0.22,
                                    entrance_edge: None,
                                    canopy_metres: 1.5,
                                    forecourt_metres: 0.,
                                    screen_metres: 0.,
                                    display_bow_metres: None,
                                    lettering: String::new(),
                                    retail: false,
                                    glazed_returns: false,
                                    ribbed_fraction: 0.,
                                    poster_count: None,
                                    pier_fraction: None,
                                    fin_depth: None,
                                })
                            }
                            if let Some(r) = recipe {
                                use urban::FacadeSkin::*;
                                heading(ui, "立面");
                                ui.horizontal(|ui| {
                                    for (label, skin) in
                                        [("柱网", Grid), ("幕墙", Curtain), ("带窗", Ribbon)]
                                    {
                                        if segment(ui, label, r.skin == skin, third) {
                                            r.skin = skin;
                                        }
                                    }
                                });
                                for (name, val, range) in [
                                    ("层高", &mut r.storey_metres, 2.5..=12.),
                                    ("开间", &mut r.bay_metres, 1.2..=10.),
                                    ("雨棚", &mut r.canopy_metres, 0.0..=6.),
                                    ("风化", &mut r.weather, 0.0..=1.),
                                ] {
                                    ui.horizontal(|ui| {
                                        ui.label(name);
                                        ui.add(egui::Slider::new(val, range).fixed_decimals(2));
                                    });
                                }
                                ui.horizontal(|ui| {
                                    ui.label("墙面");
                                    ui.color_edit_button_rgb(&mut r.cladding);
                                    ui.label("玻璃");
                                    ui.color_edit_button_rgb(&mut r.tint);
                                });
                                hint(
                                    ui,
                                    format!(
                                        "平屋顶    檐高 {:.1} m",
                                        r.storey_metres * *floors as f32
                                    ),
                                );
                                if b.recipe.is_none() {
                                    hint(
                                        ui,
                                        "应用后以原轮廓重建立面、入口和屋顶，替换原有阳台与底商。",
                                    );
                                }
                            } else {
                                hint(
                                    ui,
                                    format!(
                                        "按原平均层高估算    {:.1} m",
                                        b.height_metres / b.floors.max(1) as f32 * *floors as f32
                                    ),
                                );
                            }
                        }
                    }
                    Edit::Road { id, class } => {
                        heading(ui, &format!("道路   #{id}"));
                        if let Some(Selection::Road(i)) = self.selection {
                            let r = &w.city.hd_roads[i];
                            hint(
                                ui,
                                format!("当前{}    {:.1} m", class_name(r.class), r.width_metres),
                            );
                        }
                        ui.separator();
                        heading(ui, "道路等级");
                        ui.horizontal(|ui| {
                            for c in [Class::Local, Class::Collector, Class::Arterial] {
                                if segment(ui, class_name(c), *class == c, third) {
                                    *class = c
                                }
                            }
                        });
                        let s = urban::cross_section(*class);
                        hint(
                            ui,
                            format!(
                                "双向 {} 车道    总宽 {:.1} m",
                                2 * s.motor_lanes_per_direction,
                                s.width_metres
                            ),
                        );
                        let (r, _) = ui.allocate_exact_size(vec2(full, 42.), egui::Sense::hover());
                        let k = full / s.width_metres;
                        let mut x = r.left();
                        let mut band = |width: f32, color: C| {
                            if width > 0. {
                                let box_rect = egui::Rect::from_min_size(
                                    egui::pos2(x, r.top()),
                                    vec2((width * k - 1.).max(0.), r.height()),
                                );
                                ui.painter().rect_filled(box_rect, 1., color);
                                x += k * width;
                            }
                        };
                        for side in [false, true] {
                            let outer = [
                                (s.sidewalk_metres, C::from_rgb(145, 151, 160)),
                                (s.bike_lane_width, C::from_rgb(54, 133, 122)),
                                (s.shoulder_width, MUTED),
                            ];
                            if !side {
                                for (w, c) in outer {
                                    band(w, c)
                                }
                            } else {
                                band(s.inner_shoulder, MUTED)
                            }
                            for _ in 0..s.motor_lanes_per_direction {
                                band(s.motor_lane_width, C::from_rgb(68, 80, 96))
                            }
                            if side {
                                for (w, c) in outer.into_iter().rev() {
                                    band(w, c)
                                }
                            } else {
                                band(s.inner_shoulder, MUTED);
                                band(s.median_metres, GREEN)
                            }
                        }
                        hint(
                            ui,
                            format!(
                                "机动车道 {:.2} m    人行道 {:.1} m",
                                s.motor_lane_width, s.sidewalk_metres
                            ),
                        );
                        hint(ui, "保留中心线，同步重建车道、路口标线和交通。");
                    }
                }
                self.draft = Some(op.clone());
                ui.add_space(6.);
                if ui
                    .add_enabled(
                        !self.busy && self.current().as_ref() != Some(&op),
                        primary("应用修改", full),
                    )
                    .clicked()
                {
                    let mut edits = self.edits.clone();
                    edits.push(op);
                    self.start(Job::Revise(edits, self.view));
                }
                if ui.button("取消选择").clicked() {
                    self.select(None)
                }
                ui.separator();
                heading(ui, "修改记录");
                for op in self.edits.iter().rev().take(8) {
                    hint(
                        ui,
                        match op {
                            Edit::Building { id, floors, .. } => {
                                format!("建筑 #{id}    {} 层", floors)
                            }
                            Edit::Road { id, class } => {
                                format!("道路 #{id}    {}", class_name(*class))
                            }
                        },
                    );
                }
            }
            2 => {
                if environment_controls(ui, &mut self.view, full) {
                    self.request(FrameMode::Live);
                }
            }
            _ => {
                heading(ui, "全局光照");
                hint(
                    ui,
                    "按当前视口比例离线出图。使用城市初始车流，后台计算时仍可漫游。",
                );
                ui.horizontal(|ui| {
                    for w in [960, 1280, 1920] {
                        if segment(ui, &format!("{w} px"), self.view.width == w, third) {
                            self.view.height =
                                (self.view.height as f32 * w as f32 / self.view.width as f32)
                                    .round()
                                    .clamp(64., 4096.) as u32;
                            self.view.width = w;
                        }
                    }
                });
                ui.horizontal(|ui| {
                    hint(ui, "采样");
                    ui.add(egui::DragValue::new(&mut self.view.samples).range(1..=32));
                    hint(ui, "反弹");
                    ui.add(egui::DragValue::new(&mut self.view.bounces).range(0..=4));
                });
                hint(
                    ui,
                    format!("{} × {}    PNG", self.view.width, self.view.height),
                );
                if ui
                    .add_enabled(
                        !self.busy && self.export.is_none(),
                        primary("渲染并保存", full),
                    )
                    .clicked()
                {
                    self.export_project(ui.ctx(), true)
                }
                hint(ui, "输出到 captures，包含机位、城市和修改记录。");
            }
        }
    }

    pub(super) fn layout(&mut self, ctx: &egui::Context) {
        if let Some(recv) = &self.export {
            match recv.try_recv() {
                Ok(Ok(dir)) => {
                    self.notice = Some(format!("已保存到 {}", dir.display()));
                    self.export = None;
                }
                Ok(Err(message)) => {
                    self.notice = Some(message);
                    self.export = None;
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.notice = Some("保存失败".into());
                    self.export = None;
                }
                _ => {}
            }
        }
        if self.world.is_some() && !self.dialog && !ctx.wants_keyboard_input() {
            ctx.input_mut(|i| {
                if i.consume_key(egui::Modifiers::NONE, Key::Tab) {
                    self.clean = !self.clean
                }
                if i.key_pressed(Key::Escape) {
                    self.clean = false;
                    self.select(None)
                }
                if !self.fallback && i.key_pressed(Key::Space) {
                    self.toggle_playback()
                }
                if i.consume_key(egui::Modifiers::COMMAND, Key::Z) {
                    self.history(false)
                }
                if i.consume_key(egui::Modifiers::COMMAND, Key::Y) {
                    self.history(true)
                }
            });
            if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, Key::S)) {
                self.export_project(ctx, false)
            }
        }
        if !self.clean {
            egui::TopBottomPanel::top("header")
                .exact_height(56.)
                .frame(
                    Frame::NONE
                        .fill(PANEL)
                        .inner_margin(Margin::symmetric(17, 0)),
                )
                .show(ctx, |ui| self.toolbar(ui));
            egui::TopBottomPanel::bottom("footer").exact_height(34.).frame(Frame::NONE.fill(BG).inner_margin(Margin::symmetric(14,0))).show(ctx,|ui|{
                ui.horizontal_centered(|ui|{
                    if let Some(credit)=self.world.as_ref().and_then(|w|w.attribution.as_ref()){
                        if credit.contains("OpenStreetMap"){
                            ui.hyperlink_to("© OpenStreetMap contributors","https://www.openstreetmap.org/copyright");
                        }else{hint(ui,credit);}
                    }
                    let ready=self.scene.is_some() && !self.fallback;
                    if self.busy || self.export.is_some(){ui.spinner();}
                    else{ui.colored_label(if ready{GREEN}else{MUTED},"●");}
                    if ready{
                        let status = if self.animating(ctx) {
                            format!("LIVE   {:.0} FPS", self.fps)
                        } else if self.playing {
                            "AUTO PAUSED".to_owned()
                        } else {
                            "PAUSED".to_owned()
                        };
                        ui.label(Text::new(status).monospace().color(GREEN));
                    }
                    if self.error || self.busy || self.fallback{
                        ui.add(egui::Label::new(Text::new(&self.status).color(if self.error{C::LIGHT_RED}else{TEXT})).truncate()).on_hover_text(&self.status);
                    }else if let Some(msg)=&self.notice {
                        ui.label(msg);
                        if self.export.is_none() && ui.small_button("关闭").clicked(){self.notice=None;}
                    }else if ready{
                        hint(ui,"单击选择    拖动转向    中键平移    滚轮变焦    WASD 移动    Q / E 升降    Shift 加速");
                    }
                });
            });
            if self.world.is_some() {
                egui::SidePanel::right("inspector")
                    .resizable(false)
                    .exact_width(308.)
                    .frame(Frame::NONE.fill(PANEL).inner_margin(16))
                    .show(ctx, |ui| {
                        ui.add_enabled_ui(!self.loading && !self.dialog, |ui| {
                            egui::ScrollArea::vertical()
                                .auto_shrink([false, false])
                                .show(ui, |ui| self.inspector(ui));
                        });
                    });
            }
        }
        egui::CentralPanel::default()
            .frame(Frame::NONE.fill(BG))
            .show(ctx, |ui| {
                self.viewport(ui);
                if self.clean {
                    let r = ui.max_rect();
                    let area =
                        egui::Rect::from_min_size(r.left_top() + vec2(14., 14.), vec2(103., 32.));
                    if ui
                        .put(
                            area,
                            Button::new("退出    Esc").fill(BG.gamma_multiply(0.84)),
                        )
                        .clicked()
                    {
                        self.clean = false;
                    }
                }
            });
    }
}
