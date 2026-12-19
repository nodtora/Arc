use super::*;
use std::cell::Cell;
#[derive(Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Settings {
    pub en: bool,
    pub light: bool,
    pub accent: [u8; 3],
    pub scale: u16,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            en: false,
            light: true,
            accent: [46, 78, 255],
            scale: 100,
        }
    }
}
pub const ACCENTS: [[u8; 3]; 6] = [
    [189, 238, 157],
    [46, 78, 255],
    [157, 133, 255],
    [252, 139, 92],
    [250, 116, 158],
    [55, 193, 172],
];
#[derive(Clone, Copy)]
pub struct Palette {
    pub bg: Color32,
    pub panel: Color32,
    pub card: Color32,
    pub border: Color32,
    pub fg: Color32,
    pub dim: Color32,
    pub acc: Color32,
    pub green: Color32,
    pub gold: Color32,
    pub red: Color32,
    pub on: Color32,
    pub ink: Color32,
    pub solid: Color32,
}
thread_local! {static THEME:Cell<Palette>=Cell::new(Settings::default().colors());static EN:Cell<bool>=const{Cell::new(false)};}
pub fn palette() -> Palette {
    THEME.with(Cell::get)
}
pub fn english() -> bool {
    EN.with(Cell::get)
}
pub fn tr(ru: &'static str, en: &'static str) -> &'static str {
    if english() {
        en
    } else {
        ru
    }
}
impl Settings {
    pub fn load(root: &Path) -> Self {
        let mut prefs: Self = fs::read(root.join("settings.json"))
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        prefs.scale = prefs.scale.clamp(80, 150);
        prefs
    }
    pub fn save(&self, root: &Path) -> std::io::Result<()> {
        atomic(
            &root.join("settings.json"),
            &serde_json::to_vec_pretty(self)?,
        )
    }
    pub fn activate(self) {
        THEME.with(|p| p.set(self.colors()));
        EN.with(|e| e.set(self.en))
    }
    fn colors(self) -> Palette {
        let c = Color32::from_rgb;
        let [r, g, b] = self.accent;
        let solid = c(r, g, b);
        let lum = (0.2126 * r as f32 + 0.7152 * g as f32 + 0.0722 * b as f32) / 255.;
        let ink = if lum > 0.54 {
            c(13, 17, 14)
        } else {
            Color32::WHITE
        };
        let (bg, panel, card, border, fg, dim, green, gold, red) = if self.light {
            (
                c(240, 239, 228),
                c(245, 244, 235),
                c(255, 254, 248),
                c(211, 211, 201),
                c(31, 32, 31),
                c(92, 94, 90),
                c(0, 120, 87),
                c(154, 88, 0),
                c(181, 42, 59),
            )
        } else {
            (
                c(17, 17, 17),
                c(23, 24, 27),
                c(31, 33, 39),
                c(54, 59, 74),
                c(238, 241, 248),
                c(158, 166, 184),
                c(99, 215, 171),
                c(255, 198, 122),
                c(255, 137, 158),
            )
        };
        let mix = |a: Color32, b: Color32, t: f32| {
            let v = |x: u8, y: u8| (x as f32 * (1. - t) + y as f32 * t) as u8;
            c(v(a.r(), b.r()), v(a.g(), b.g()), v(a.b(), b.b()))
        };
        let acc = if self.light && lum > 0.46 {
            mix(solid, fg, 0.59)
        } else if !self.light && lum < 0.58 {
            mix(solid, fg, 0.46)
        } else {
            solid
        };
        Palette {
            bg,
            panel,
            card,
            border,
            fg,
            dim,
            acc,
            solid,
            ink,
            green,
            gold,
            red,
            on: mix(panel, solid, 0.15),
        }
    }
}
impl App {
    pub fn appearance(&mut self, ctx: &Context) {
        if self.applied == Some(self.prefs) {
            return;
        }
        self.prefs.activate();
        let p = palette();
        let mut v = if self.prefs.light {
            Visuals::light()
        } else {
            Visuals::dark()
        };
        v.window_fill = p.card;
        v.panel_fill = p.panel;
        v.extreme_bg_color = p.bg;
        v.selection.bg_fill = p.on;
        v.selection.stroke = Stroke::new(1_f32, p.acc);
        v.override_text_color = Some(p.fg);
        v.window_stroke = Stroke::new(1_f32, p.border);
        v.widgets.noninteractive.bg_stroke = v.window_stroke;
        for w in [
            &mut v.widgets.inactive,
            &mut v.widgets.hovered,
            &mut v.widgets.active,
        ] {
            w.corner_radius = 7.into();
            w.bg_stroke = Stroke::NONE;
            w.bg_fill = p.on;
            w.weak_bg_fill = p.on;
        }
        v.widgets.inactive.weak_bg_fill = p.border;
        v.widgets.inactive.bg_fill = p.card;
        ctx.set_visuals(v);
        ctx.send_viewport_cmd(ViewportCommand::Title(
            tr("Arc · Дорожные карты", "Arc · Roadmaps").into(),
        ));
        let scale = self.prefs.scale as f32 / 100.;
        ctx.send_viewport_cmd(ViewportCommand::MinInnerSize(vec2(800., 550.) * scale));
        ctx.set_zoom_factor(scale);
        self.applied = Some(self.prefs);
    }
    pub fn welcome_dialog(&mut self, ctx: &Context) {
        let old = self.prefs;
        let s = &mut self.prefs;
        let p = palette();
        let mut done = ctx.input(|i| i.key_pressed(Key::Enter));
        Modal::new(Id::new("welcome"))
            .frame(
                Frame::window(&ctx.style())
                    .fill(p.card)
                    .corner_radius(16)
                    .inner_margin(22),
            )
            .show(ctx, |ui| {
                ui.set_width(410.);
                ui.spacing_mut().item_spacing = vec2(8., 12.);
                ui.label(RichText::new(tr("Добро пожаловать в Arc", "Welcome to Arc")).size(24.));
                ui.label(
                    RichText::new(tr("Welcome to Arc", "Добро пожаловать в Arc"))
                        .size(14.)
                        .color(p.dim),
                );
                ui.label(
                    RichText::new(tr(
                        "Выберите язык и тему. Их можно изменить позже в настройках (Ctrl+,).",
                        "Choose a language and theme. You can change them later in Settings (Ctrl+,).",
                    ))
                    .color(p.dim),
                );
                ui.separator();
                ui.label("Язык / Language");
                ui.horizontal(|u| {
                    u.selectable_value(&mut s.en, false, "Русский");
                    u.selectable_value(&mut s.en, true, "English");
                });
                ui.label(tr("Тема", "Theme"));
                ui.horizontal(|u| {
                    u.selectable_value(&mut s.light, false, tr("Тёмная", "Dark"));
                    u.selectable_value(&mut s.light, true, tr("Светлая", "Light"));
                    if u.button(tr("Стандартная", "Default")).clicked() {
                        s.light = true;
                        s.accent = [46, 78, 255]
                    }
                });
                ui.label(tr("Акцентный цвет", "Accent color"));
                ui.horizontal(|u| {
                    for rgb in ACCENTS {
                        let (r, res) = u.allocate_exact_size(Vec2::splat(28.), Sense::click());
                        let c = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
                        u.painter().circle_filled(r.center(), 11., c);
                        if s.accent == rgb {
                            u.painter()
                                .circle_stroke(r.center(), 13., Stroke::new(1.3_f32, p.fg));
                        }
                        if res.clicked() {
                            s.accent = rgb
                        }
                    }
                    u.separator();
                    u.color_edit_button_srgb(&mut s.accent)
                        .on_hover_text(tr("Свой цвет", "Custom color"));
                });
                ui.separator();
                ui.with_layout(Layout::right_to_left(Align::Center), |u| {
                    if u.add(
                        Button::new(RichText::new(tr("Продолжить", "Continue")).color(p.ink))
                            .fill(p.solid),
                    )
                    .clicked()
                    {
                        done = true
                    }
                });
            });
        if done {
            self.welcome = false;
            if let Err(e) = self.prefs.save(&self.root) {
                self.notify(&e.to_string())
            }
        } else if old != self.prefs {
            ctx.request_repaint()
        }
    }
    pub fn preferences(&mut self, ctx: &Context) {
        let old = self.prefs;
        let s = &mut self.prefs;
        let p = palette();
        let mut close = ctx.input(|i| i.key_pressed(Key::Escape));
        Modal::new(Id::new("preferences"))
            .frame(
                Frame::window(&ctx.style())
                    .fill(p.card)
                    .corner_radius(16)
                    .inner_margin(22),
            )
            .show(ctx, |ui| {
                ui.set_width(410.);
                ui.spacing_mut().item_spacing = vec2(8., 12.);
                ui.horizontal(|ui| {
                    ui.label(RichText::new(tr("Настройки", "Settings")).size(24.));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.button("×").clicked() {
                            close = true
                        }
                    });
                });
                ui.separator();
                ui.label(tr("Язык интерфейса", "Language"));
                ui.horizontal(|u| {
                    u.selectable_value(&mut s.en, false, "Русский");
                    let _english = u.selectable_value(&mut s.en, true, "English");
                    #[cfg(test)]
                    ctx.data_mut(|d| {
                        d.insert_temp(Id::new("language-position"), _english.rect.center())
                    });
                });
                ui.label(tr("Тема", "Theme"));
                ui.horizontal(|u| {
                    u.selectable_value(&mut s.light, false, tr("Тёмная", "Dark"));
                    u.selectable_value(&mut s.light, true, tr("Светлая", "Light"));
                    if u.button(tr("Стандартная", "Default")).clicked() {
                        s.light = true;
                        s.accent = [46, 78, 255]
                    }
                });
                ui.label(tr("Акцентный цвет", "Accent color"));
                ui.horizontal(|u| {
                    for rgb in ACCENTS {
                        let (r, res) = u.allocate_exact_size(Vec2::splat(28.), Sense::click());
                        let c = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
                        u.painter().circle_filled(r.center(), 11., c);
                        if s.accent == rgb {
                            u.painter()
                                .circle_stroke(r.center(), 13., Stroke::new(1.3_f32, p.fg));
                        }
                        if res.clicked() {
                            s.accent = rgb
                        }
                    }
                    u.separator();
                    u.label(RichText::new(hex(p.solid)).size(12.).color(p.dim));
                    u.color_edit_button_srgb(&mut s.accent)
                        .on_hover_text(tr("Свой цвет", "Custom color"));
                });
                ui.label(tr("Размер интерфейса", "Interface size"));
                ui.horizontal(|u| {
                    for n in [80, 90, 100, 110, 125, 150] {
                        u.selectable_value(&mut s.scale, n, format!("{n}%"));
                    }
                });
                ui.separator();
                ui.horizontal(|u| {
                    if u.button(tr("Сбросить", "Reset")).clicked() {
                        *s = Settings::default()
                    }
                    u.with_layout(Layout::right_to_left(Align::Center), |u| {
                        if u.add(
                            Button::new(RichText::new(tr("Готово", "Done")).color(p.ink))
                                .fill(p.solid),
                        )
                        .clicked()
                        {
                            close = true
                        }
                    });
                });
            });
        if old != *s {
            if let Err(e) = s.save(&self.root) {
                *s = old;
                self.notify(&e.to_string())
            }
            ctx.request_repaint()
        }
        if close {
            self.settings_open = false
        }
    }
}
