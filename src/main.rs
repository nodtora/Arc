#![windows_subsystem = "windows"]
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use eframe::egui::*;
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    env, fs,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};
mod agenda;
mod design;
use design::*;
mod model;
mod plan;
use agenda::*;
use model::Style;
use model::*;
mod board;
mod connect;
mod metrics;
mod routing;
mod window;
use board::*;
mod forms;
mod panels;
mod settings;
use settings::*;
fn names() -> [&'static str; 12] {
    [
        tr("Рука", "Pan"),
        tr("Выбор", "Select"),
        tr("Прямоугольник", "Rectangle"),
        tr("Ромб", "Diamond"),
        tr("Овал", "Ellipse"),
        tr("Связь", "Connect"),
        tr("Карандаш", "Pencil"),
        tr("Текст", "Text"),
        tr("Изображение", "Image"),
        tr("Ластик", "Eraser"),
        tr("Заметка", "Note"),
        tr("Этап", "Stage"),
    ]
}
fn priorities() -> [&'static str; 4] {
    [
        tr("Без приоритета", "No priority"),
        tr("Низкий", "Low"),
        tr("Средний", "Medium"),
        tr("Высокий", "High"),
    ]
}
fn color(s: &str) -> Color32 {
    Color32::from_hex(s).unwrap_or(palette().acc)
}
fn hex(c: Color32) -> String {
    format!("#{:02x}{:02x}{:02x}", c.r(), c.g(), c.b())
}
fn owner(k: &str) -> (&'static str, Color32) {
    match k {
        "me" => (tr("Только я", "Me only"), palette().gold),
        "ai" => ("Codex", palette().acc),
        _ => (tr("Вместе", "Together"), palette().dim),
    }
}
fn confirm_remove(ui: &mut Ui, question: &str) -> bool {
    let mut confirmed = false;
    ui.menu_button("×", |ui| {
        ui.set_max_width(290.);
        ui.label(question);
        ui.horizontal(|ui| {
            if ui.button(tr("Отмена", "Cancel")).clicked() {
                ui.close_menu()
            }
            if ui
                .button(RichText::new(tr("Удалить", "Delete")).color(palette().red))
                .clicked()
            {
                confirmed = true;
                ui.close_menu()
            }
        });
    })
    .response
    .on_hover_text(question);
    confirmed
}
struct StartupError(String);
impl eframe::App for StartupError {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        let p = palette();
        CentralPanel::default()
            .frame(Frame::new().fill(p.card).inner_margin(24))
            .show(ctx, |ui| {
                ui.label(
                    RichText::new(tr("Не удалось открыть Arc", "Could not open Arc"))
                        .color(p.fg)
                        .size(21.),
                );
                ui.add_space(12.);
                ScrollArea::vertical().max_height(90.).show(ui, |ui| {
                    ui.label(RichText::new(&self.0).color(p.fg));
                });
                ui.add_space(12.);
                if ui
                    .add(
                        Button::new(RichText::new(tr("Закрыть", "Close")).color(p.ink))
                            .fill(p.solid),
                    )
                    .clicked()
                    || ctx.input(|i| i.key_pressed(Key::Escape))
                {
                    ctx.send_viewport_cmd(ViewportCommand::Close)
                }
            });
    }
}
fn main() {
    if let Err(e) = start() {
        let options = eframe::NativeOptions {
            viewport: ViewportBuilder::default()
                .with_inner_size([470., 225.])
                .with_decorations(false),
            ..Default::default()
        };
        let _ = eframe::run_native(
            "Arc",
            options,
            Box::new(move |_| Ok(Box::new(StartupError(e)))),
        );
    }
}
fn start() -> Result<(), String> {
    let dir = env::current_exe().unwrap().parent().unwrap().to_path_buf();
    let root = if dir.join("maps.json").exists() || dir.join("maps.json.bak").exists() {
        dir
    } else {
        dir.join("Data")
    };
    let first_run = !root.join("settings.json").exists();
    Settings::load(&root).activate();
    let key = hash(root.to_string_lossy().to_lowercase().as_bytes());
    let lock: Vec<u16> = format!("Local\\ArcMaps{}", key)
        .encode_utf16()
        .chain([0])
        .collect();
    unsafe {
        use windows_sys::Win32::{
            Foundation::{GetLastError, ERROR_ALREADY_EXISTS},
            System::Threading::CreateMutexW,
        };
        if CreateMutexW(std::ptr::null(), 0, lock.as_ptr()).is_null() {
            return Err(tr("Не удалось открыть хранилище", "Cannot open storage").into());
        }
        if GetLastError() == ERROR_ALREADY_EXISTS {
            return Err(tr("Arc уже открыт", "Arc is already open").into());
        }
    }
    fs::create_dir_all(&root).map_err(|e| e.to_string())?;
    let file = root.join("maps.json");
    if !file.exists() {
        if root.join("maps.json.bak").exists() {
            return Err(tr(
                "Проверьте резервную копию maps.json.bak",
                "Check the maps.json.bak backup",
            )
            .into());
        }
        atomic(&file, br#"[{"name":"Arc","nodes":[],"edges":[]}]"#).map_err(|e| e.to_string())?;
    }
    let b = fs::read(file).map_err(|e| e.to_string())?;
    let data = parse(&b)?;
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../icon.png")).unwrap();
    let native = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_icon(icon)
            .with_decorations(false)
            .with_resizable(true)
            .with_min_inner_size([800., 550.])
            .with_inner_size([1180., 760.])
            .with_maximized(true),
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };
    eframe::run_native(
        tr("Arc · Дорожные карты", "Arc · Roadmaps"),
        native,
        Box::new(move |cc| {
            let ctx = &cc.egui_ctx;
            let mut fonts = FontDefinitions::default();
            for name in ["seguisym", "segoeui"] {
                if let Ok(b) = fs::read(
                    PathBuf::from(env::var_os("WINDIR").unwrap()).join(format!("Fonts/{name}.ttf")),
                ) {
                    fonts
                        .font_data
                        .insert(name.into(), FontData::from_owned(b).into());
                    fonts
                        .families
                        .get_mut(&FontFamily::Proportional)
                        .unwrap()
                        .insert(0, name.into());
                }
            }
            ctx.set_fonts(fonts);

            ctx.style_mut(|s| {
                s.animation_time = 0.07;
                s.spacing.button_padding = vec2(8., 5.);
                s.spacing.item_spacing = vec2(6., 5.);
                s.override_font_id = Some(FontId::proportional(14.));
            });
            let mut app = App::new(data, root, hash(&b));
            app.welcome = first_run;
            Ok(Box::new(app))
        }),
    )
    .map_err(|e| e.to_string())
}
type Snap = (Vec<Project>, usize);
enum Edit {
    Context(Workspace, bool),
    Project(Option<usize>, String),
    Card(Option<usize>, Node),
    Inline(usize, PathT, bool, Task, Pos2),
}
#[derive(Clone, Copy)]
enum Target {
    Project(usize),
    Card(usize),
}
struct App {
    notice: Option<String>,
    closing: bool,
    exit_ok: bool,
    pending_delete: Option<Target>,
    viewport_state: Option<(Vec2, bool, bool, f32)>,
    redraw: u8,
    prefs: Settings,
    settings_open: bool,
    connection: Option<connect::Connection>,
    file_menu: Option<Rect>,
    welcome: bool,
    applied: Option<Settings>,
    logo: Option<TextureHandle>,
    data: Vec<Project>,
    idx: usize,
    root: PathBuf,
    rev: String,
    prev: Snap,
    undo: Vec<Snap>,
    redo: Vec<Snap>,
    poll: Instant,
    warning: String,
    side: bool,
    query: String,
    filter: usize,
    selected: Option<usize>,
    focus: Option<usize>,
    fit: bool,
    z: f32,
    offset: Vec2,
    tool: usize,
    ink: Color32,
    weight: f32,
    link: Option<u64>,
    next_view: bool,
    spotlight: String,
    edge: Option<usize>,
    style: Style,
    drag: Option<Drag>,
    edit: Option<Edit>,
    fresh: bool,
    menu: Option<(Pos2, Target)>,
    textures: HashMap<String, TextureHandle>,
    pic: Option<(String, f32)>,
    paste_down: bool,
    drop_side: Option<usize>,
}
impl App {
    fn new(data: Vec<Project>, root: PathBuf, rev: String) -> Self {
        Self {
            notice: None,
            closing: false,
            exit_ok: false,
            pending_delete: None,
            viewport_state: None,
            redraw: 0,
            prefs: Settings::load(&root),
            settings_open: false,
            connection: None,
            file_menu: None,
            welcome: false,
            applied: None,
            logo: None,
            prev: (data.clone(), 0),
            data,
            root,
            rev,
            idx: 0,
            undo: vec![],
            redo: vec![],
            poll: Instant::now(),
            warning: String::new(),
            side: true,
            query: String::new(),
            filter: 0,
            selected: None,
            focus: None,
            fit: true,
            z: 1.,
            offset: Vec2::ZERO,
            tool: 1,
            ink: palette().acc,
            weight: 3.,
            link: None,
            next_view: false,
            spotlight: String::new(),
            edge: None,
            style: Style {
                color: String::new(),
                ..Default::default()
            },
            drag: None,
            edit: None,
            fresh: false,
            menu: None,
            textures: HashMap::new(),
            pic: None,
            paste_down: false,
            drop_side: None,
        }
    }
    fn p(&self) -> &Project {
        &self.data[self.idx]
    }
    fn pm(&mut self) -> &mut Project {
        &mut self.data[self.idx]
    }
    fn select(&mut self, i: usize) {
        self.idx = i;
        self.prev.1 = i;
        self.spotlight.clear();
        self.textures.clear();
        self.selected = None;
        self.focus = None;
        self.fit = true;
        self.filter = 0;
        self.mode(1);
        self.menu = None;
        self.edit = None
    }
    fn mode(&mut self, t: usize) {
        self.tool = t;
        self.drag = None;
        self.link = None;
        self.style.from_task.clear();
        self.style.to_task.clear();
        self.edge = None
    }
    fn notify(&mut self, text: &str) {
        self.notice = Some(text.to_owned())
    }
    fn commit(&mut self) {
        let previous = self
            .prev
            .0
            .iter()
            .find(|p| p.name == self.data[self.idx].name);
        plan::normalize_after(&mut self.data[self.idx], false, previous);
        if let Some(old) = self.prev.0.iter().find(|p| p.name == self.p().name) {
            if let Some(reason) = plan::check_change(old, self.p()) {
                self.data = self.prev.0.clone();
                self.select(self.prev.1);
                self.notify(&reason);
                return;
            }
        }
        let snap = std::mem::replace(&mut self.prev, (self.data.clone(), self.idx));
        self.undo.push(snap);
        if self.undo.len() > 40 {
            self.undo.remove(0);
        }
        self.redo.clear();
        self.save()
    }
    fn save(&mut self) {
        let f = self.root.join("maps.json");
        let res = (|| -> Result<(), String> {
            let old = fs::read(&f).map_err(|e| e.to_string())?;
            if hash(&old) != self.rev {
                return Err(tr(
                    "Файл изменён извне. Сохраните свою версию через «Экспорт».",
                    "External changes detected. Export your version to keep it.",
                )
                .into());
            }
            let b = serde_json::to_vec(&self.data).map_err(|e| e.to_string())?;
            atomic(&f.with_extension("json.bak"), &old)
                .and_then(|_| atomic(&f, &b))
                .map_err(|e| e.to_string())?;
            self.rev = hash(&b);
            Ok(())
        })();
        self.warning = res.err().unwrap_or_default()
    }
    fn history(&mut self, back: bool) {
        let snap = if back {
            self.undo.pop()
        } else {
            self.redo.pop()
        };
        if let Some((v, i)) = snap {
            let old = std::mem::replace(&mut self.prev, (v.clone(), i));
            if back {
                self.redo.push(old)
            } else {
                self.undo.push(old)
            }
            self.data = v;
            self.select(i.min(self.data.len() - 1));
            self.save()
        }
    }
    fn external(&mut self) {
        if self.poll.elapsed() < Duration::from_secs(2)
            || self.edit.is_some()
            || self.drag.is_some()
            || self.pending_delete.is_some()
            || self.menu.is_some()
            || self.connection.is_some()
            || self.file_menu.is_some()
        {
            return;
        }
        self.poll = Instant::now();
        if !self.warning.is_empty() && !self.warning.starts_with(tr("Ошибка чтения", "Read error"))
        {
            self.save();
            return;
        }
        if let Ok(b) = fs::read(self.root.join("maps.json")) {
            if self.rev != hash(&b) || self.warning.starts_with(tr("Ошибка чтения", "Read error"))
            {
                if let Ok(v) = parse(&b) {
                    let i = v.iter().position(|p| p.name == self.p().name).unwrap_or(0);
                    self.warning.clear();
                    self.rev = hash(&b);
                    self.prev = (v.clone(), i);
                    self.data = v;
                    self.undo.clear();
                    self.redo.clear();
                    self.select(i);
                } else {
                    self.warning = tr("Ошибка чтения карты", "Read error for map").into()
                }
            }
        } else {
            self.warning = tr("Ошибка чтения карты", "Read error for map").into()
        }
    }
    fn open(&mut self, e: Edit) {
        self.mode(1);
        self.edit = Some(e);
        self.fresh = true
    }
    fn picture(&mut self, img: image::DynamicImage) {
        self.textures.clear();
        let img = if img.width().max(img.height()) > 1800 {
            img.thumbnail(1800, 1800)
        } else {
            img
        };
        let mut buf = std::io::Cursor::new(Vec::new());
        if img.write_to(&mut buf, image::ImageFormat::WebP).is_err() {
            self.notify(tr(
                "Не удалось преобразовать изображение",
                "Could not convert image",
            ));
            return;
        }
        let bytes = buf.into_inner();
        let id = hash(&bytes);
        let dir = self.root.join("media");
        if let Err(e) =
            fs::create_dir_all(&dir).and_then(|_| atomic(&dir.join(format!("{id}.webp")), &bytes))
        {
            self.notify(&e.to_string());
            return;
        }
        self.pic = Some((id, img.height() as f32 / img.width() as f32));
        self.mode(8)
    }
    fn pick(&mut self, i: usize) {
        if i == 8 {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter(
                    tr("Изображения", "Images"),
                    &["png", "jpg", "jpeg", "webp", "gif"],
                )
                .pick_file()
            {
                match image::open(path) {
                    Ok(img) => self.picture(img),
                    Err(e) => self.notify(&e.to_string()),
                }
            }
        } else {
            self.mode(i)
        }
    }
    fn export(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .set_file_name("Arc.json")
            .add_filter("JSON", &["json"])
            .save_file()
        {
            if path.to_string_lossy().to_lowercase()
                == self.root.join("maps.json").to_string_lossy().to_lowercase()
            {
                self.notify(tr("Выберите отдельный файл", "Select a separate file"));
                return;
            }
            if let Err(e) = export(&self.root, self.data.clone(), &path) {
                self.notify(&e)
            }
        }
    }
    fn import(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("JSON", &["json"])
            .pick_file()
        {
            match self.import_file(&path) {
                Ok(n) if n > 1 => self.notify(&if english() {
                    format!("Imported projects: {n}")
                } else {
                    format!("Импортировано проектов: {n}")
                }),
                Ok(_) => {}
                Err(e) => self.notify(&e),
            }
        }
    }
    fn import_file(&mut self, path: &Path) -> Result<usize, String> {
        if fs::metadata(path).map_err(|e| e.to_string())?.len() > 256 << 20 {
            return Err(tr("Файл слишком большой", "File is too large").into());
        }
        let b = fs::read(path).map_err(|e| e.to_string())?;
        let names: Vec<String> = self.data.iter().map(|p| p.name.clone()).collect();
        let new = import(&self.root, &b, &names)?;
        let (count, first) = (new.len(), self.data.len());
        self.data.extend(new);
        self.idx = first;
        self.query.clear();
        self.commit();
        self.select(self.idx);
        Ok(count)
    }
    fn context(&mut self, t: Target, a: usize) {
        self.mode(1);
        self.menu = None;
        if a == 2 {
            self.pending_delete = Some(t);
            return;
        }
        self.apply_action(t, a)
    }
    fn apply_action(&mut self, t: Target, a: usize) {
        match t {
            Target::Project(i) => {
                let name = self.data[i].name.clone();
                if a == 0 {
                    self.open(Edit::Project(Some(i), name));
                    return;
                }
                if a == 1 {
                    let mut p = self.data[i].clone();
                    p.name = if english() {
                        format!("{name} · copy")
                    } else {
                        format!("{name} · копия")
                    };
                    let mut j = 2;
                    while self.data.iter().any(|q| q.name == p.name) {
                        p.name = if english() {
                            format!("{name} · copy {j}")
                        } else {
                            format!("{name} · копия {j}")
                        };
                        j += 1
                    }
                    self.data.push(p);
                    self.idx = self.data.len() - 1;
                    self.query.clear()
                } else {
                    self.data.remove(i);
                    if self.data.is_empty() {
                        self.data.push(Project {
                            name: tr("Новый проект", "New project").into(),
                            ..Default::default()
                        })
                    }
                    self.idx = if self.idx > i {
                        self.idx - 1
                    } else {
                        self.idx.min(self.data.len() - 1)
                    }
                }
                self.commit();
                self.select(self.idx)
            }
            Target::Card(i) => {
                let mut n = self.p().nodes[i].clone();
                if a == 0 {
                    self.open(Edit::Card(Some(i), n));
                    return;
                }
                if a == 1 {
                    n.id = self.p().id();
                    n.x += 36.;
                    n.y += 48.;
                    let base = n.name.clone();
                    n.name.push_str(tr(" · копия", " · copy"));
                    let mut j = 2;
                    while self.p().nodes.iter().any(|a| a.name == n.name) {
                        n.name = if english() {
                            format!("{base} · copy {j}")
                        } else {
                            format!("{base} · копия {j}")
                        };
                        j += 1
                    }
                    self.query.clear();
                    self.pm().nodes.push(n);
                    self.focus = Some(self.p().nodes.len() - 1)
                } else {
                    self.pm().delete(i);
                    self.selected = None;
                    self.focus = None
                }
                self.commit()
            }
        }
    }
}

#[cfg(test)]
mod tests;
