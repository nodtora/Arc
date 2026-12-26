use super::*;
struct Run {
    app: App,
    ctx: Context,
    time: f64,
    commands: Vec<ViewportCommand>,
}
impl Run {
    fn new() -> Self {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join(format!(
                "test-{:?}-{}",
                std::thread::current().id(),
                std::process::id()
            ));
        fs::create_dir_all(&root).unwrap();
        let b = include_bytes!("../test.json");
        fs::write(root.join("maps.json"), b).unwrap();
        let data = parse(b).unwrap();
        let mut r = Self {
            app: App::new(data, root, hash(b)),
            ctx: Context::default(),
            time: 0.,
            commands: vec![],
        };
        for _ in 0..4 {
            r.frame(vec![])
        }
        r
    }
    fn frame(&mut self, events: Vec<Event>) {
        self.time += 0.08;
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1440., 900.))),
            events,
            time: Some(self.time),
            ..Default::default()
        };
        let out = self.ctx.run(input, |ctx| self.app.frame(ctx));
        self.commands
            .extend(out.viewport_output.into_values().flat_map(|o| o.commands));
    }
    fn button(&mut self, p: Pos2, b: bool) {
        self.frame(vec![
            Event::PointerMoved(p),
            Event::PointerButton {
                pos: p,
                button: PointerButton::Primary,
                pressed: b,
                modifiers: Default::default(),
            },
        ])
    }
    fn click(&mut self, p: Pos2) {
        self.frame(vec![Event::PointerMoved(p)]);
        self.button(p, true);
        self.button(p, false);
        self.frame(vec![])
    }
    fn drag(&mut self, p: Pos2, q: Pos2) {
        self.button(p, true);
        self.frame(vec![Event::PointerMoved(q)]);
        self.button(q, false);
        self.frame(vec![])
    }
    fn pos(&self, i: usize, x: f32, y: f32) -> Pos2 {
        let n = &self.app.p().nodes[i];
        pos2(846., 460.5) + self.app.offset + (n.pos().to_vec2() + vec2(x, y)) * self.app.z
    }
    fn enter(&mut self) {
        self.frame(vec![Event::Key {
            key: Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        }]);
        self.frame(vec![Event::Key {
            key: Key::Enter,
            physical_key: None,
            pressed: false,
            repeat: false,
            modifiers: Default::default(),
        }]);
    }
}
#[test]
fn task_click() {
    let mut r = Run::new();
    let p = r.pos(0, 32., 126.);
    r.click(p);
    assert_eq!(progress(r.app.p())[0], 0);
    r.click(p);
    assert_eq!(progress(r.app.p())[0], 1);
    r.app.history(true);
    assert_eq!(progress(r.app.p())[0], 0);
    r.app.history(false);
    assert_eq!(progress(r.app.p())[0], 1);
}
#[test]
fn inline() {
    let mut r = Run::new();
    r.click(r.pos(0, 95., 126.));
    if let Some(Edit::Inline(_, _, _, t, _)) = &mut r.app.edit {
        t.text = "АБВ".into()
    } else {
        panic!("inline")
    };
    r.enter();
    assert_eq!(r.app.p().nodes[0].tasks[0].text, "АБВ");
}
#[test]
fn task_drag() {
    let mut r = Run::new();
    let original = r.app.p().nodes[0].tasks[0].text.clone();
    r.drag(r.pos(0, 54., 126.), r.pos(1, 63., 126.));
    let n = &r.app.p().nodes[1];
    assert_eq!(n.tasks[0].children[0].text, original);
    assert_eq!(r.app.p().nodes[0].tasks.len(), 1);
}
#[test]
fn collapse() {
    let mut r = Run::new();
    r.click(r.pos(0, 249., 25.));
    assert!(r.app.p().nodes[0].collapsed);
    r.click(r.pos(0, 249., 25.));
    assert!(!r.app.p().nodes[0].collapsed)
}
#[test]
fn arrow() {
    let mut r = Run::new();
    r.app.mode(5);
    r.click(r.pos(0, 32., 126.));
    r.click(r.pos(3, 60., 80.));
    assert_eq!(progress(r.app.p())[0], 1);
    assert_eq!(r.app.p().edges.len(), 5)
}
#[test]
fn art() {
    let mut r = Run::new();
    for i in [3, 4, 2, 6] {
        r.app.mode(i);
        r.drag(pos2(365., 180.), pos2(530., 260.));
        assert_eq!(r.app.p().nodes.last().unwrap().art, i as u8)
    }
    assert_eq!(r.app.p().nodes.len(), 8)
}
#[test]
fn toolbar() {
    let mut r = Run::new();
    r.click(pos2(846. - 76., 95.));
    assert_eq!(r.app.tool, 3);
    r.click(pos2(846. + 76., 95.));
    assert_eq!(r.app.tool, 7);
}
#[test]
fn move_card() {
    let mut r = Run::new();
    let p = r.pos(0, 100., 55.);
    r.drag(p, p + vec2(64., 20.));
    assert_eq!(r.app.p().nodes[0].x, 64.);
}
#[test]
fn image_export() {
    let mut r = Run::new();
    r.app
        .picture(image::load_from_memory(include_bytes!("../icon.png")).unwrap());
    r.click(pos2(400., 240.));
    let p = r.app.root.join("export.json");
    export(&r.app.root, r.app.data.clone(), &p).unwrap();
    let q = parse(&fs::read(p).unwrap()).unwrap();
    assert!(!q[0].nodes.last().unwrap().image.is_empty());
}
#[test]
fn save_and_conflict() {
    let mut r = Run::new();
    r.app.context(Target::Project(0), 1);
    let f = r.app.root.join("maps.json");
    let b = fs::read(&f).unwrap();
    assert_eq!(parse(&b).unwrap().len(), 2);
    fs::write(&f, include_bytes!("../test.json")).unwrap();
    r.app.context(Target::Card(0), 1);
    assert!(!r.app.warning.is_empty());
    assert_eq!(fs::read(&f).unwrap(), include_bytes!("../test.json"));
}
#[test]
fn external() {
    let mut r = Run::new();
    let file = r.app.root.join("maps.json");
    let mut d = r.app.data.clone();
    d[0].name = "Снаружи".into();
    fs::write(&file, serde_json::to_vec(&d).unwrap()).unwrap();
    r.app.poll = Instant::now() - Duration::from_secs(3);
    r.frame(vec![]);
    assert_eq!(r.app.p().name, "Снаружи");
}
#[test]
fn projects() {
    let mut r = Run::new();
    r.app.open(Edit::Project(None, "Новая карта".into()));
    r.frame(vec![]);
    r.enter();
    assert_eq!(r.app.p().name, "Новая карта");
    r.app.history(true);
    assert_eq!(r.app.data.len(), 1);
    r.app.history(false);
    assert_eq!(r.app.data.len(), 2);
}
#[test]
fn create_stage() {
    let mut r = Run::new();
    r.app.mode(11);
    r.click(pos2(350., 305.));
    assert!(matches!(r.app.edit, Some(Edit::Card(None, _))));
}

#[test]
fn empty_project() {
    let mut r = Run::new();
    r.app.pm().nodes.clear();
    r.app.pm().edges.clear();
    r.app.fit = true;
    r.frame(vec![]);
    assert!(r.app.offset.is_finite());
    r.click(pos2(1230., 25.));
    assert_eq!(r.app.tool, 11);
    r.click(pos2(580., 260.));
    assert!(matches!(r.app.edit, Some(Edit::Card(None, _))))
}
#[test]
fn stage_editor() {
    let mut r = Run::new();
    r.click(r.pos(0, 221., 24.));
    assert!(matches!(r.app.edit, Some(Edit::Card(Some(0), _))));
}
#[test]
fn subtask() {
    let mut r = Run::new();
    r.click(r.pos(0, 264., 126.));
    if let Some(Edit::Inline(_, _, true, t, _)) = &mut r.app.edit {
        t.text = "Проверка".into();
        t.priority = 3;
        t.due = "2027-01-03".into()
    } else {
        panic!("add child")
    };
    r.enter();
    let t = &r.app.p().nodes[0].tasks[0];
    assert!(!t.done);
    assert_eq!(t.children[0].priority, 3);
    r.click(r.pos(0, 32., 126.));
    assert!(r.app.p().nodes[0].tasks[0].children[0].done)
}
#[test]
fn hand() {
    let mut r = Run::new();
    r.app.pick(0);
    let q = r.pos(0, 66., 125.);
    let x = r.app.offset.x;
    r.drag(q, q + vec2(80., 120.));
    assert_eq!(r.app.offset.x, x + 80.);
}
#[test]
fn create_note() {
    let mut r = Run::new();
    r.app.mode(10);
    r.click(pos2(615., 240.));
    if let Some(Edit::Card(None, n)) = &r.app.edit {
        assert_eq!(n.kind, 10)
    } else {
        panic!("note")
    }
}
#[test]
fn context() {
    let mut r = Run::new();
    let p = r.pos(0, 77., 50.);
    for pressed in [true, false] {
        r.frame(vec![
            Event::PointerMoved(p),
            Event::PointerButton {
                pos: p,
                button: PointerButton::Secondary,
                pressed,
                modifiers: Default::default(),
            },
        ])
    }
    r.frame(vec![]);
    assert!(matches!(r.app.menu, Some((_, Target::Card(0)))));
    r.click(p + vec2(61., 52.));
    assert_eq!(r.app.p().nodes.len(), 5);
}
#[test]
fn zoom() {
    let mut r = Run::new();
    let q = pos2(600., 390.);
    r.frame(vec![
        Event::PointerMoved(q),
        Event::MouseWheel {
            unit: MouseWheelUnit::Point,
            delta: vec2(0., -50.),
            modifiers: Default::default(),
        },
    ]);
    assert!(r.app.z < 1.)
}
#[test]
fn old_progress_area_is_canvas() {
    let mut r = Run::new();
    r.app.mode(0);
    let before = r.app.offset;
    r.drag(pos2(630., 826.), pos2(666., 826.));
    assert_ne!(before, r.app.offset);
    assert!(r.app.selected.is_none());
}
#[test]
fn retains_extensions() {
    let mut r = Run::new();
    r.app
        .pm()
        .extra
        .insert("userData".into(), serde_json::json!({"x":1}));
    r.app.commit();
    let d = parse(&fs::read(r.app.root.join("maps.json")).unwrap()).unwrap();
    assert_eq!(d[0].extra["userData"]["x"], 1);
}
#[test]
fn task_dependencies() {
    let mut p = Project::default();
    p.nodes.push(Node {
        id: 1,
        tasks: vec![task("A"), task("B"), task("C")],
        ..Default::default()
    });
    plan::normalize(&mut p, true);
    let mut s = Style {
        from_task: p.nodes[0].tasks[0].uid.clone(),
        to_task: p.nodes[0].tasks[1].uid.clone(),
        ..Default::default()
    };
    p.connect(1, 1, &s);
    assert!(plan::blockers(&p).is_empty());
    s.hard = true;
    p.connect(1, 1, &s);
    assert_eq!(plan::blockers(&p).len(), 1);
    let old = p.clone();
    plan::set(&mut p.nodes[0].tasks[1], 1);
    assert!(plan::check_change(&old, &p).is_some());
    check(&mut p.nodes[0].tasks[0], true);
    assert!(plan::check_change(&old, &p).is_none());
    std::mem::swap(&mut s.from_task, &mut s.to_task);
    p.connect(1, 1, &s);
    assert!(plan::problem(&p).is_some());
}
#[test]
fn status_roundtrip() {
    let mut p = Project::default();
    p.nodes.push(Node {
        tasks: (0..5)
            .map(|s| {
                let mut t = task("a");
                plan::set(&mut t, s);
                t
            })
            .collect(),
        ..Default::default()
    });
    let maps = parse(&serde_json::to_vec(&[p]).unwrap()).unwrap();
    assert_eq!(
        plan::next(&maps[0]).iter().map(|r| r.3).collect::<Vec<_>>(),
        [0, 1, 2, 3]
    );
    assert_eq!(progress(&maps[0])[0], 1);
}
#[test]
fn task_wire_gesture() {
    let mut r = Run::new();
    r.app.mode(5);
    r.click(r.pos(0, 55., 126.));
    r.click(r.pos(1, 55., 126.));
    let p = r.app.p();
    let e = p.edges.last().unwrap();
    assert_eq!(e[2]["from_task"], p.nodes[0].tasks[0].uid);
    assert_eq!(e[2]["to_task"], p.nodes[1].tasks[0].uid);
}
#[test]
fn first_stage_prompt() {
    let mut r = Run::new();
    r.app.pm().nodes.clear();
    r.app.pm().edges.clear();
    r.frame(vec![]);
    r.click(pos2(846., 534.));
    assert_eq!(r.app.tool, 11);
}
#[test]
fn toggle_navigation() {
    let mut r = Run::new();
    r.click(pos2(223., 30.));
    assert!(!r.app.side);
    r.click(pos2(33., 27.));
    assert!(r.app.side);
    r.click(pos2(1230., 25.));
    assert_eq!(r.app.tool, 11);
}
#[test]
fn project_add_button() {
    let mut r = Run::new();
    r.click(pos2(223., 135.));
    assert!(matches!(r.app.edit, Some(Edit::Project(None, _))));
}
#[test]
fn settings_button_and_storage() {
    let mut r = Run::new();
    let data = r.app.root.join("maps.json");
    let b = fs::read(&data).unwrap();
    r.click(pos2(184., 30.));
    assert!(r.app.settings_open);
    let s = Settings {
        en: true,
        light: true,
        accent: [46, 78, 255],
        scale: 125,
    };
    s.save(&r.app.root).unwrap();
    let restored = Settings::load(&r.app.root);
    assert!(s == restored);
    r.app.prefs = restored;
    r.frame(vec![]);
    r.frame(vec![]);
    assert_eq!(plan::labels()[0], "Planned");
    assert_eq!(names()[1], "Select");
    assert_eq!(palette().solid, Color32::from_rgb(46, 78, 255));
    assert_eq!(fs::read(data).unwrap(), b);
    Settings::default().activate();
}
#[test]
fn settings_bad_input() {
    let r = Run::new();
    let path = r.app.root.join("settings.json");
    fs::write(&path, "bad").unwrap();
    assert!(Settings::load(&r.app.root) == Settings::default());
    fs::write(path, r#"{"scale":0,"en":true}"#).unwrap();
    let v = Settings::load(&r.app.root);
    assert!(v.en);
    assert_eq!(v.scale, 80)
}
#[test]
fn language_control_persists() {
    let mut r = Run::new();
    r.click(pos2(184., 30.));
    r.frame(vec![]);
    let pos = r
        .ctx
        .data_mut(|d| d.get_temp::<Pos2>(Id::new("language-position")))
        .unwrap();
    r.click(pos);
    assert!(r.app.prefs.en);
    let saved = Settings::load(&r.app.root);
    assert!(saved.en);
    let reopened = App::new(r.app.data.clone(), r.app.root.clone(), r.app.rev.clone());
    assert!(reopened.prefs.en);
    Settings::default().activate();
}
#[test]
fn empty_canvas_stays_still() {
    let mut r = Run::new();
    r.app.pm().nodes.clear();
    r.app.pm().edges.clear();
    r.app.fit = true;
    r.frame(vec![]);
    let origin = r.app.offset;
    r.button(pos2(500., 300.), true);
    r.frame(vec![Event::PointerMoved(pos2(680., 295.))]);
    assert!(r.app.drag.is_none());
    assert_eq!(r.app.offset, origin);
}
#[test]
fn cancel_removal_keeps_data() {
    let mut r = Run::new();
    let before = serde_json::to_vec(&r.app.data).unwrap();
    r.app.context(Target::Project(0), 2);
    assert!(r.app.pending_delete.is_some());
    r.frame(vec![]);
    r.frame(vec![Event::Key {
        key: Key::Escape,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Default::default(),
    }]);
    assert!(r.app.pending_delete.is_none());
    assert_eq!(before, serde_json::to_vec(&r.app.data).unwrap());
}

#[test]
fn window_controls() {
    let mut r = Run::new();
    r.commands.clear();
    r.click(pos2(1323., 27.));
    assert!(r
        .commands
        .iter()
        .any(|c| matches!(c, ViewportCommand::Minimized(true))));
    r.click(pos2(1364., 27.));
    assert!(r
        .commands
        .iter()
        .any(|c| matches!(c, ViewportCommand::Maximized(true))));
    r.click(pos2(1405., 27.));
    assert!(r
        .commands
        .iter()
        .any(|c| matches!(c, ViewportCommand::Close)));
}
#[test]
fn standard_default() {
    let s = Settings::default();
    assert!(s.light);
    assert_eq!(s.accent, [46, 78, 255]);
}
#[test]
fn welcome_blocks_then_saves() {
    let mut r = Run::new();
    let path = r.app.root.join("settings.json");
    let _ = fs::remove_file(&path);
    r.app.welcome = true;
    r.app.prefs.en = true;
    r.frame(vec![]);
    assert!(r.app.welcome);
    assert!(!path.exists());
    r.ctx.input_mut(|_| {});
    r.app.welcome = false;
    r.app.prefs.save(&r.app.root).unwrap();
    assert!(Settings::load(&r.app.root).en);
    Settings::default().activate();
}

#[test]
fn import_roundtrip() {
    let mut r = Run::new();
    r.app
        .picture(image::load_from_memory(include_bytes!("../icon.png")).unwrap());
    r.click(pos2(400., 240.));
    let file = r.app.root.join("exchange.json");
    export(&r.app.root, r.app.data.clone(), &file).unwrap();
    let before = r.app.data.len();
    let names: Vec<_> = r.app.data.iter().map(|p| p.name.clone()).collect();
    assert_eq!(r.app.import_file(&file).unwrap(), before);
    assert_eq!(r.app.data.len(), before * 2);
    assert_eq!(r.app.idx, before);
    assert!(r.app.data[before..]
        .iter()
        .all(|p| !names.contains(&p.name)));
    let img = r
        .app
        .data
        .iter()
        .flat_map(|p| p.nodes.iter())
        .filter(|n| n.art == 8)
        .last()
        .unwrap();
    assert!(img.image.is_empty() && img.asset.len() == 64);
    assert!(bytes(&r.app.root, img).is_some());
    let saved = parse(&fs::read(r.app.root.join("maps.json")).unwrap()).unwrap();
    assert_eq!(saved.len(), before * 2);
    r.app.history(true);
    assert_eq!(r.app.data.len(), before);
}
#[test]
fn import_single_and_names() {
    let mut r = Run::new();
    let file = r.app.root.join("solo.json");
    fs::write(&file, r#"{"name":"Solo","nodes":[],"edges":[]}"#).unwrap();
    assert_eq!(r.app.import_file(&file).unwrap(), 1);
    assert_eq!(r.app.p().name, "Solo");
    assert_eq!(r.app.import_file(&file).unwrap(), 1);
    assert_eq!(r.app.p().name, "Solo · импорт");
    assert_eq!(r.app.import_file(&file).unwrap(), 1);
    assert_eq!(r.app.p().name, "Solo · импорт 2");
}
#[test]
fn import_rejects_foreign_json() {
    let mut r = Run::new();
    let file = r.app.root.join("foreign.json");
    let count = r.app.data.len();
    for text in ["{}", "[]", "[1]", r#"[{"a":1}]"#, "not json", "42"] {
        fs::write(&file, text).unwrap();
        assert!(r.app.import_file(&file).is_err(), "{text}");
    }
    assert!(r.app.import_file(&r.app.root.join("missing.json")).is_err());
    assert_eq!(r.app.data.len(), count);
}
#[test]
fn file_menu_opens_and_closes() {
    let mut r = Run::new();
    assert!(r.app.file_menu.is_none());
    r.click(pos2(1155., 27.));
    assert!(r.app.file_menu.is_some());
    r.click(pos2(1155., 27.));
    assert!(r.app.file_menu.is_none());
    r.click(pos2(1155., 27.));
    assert!(r.app.file_menu.is_some());
    r.frame(vec![Event::Key {
        key: Key::Escape,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Default::default(),
    }]);
    assert!(r.app.file_menu.is_none());
}
#[test]
fn mcp_button_does_not_change_map() {
    let mut r = Run::new();
    let before = fs::read(r.app.root.join("maps.json")).unwrap();
    r.click(pos2(102., 30.));
    assert!(r.app.connection.is_some());
    r.frame(vec![Event::Key {
        key: Key::Escape,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Default::default(),
    }]);
    assert!(r.app.connection.is_none());
    assert_eq!(before, fs::read(r.app.root.join("maps.json")).unwrap());
}
#[test]
fn icon_matches_largest_ico_entry() {
    let bytes = include_bytes!("../Arc.ico");
    let count = u16::from_le_bytes([bytes[4], bytes[5]]) as usize;
    let read =
        |offset: usize| u32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap()) as usize;
    let last = 6 + 16 * (count - 1);
    let at = read(last + 12);
    assert_eq!(
        &bytes[at..at + read(last + 8)],
        include_bytes!("../icon.png")
    );
}

#[test]
fn public_demo_next_step() {
    let r = Run::new();
    let maps = import(&r.app.root, include_bytes!("../demo/Night-Radio.json"), &[]).unwrap();
    let project = &maps[0];
    assert_eq!(project.nodes.len(), 3);
    assert_eq!(project.edges.len(), 2);
    assert_eq!(plan::blockers(project).len(), 1);
}

#[test]
fn legacy_ids_survive_unrelated_insertion() {
    let mut p = Project {
        nodes: vec![Node {
            id: 3,
            tasks: vec![task("A"), task("B")],
            ..Default::default()
        }],
        ..Default::default()
    };
    let mut first = p.clone();
    plan::normalize(&mut first, true);
    p.nodes[0].tasks.insert(0, task("new"));
    plan::normalize(&mut p, true);
    assert_eq!(p.nodes[0].tasks[2].uid, first.nodes[0].tasks[1].uid);
    assert_eq!(
        parse(&serde_json::to_vec(&[&p]).unwrap()).unwrap()[0].nodes[0].tasks[2].uid,
        p.nodes[0].tasks[2].uid
    );
}
#[test]
fn dangling_required_source_is_never_ready() {
    let p=parse(br#"[{"nodes":[{"id":1,"tasks":[{"uid":"b","text":"B"}]}],"edges":[[99,1,{"hard":true}]]}]"#).unwrap();
    assert_eq!(plan::next(&p[0])[0].3, 3);
    assert!(plan::causes(&p[0])["b"][0].unknown);
}

#[test]
fn keep_broken_link_until_explicit_repair() {
    let mut p=parse(br#"[{"nodes":[{"id":1,"tasks":[{"uid":"b","text":"B"}]}],"edges":[[1,1,{"hard":true,"from_task":"missing","to_task":"b"}]]}]"#).unwrap().remove(0);
    let old = p.clone();
    plan::normalize_after(&mut p, false, Some(&old));
    assert_eq!(p.edges, old.edges);
    assert_eq!(plan::next(&p)[0].3, 3);
}

#[test]
fn inherited_decision_keeps_parent_uid() {
    let p=parse(br#"[{"nodes":[{"id":1,"tasks":[{"uid":"a","text":"A","status":"decision","children":[{"uid":"b","text":"B"}]}]}]}]"#).unwrap().remove(0);
    assert_eq!(plan::causes(&p)["b"][0].uid.as_deref(), Some("a"));
}

#[test]
fn profile_backup_with_media() {
    let mut r = Run::new();
    r.app
        .picture(image::load_from_memory(include_bytes!("../icon.png")).unwrap());
    r.click(pos2(400., 240.));
    let mut space = Workspace::default();
    space.sections.push(Section {
        title: "Цель".into(),
        text: "Demo".into(),
        ..Default::default()
    });
    space.profiles.push(Profile {
        name: "QA".into(),
        sections: vec![0],
        ..Default::default()
    });
    r.app.open(Edit::Context(space.clone(), false));
    r.frame(vec![]);
    r.app.open(Edit::Context(space.clone(), true));
    r.frame(vec![]);
    r.app.pm().arc_context = space;
    r.app.pm().nodes[0].tasks.push(Task {
        arc_tags: "Код, QA".into(),
        ..task("Check")
    });
    r.app.commit();
    let dir = r.app.root.clone();
    let maps = dir.join("maps.json");
    let original = fs::read(&maps).unwrap();
    let saved = parse(&original).unwrap();
    assert!(matches(&saved[0].nodes[0], "#код"));
    assert_eq!(saved[0].arc_context.profiles[0].sections, [0]);
    r.app.pm().arc_context.remove_section(0);
    r.app.commit();
    fs::copy(dir.join("maps.json.bak"), &maps).unwrap();
    let restored = parse(&fs::read(&maps).unwrap()).unwrap();
    assert_eq!(restored[0].arc_context.sections[0].text, "Demo");
    assert!(matches(&restored[0].nodes[0], "#qa"));
    let out = dir.join("restored.json");
    export(&dir, restored, &out).unwrap();
    assert!(!parse(&fs::read(out).unwrap()).unwrap()[0]
        .nodes
        .last()
        .unwrap()
        .image
        .is_empty());
}
