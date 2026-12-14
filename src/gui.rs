use crate::background::{Background, Event as WatchEvent};
use eframe::egui::*;
use std::{collections::VecDeque, path::PathBuf};
use sweep::{DEFAULTS, Plan, Rules};

const BG: Color32 = Color32::from_rgb(15, 17, 23);
const PANEL: Color32 = Color32::from_rgb(24, 27, 36);
const HOVER: Color32 = Color32::from_rgb(34, 38, 52);
const LINE: Color32 = Color32::from_rgb(42, 47, 61);
const TEXT: Color32 = Color32::from_rgb(243, 244, 246);
const MUTED: Color32 = Color32::from_rgb(156, 163, 175);
const BLUE: Color32 = Color32::from_rgb(99, 102, 241);
const GREEN: Color32 = Color32::from_rgb(16, 185, 129);
const AMBER: Color32 = Color32::from_rgb(245, 158, 11);
const LILAC: Color32 = Color32::from_rgb(165, 170, 255);
fn tint(name: &str) -> Color32 {
    match name {
        "Images" => Color32::from_rgb(193, 152, 255),
        "Documents" => Color32::from_rgb(114, 180, 255),
        "Archives" => AMBER,
        "Installers" => Color32::from_rgb(251, 142, 127),
        "Code" => Color32::from_rgb(57, 211, 163),
        "Media" => Color32::from_rgb(248, 137, 195),
        "Other" => MUTED,
        _ => Color32::from_rgb(106, 213, 233),
    }
}
fn theme(ctx: &Context) {
    ctx.set_theme(ThemePreference::Dark);
    ctx.set_visuals(Visuals::dark());
    ctx.style_mut(|s| {
        s.override_font_id = Some(FontId::proportional(15.));
        s.spacing.item_spacing = vec2(10., 10.);
        s.spacing.button_padding = vec2(16., 8.);
        let v = &mut s.visuals;
        v.panel_fill = BG;
        v.extreme_bg_color = BG;
        v.override_text_color = Some(TEXT);
        v.selection.bg_fill = BLUE;
        v.interact_cursor = Some(CursorIcon::PointingHand);
        let w = &mut v.widgets;
        for state in [
            &mut w.inactive,
            &mut w.hovered,
            &mut w.active,
            &mut w.noninteractive,
            &mut w.open,
        ] {
            state.corner_radius = CornerRadius::same(8);
            state.bg_stroke = Stroke::new(1_f32, LINE);
            state.weak_bg_fill = PANEL;
            state.bg_fill = PANEL;
            state.fg_stroke.color = MUTED;
        }
        w.hovered.weak_bg_fill = HOVER;
        w.hovered.bg_stroke.color = LILAC;
        w.active.bg_stroke.color = BLUE;
    });
}
fn card() -> Frame {
    Frame::new()
        .fill(PANEL)
        .stroke((1., LINE))
        .inner_margin(18)
        .corner_radius(10)
}
fn title(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).size(18.).strong().color(TEXT));
}
fn pill(ui: &mut Ui, text: &str, c: Color32) {
    Frame::new()
        .corner_radius(16)
        .fill(c.linear_multiply(0.12))
        .inner_margin(Margin::symmetric(10, 4))
        .show(ui, |ui| {
            ui.label(RichText::new(text).color(c).size(13.));
        });
}
fn primary(ui: &mut Ui, text: &str) -> Response {
    let w = &mut ui.visuals_mut().widgets;
    let old = w.clone();
    w.inactive.weak_bg_fill = BLUE;
    w.hovered.weak_bg_fill = Color32::from_rgb(117, 120, 255);
    w.active.weak_bg_fill = BLUE;
    let response = ui.add(
        Button::new(RichText::new(text).strong().color(TEXT))
            .stroke(Stroke::NONE)
            .min_size(vec2(116., 36.)),
    );
    ui.visuals_mut().widgets = old;
    response
}
fn switch(ui: &mut Ui, label: &str, on: bool) -> bool {
    let (rect, r) = ui.allocate_exact_size(vec2(36., 20.), Sense::click());
    let t = ui.ctx().animate_bool(r.id, on);
    ui.painter().rect_filled(
        rect,
        10.,
        if on {
            BLUE
        } else if r.hovered() {
            MUTED
        } else {
            Color32::from_rgb(69, 76, 95)
        },
    );
    ui.painter()
        .circle_filled(rect.left_center() + vec2(10. + 16. * t, 0.), 7., TEXT);
    ui.add(Label::new(RichText::new(label).color(TEXT)).sense(Sense::click()))
        .clicked()
        || r.clicked()
}
fn folder_icon(p: &Painter, center: Pos2, c: Color32) {
    let r = Rect::from_center_size(center, vec2(18., 13.));
    p.rect_filled(
        Rect::from_min_size(r.min - vec2(0., 2.), vec2(9., 5.)),
        2.,
        c,
    );
    p.rect_filled(r, 2., c);
    p.rect_filled(r.shrink(1.5), 1., PANEL);
}
pub fn launch() -> eframe::Result {
    // The ICO contains one PNG image following the 22-byte directory.
    let icon =
        eframe::icon_data::from_png_bytes(&include_bytes!("../installer/sweep.ico")[22..]).unwrap();
    let opts = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_icon(icon.clone())
            .with_inner_size([1140., 810.])
            .with_min_inner_size([980., 640.])
            .with_decorations(false)
            .with_drag_and_drop(true),
        ..Default::default()
    };
    eframe::run_native(
        "Sweep",
        opts,
        Box::new(move |cc| {
            theme(&cc.egui_ctx);
            let logo = cc.egui_ctx.load_texture(
                "broom",
                ColorImage::from_rgba_unmultiplied([64, 64], &icon.rgba),
                TextureOptions::LINEAR,
            );
            let mut app = Desktop {
                logo,
                root: dirs::download_dir()
                    .filter(|p| p.is_dir())
                    .or_else(dirs::home_dir)
                    .unwrap_or_default(),
                advanced: false,
                dated: false,
                filter: String::new(),
                plan: None,
                watch: false,
                background: Background::new(cc.egui_ctx.clone()),
                rules: Rules::default(),
                ext: String::new(),
                folder: String::new(),
                logs: VecDeque::new(),
                #[cfg(windows)]
                tray: None,
            };
            #[cfg(windows)]
            match crate::tray::Tray::new(icon, cc, app.background.toggle_callback()) {
                Ok(t) => app.tray = Some(t),
                Err(e) => app.log(AMBER, format!("Tray unavailable: {e}")),
            }
            match Rules::load() {
                Ok(r) => app.rules = r,
                Err(e) => app.log(AMBER, format!("Using defaults. Rules unavailable: {e}")),
            }
            app.scan();
            Ok(Box::new(app))
        }),
    )
}
struct Desktop {
    logo: TextureHandle,
    root: PathBuf,
    advanced: bool,
    dated: bool,
    filter: String,
    plan: Option<Plan>,
    watch: bool,
    background: Background,
    rules: Rules,
    ext: String,
    folder: String,
    logs: VecDeque<(Color32, String)>,
    #[cfg(windows)]
    tray: Option<crate::tray::Tray>,
}
impl Desktop {
    fn log(&mut self, color: Color32, msg: String) {
        self.logs.push_back((color, msg));
        if self.logs.len() > 100 {
            self.logs.pop_front();
        }
    }
    fn stop(&mut self) {
        self.background.stop();
        self.watch = false;
    }
    fn scan(&mut self) {
        self.background
            .configure(self.root.clone(), self.dated, self.rules.clone());
        match Plan::scan(&self.root, self.dated, &self.rules) {
            Ok(plan) => {
                self.log(
                    MUTED,
                    format!(
                        "Preview ready  -  {} files in {}",
                        plan.rows().len(),
                        self.root.display()
                    ),
                );
                self.plan = Some(plan);
            }
            Err(e) => {
                self.stop();
                self.plan = None;
                self.log(AMBER, e.to_string());
            }
        }
    }
    fn select(&mut self, path: PathBuf) {
        if !path.is_dir() {
            self.log(AMBER, "Select a folder to preview".into());
            return;
        }
        self.stop();
        self.advanced = false;
        self.filter.clear();
        self.root = path;
        self.scan();
    }
    fn toggle(&mut self) {
        if self.watch {
            self.stop();
            self.log(AMBER, "Auto-Watch paused".into());
            return;
        }
        self.scan();
        if let Some(plan) = &self.plan {
            self.background.start(plan);
            self.watch = true;
            self.log(
                GREEN,
                "Auto-Watch enabled  -  New files only, 2s settle delay".into(),
            );
        }
    }
    fn result(&mut self, label: &str, result: std::io::Result<usize>) {
        self.scan();
        match result {
            Ok(n) => self.log(GREEN, format!("{label}  -  {n} files moved")),
            Err(e) => {
                self.stop();
                self.log(AMBER, format!("{label} stopped: {e}"));
            }
        }
    }
    fn sidebar(&mut self, ui: &mut Ui) {
        card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            title(ui, "Quick targets");
            ui.spacing_mut().item_spacing.y = 4.;
            for (name, path) in [
                ("Downloads", dirs::download_dir()),
                ("Desktop", dirs::desktop_dir()),
                ("Documents", dirs::document_dir()),
                ("Browse Folder...", None),
            ] {
                let (r, response) =
                    ui.allocate_exact_size(vec2(ui.available_width(), 36.), Sense::click());
                let selected = path.as_ref() == Some(&self.root);
                if selected || response.hovered() {
                    ui.painter().rect_filled(
                        r,
                        8.,
                        if selected {
                            BLUE.linear_multiply(0.18)
                        } else {
                            HOVER
                        },
                    );
                }
                let c = if selected || path.is_none() {
                    LILAC
                } else {
                    TEXT
                };
                folder_icon(
                    ui.painter(),
                    r.left_center() + vec2(20., 0.),
                    if selected { LILAC } else { MUTED },
                );
                ui.painter().text(
                    r.left_center() + vec2(42., 0.),
                    Align2::LEFT_CENTER,
                    name,
                    FontId::proportional(15.),
                    c,
                );
                if response.clicked() {
                    if let Some(p) = path {
                        self.select(p)
                    } else if name == "Browse Folder..." {
                        if let Some(p) = rfd::FileDialog::new().pick_folder() {
                            self.select(p);
                        }
                    } else {
                        self.log(AMBER, format!("{name} unavailable"));
                    }
                }
            }
            ui.add_space(10.);
            let hover = ui.input(|i| !i.raw.hovered_files.is_empty());
            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 84.), Sense::hover());
            let p = ui.painter();
            p.rect_filled(r, 8., BLUE.linear_multiply(if hover { 0.25 } else { 0.06 }));
            let mut path = Vec::new();
            for (i, corner) in [
                r.right_bottom(),
                r.left_bottom(),
                r.left_top(),
                r.right_top(),
            ]
            .iter()
            .enumerate()
            {
                let center = *corner
                    + Vec2::angled((i as f32 + 0.5) * std::f32::consts::FRAC_PI_2)
                        * -std::f32::consts::SQRT_2
                        * 9.;
                for j in 0..=8 {
                    path.push(
                        center
                            + Vec2::angled((i * 8 + j) as f32 * std::f32::consts::TAU / 32.) * 9.,
                    );
                }
            }
            path.push(path[0]);
            p.extend(Shape::dashed_line(
                &path,
                (
                    1.,
                    if hover {
                        LILAC
                    } else {
                        Color32::from_rgb(89, 94, 152)
                    },
                ),
                5.,
                4.,
            ));
            let a = r.center() - vec2(0., 12.);
            p.arrow(a - vec2(0., 10.), vec2(0., 17.), (2., LILAC));
            p.line_segment([a + vec2(-10., 11.), a + vec2(10., 11.)], (2., LILAC));
            p.text(
                r.center() + vec2(0., 17.),
                Align2::CENTER_CENTER,
                "Drop a folder here",
                FontId::proportional(14.),
                LILAC,
            );
        });
        card().show(ui, |ui| {
            ui.set_min_size(ui.available_size());
            let mut counts: Vec<(&str, usize)> =
                DEFAULTS.iter().map(|&(name, _)| (name, 0)).collect();
            for (_, f) in self.rules.entries() {
                if !counts.iter().any(|(n, _)| *n == f) {
                    counts.push((f, 0));
                }
            }
            let total = self.plan.as_ref().map_or(0, |plan| {
                for (_, dest) in plan.rows() {
                    let folder = dest.iter().next().unwrap();
                    if let Some((_, n)) = counts.iter_mut().find(|(f, _)| *f == folder) {
                        *n += 1;
                    }
                }
                plan.rows().len()
            });
            ui.horizontal(|ui| {
                title(ui, "Categories");
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.colored_label(MUTED, format!("{total} files"));
                });
            });
            ui.spacing_mut().item_spacing.y = 6.;
            ScrollArea::vertical().show(ui, |ui| {
                for (name, n) in counts {
                    let c = tint(name);
                    ui.horizontal(|ui| {
                        let (dot, _) = ui.allocate_exact_size(vec2(12., 12.), Sense::hover());
                        ui.painter().circle_filled(dot.center(), 4., c);
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            pill(ui, &n.to_string(), c);
                            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                                ui.add(Label::new(name).truncate()).on_hover_text(name);
                            });
                        });
                    });
                }
            });
        });
    }
    fn dashboard(&mut self, ui: &mut Ui) {
        card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                if self.watch {
                    pill(ui, "Watching", GREEN);
                } else {
                    pill(ui, "Dry run", AMBER);
                }
                ui.add(
                    Label::new(RichText::new(self.root.display().to_string()).monospace())
                        .truncate(),
                )
                .on_hover_text(self.root.display().to_string());
            });
            ui.add_space(3.);
            ui.horizontal(|ui| {
                if switch(ui, "Group by Date (YYYY-MM)", self.dated) {
                    self.dated = !self.dated;
                    self.scan();
                }
                ui.add_space(20.);
                if switch(ui, "Auto-Watch Folder", self.watch) {
                    self.toggle();
                }
            });
            ui.add_space(4.);
            ui.horizontal(|ui| {
                let w = (ui.available_width() - 398.).max(150.);
                ui.add(
                    TextEdit::singleline(&mut self.filter)
                        .hint_text("Search files or destinations...")
                        .desired_width(w)
                        .margin(10),
                );
                if ui
                    .add(Button::new("Preview").min_size(vec2(88., 36.)))
                    .clicked()
                {
                    self.scan();
                }
                let ready = self.plan.as_ref().is_some_and(|p| p.rows().len() > 0)
                    && self.filter.is_empty();
                if ui
                    .add_enabled_ui(ready, |ui| primary(ui, "Sweep Now"))
                    .inner
                    .clicked()
                    && let Some(plan) = &self.plan
                {
                    self.result("Sweep", plan.execute());
                }
                if ui
                    .add(Button::new("Undo Last Sweep").min_size(vec2(140., 36.)))
                    .clicked()
                {
                    self.stop();
                    self.result("Undo", sweep::undo(&self.root));
                }
            });
        });
        card().show(ui, |ui| {
            ui.set_min_size(ui.available_size());
            let query = self.filter.to_lowercase();
            let rows: Vec<_> = self
                .plan
                .iter()
                .flat_map(Plan::rows)
                .filter(|(name, dest)| {
                    query.is_empty()
                        || name.to_lowercase().contains(&query)
                        || dest.to_string_lossy().to_lowercase().contains(&query)
                })
                .collect();
            ui.horizontal(|ui| {
                title(ui, "Planned moves");
                pill(ui, &rows.len().to_string(), LILAC);
                if !query.is_empty() {
                    ui.colored_label(AMBER, "Clear search to sweep all files");
                }
            });
            let width = ui.available_width();
            let split = width * 0.40;
            let badge = width * 0.78;
            let (header, _) = ui.allocate_exact_size(vec2(width, 34.), Sense::hover());
            ui.painter().rect_filled(header, 6., HOVER);
            for (x, label) in [
                (12., "Source File"),
                (split + 22., "Destination Folder"),
                (badge, "Category"),
            ] {
                ui.painter().text(
                    header.left_center() + vec2(x, 0.),
                    Align2::LEFT_CENTER,
                    label,
                    FontId::proportional(14.),
                    MUTED,
                );
            }
            if rows.is_empty() {
                ui.add_space(36.);
                ui.vertical_centered(|ui| {
                    ui.colored_label(MUTED, "No matching files to move");
                });
            }
            ui.spacing_mut().item_spacing.y = 0.;
            ScrollArea::vertical()
                .auto_shrink([false, false])
                .show_rows(ui, 43., rows.len(), |ui, range| {
                    for i in range {
                        let (name, dest) = rows[i];
                        let folder = dest.parent().unwrap();
                        let category = folder.iter().next().unwrap().to_string_lossy();
                        let (r, response) =
                            ui.allocate_exact_size(vec2(width, 43.), Sense::hover());
                        let p = ui.painter();
                        if response.hovered() {
                            p.rect_filled(r, 5., HOVER);
                        }
                        p.hline(r.x_range(), r.bottom(), (1., LINE));
                        p.arrow(
                            r.left_center() + vec2(split - 10., 0.),
                            vec2(15., 0.),
                            (1.4, MUTED),
                        );
                        let display = if dest.file_name() == Some(name.as_ref()) {
                            folder
                        } else {
                            dest
                        };
                        for (x, w, label, c, font) in [
                            (12., split - 34., name, TEXT, FontId::proportional(15.)),
                            (
                                split + 22.,
                                badge - split - 34.,
                                display.to_str().unwrap(),
                                MUTED,
                                FontId::monospace(13.),
                            ),
                        ] {
                            let cell = Rect::from_min_size(r.min + vec2(x, 0.), vec2(w, 43.));
                            p.with_clip_rect(cell.intersect(ui.clip_rect())).text(
                                cell.left_center(),
                                Align2::LEFT_CENTER,
                                label,
                                font,
                                c,
                            );
                        }
                        let c = tint(&category);
                        let galley =
                            p.layout_no_wrap(category.into_owned(), FontId::proportional(13.), c);
                        let b = Rect::from_min_size(
                            r.min + vec2(badge, 10.),
                            vec2((galley.size().x + 20.).min(width - badge - 14.), 23.),
                        );
                        p.rect_filled(b, 12., c.linear_multiply(0.12));
                        p.with_clip_rect(b.intersect(ui.clip_rect())).galley(
                            b.left_center() + vec2(10., -galley.size().y / 2.),
                            galley,
                            c,
                        );
                        response.on_hover_text(format!("{name} -> {}", dest.display()));
                    }
                });
        });
    }
    fn save(&mut self, rules: Rules) {
        match rules.save() {
            Ok(()) => {
                self.rules = rules;
                self.scan();
                self.log(GREEN, "Saved sweep-rules.json".into());
            }
            Err(e) => self.log(AMBER, e.to_string()),
        }
    }
    fn advanced(&mut self, ui: &mut Ui) {
        ScrollArea::vertical().show(ui, |ui| self.rule_cards(ui));
    }
    fn rule_cards(&mut self, ui: &mut Ui) {
        card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            title(ui, "Custom rules");
            ui.colored_label(
                MUTED,
                "Delete a rule to restore the default destination for that extension.",
            );
            ui.horizontal(|ui| {
                ui.add(
                    TextEdit::singleline(&mut self.ext)
                        .hint_text("Extension (jar)")
                        .margin(10),
                );
                ui.label("to");
                ui.add(
                    TextEdit::singleline(&mut self.folder)
                        .hint_text("Folder (Mods)")
                        .margin(10),
                );
                if primary(ui, "Save rule").clicked() {
                    let mut rules = self.rules.clone();
                    match rules.set(&self.ext, self.folder.trim()) {
                        Ok(()) => {
                            self.save(rules);
                            self.ext.clear();
                            self.folder.clear();
                        }
                        Err(e) => self.log(AMBER, e.to_string()),
                    }
                }
            });
            let mut remove = None;
            for (ext, folder) in self.rules.entries() {
                ui.separator();
                ui.horizontal(|ui| {
                    pill(ui, &format!(".{ext}"), LILAC);
                    ui.colored_label(MUTED, "goes to");
                    ui.label(folder);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.button("Delete").clicked() {
                            remove = Some(ext.clone());
                        }
                    });
                });
            }
            if let Some(ext) = remove {
                let mut rules = self.rules.clone();
                rules.remove(&ext);
                self.save(rules);
            }
        });
        card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            title(ui, "Default categories");
            for &(folder, exts) in DEFAULTS {
                ui.separator();
                ui.horizontal(|ui| {
                    let x = ui.cursor().left();
                    pill(ui, folder, tint(folder));
                    ui.add_space((x + 148. - ui.cursor().left()).max(0.));
                    ui.colored_label(
                        MUTED,
                        if exts.is_empty() {
                            "All remaining files".into()
                        } else {
                            exts.replace(' ', "    ")
                        },
                    );
                });
            }
        });
    }
    fn header(&mut self, ui: &mut Ui) {
        let max = ui.input(|i| i.viewport().maximized.unwrap_or(false));
        let drag = ui.interact(ui.max_rect(), ui.id().with("drag"), Sense::click_and_drag());
        if drag.drag_started() {
            ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
        }
        if drag.double_clicked() {
            ui.ctx().send_viewport_cmd(ViewportCommand::Maximized(!max));
        }
        ui.horizontal(|ui| {
            ui.image((self.logo.id(), vec2(38., 38.)));
            ui.label(RichText::new("Sweep").size(24.).strong().color(TEXT));
            pill(ui, "developed by 23wl", MUTED);
            ui.add_space((ui.available_width() - 540.) * 0.5);
            Frame::new()
                .fill(PANEL)
                .stroke((1., LINE))
                .corner_radius(24)
                .inner_margin(4)
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 2.;
                        for (advanced, label) in [(false, "Dashboard"), (true, "Advanced & Rules")]
                        {
                            let mut tab = Button::new(label).corner_radius(20).stroke(Stroke::NONE);
                            if self.advanced == advanced {
                                tab = tab.fill(BLUE);
                            }
                            if ui.add(tab).clicked() {
                                self.advanced = advanced;
                            }
                        }
                    });
                });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                for (label, cmd) in [
                    ("Close", ViewportCommand::Close),
                    ("Maximize / Restore", ViewportCommand::Maximized(!max)),
                    ("Minimize", ViewportCommand::Minimized(true)),
                ] {
                    let (r, resp) = ui.allocate_exact_size(vec2(34., 32.), Sense::click());
                    let p = ui.painter();
                    let c = r.center();
                    let stroke = Stroke::new(1.4_f32, TEXT);
                    if resp.hovered() {
                        p.rect_filled(
                            r,
                            6.,
                            if label == "Close" {
                                Color32::from_rgb(189, 53, 73)
                            } else {
                                HOVER
                            },
                        );
                    }
                    match label {
                        "Close" => {
                            for d in [vec2(5., 5.), vec2(5., -5.)] {
                                p.line_segment([c - d, c + d], stroke);
                            }
                        }
                        "Minimize" => {
                            p.line_segment([c - vec2(6., 0.), c + vec2(6., 0.)], stroke);
                        }
                        _ => {
                            p.rect_stroke(
                                Rect::from_center_size(c, vec2(11., 11.)),
                                2.,
                                stroke,
                                StrokeKind::Inside,
                            );
                        }
                    }
                    if resp.on_hover_text(label).clicked() {
                        ui.ctx().send_viewport_cmd(cmd);
                    }
                }
            });
        });
    }
}
impl eframe::App for Desktop {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        #[cfg(windows)]
        if let Some(tray) = &mut self.tray {
            tray.update(ctx);
        }
        while let Ok(event) = self.background.events.try_recv() {
            match event {
                WatchEvent::Running(on) => {
                    self.watch = on;
                    self.scan();
                    self.log(
                        MUTED,
                        if on {
                            "Auto-Watch resumed"
                        } else {
                            "Auto-Watch paused"
                        }
                        .into(),
                    );
                }
                WatchEvent::Moves(result) => self.result("Auto-Watch", result),
            }
        }
        if let Some(path) = ctx.input(|i| i.raw.dropped_files.iter().find_map(|f| f.path.clone())) {
            self.select(path);
        }
        TopBottomPanel::top("header")
            .exact_height(72.)
            .frame(
                Frame::new()
                    .fill(BG)
                    .inner_margin(Margin::symmetric(20, 14)),
            )
            .show(ctx, |ui| self.header(ui));
        TopBottomPanel::bottom("status")
            .exact_height(42.)
            .frame(
                Frame::new()
                    .fill(BG)
                    .inner_margin(Margin::symmetric(22, 10)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if let Some((c, msg)) = self.logs.back() {
                        let (r, _) = ui.allocate_exact_size(vec2(10., 10.), Sense::hover());
                        ui.painter().circle_filled(
                            r.center(),
                            4.,
                            if *c == MUTED { GREEN } else { *c },
                        );
                        ui.add(Label::new(RichText::new(msg).color(*c).size(14.)).truncate())
                            .on_hover_ui(|ui| {
                                for (c, m) in self.logs.iter().rev().take(6) {
                                    ui.colored_label(*c, m);
                                }
                            });
                    }
                });
            });
        if !self.advanced {
            SidePanel::left("targets")
                .exact_width(290.)
                .resizable(false)
                .frame(Frame::new().fill(BG).inner_margin(Margin {
                    left: 20,
                    right: 0,
                    top: 8,
                    bottom: 0,
                }))
                .show(ctx, |ui| self.sidebar(ui));
        }
        CentralPanel::default()
            .frame(Frame::new().fill(BG).inner_margin(Margin {
                left: 16,
                right: 20,
                top: 8,
                bottom: 0,
            }))
            .show(ctx, |ui| {
                if self.advanced {
                    self.advanced(ui)
                } else {
                    self.dashboard(ui)
                }
            });
    }
}
