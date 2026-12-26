use super::*;
fn icon(p: &Painter, c: Pos2, i: usize, col: Color32) {
    let stroke = Stroke::new(1.35_f32, col);
    let line = |pts: &[[f32; 2]]| {
        p.add(Shape::line(
            pts.iter().map(|q| c + vec2(q[0], q[1])).collect(),
            stroke,
        ));
    };
    let bx = |w: f32| {
        p.rect_stroke(
            Rect::from_center_size(c, Vec2::splat(w)),
            3,
            stroke,
            StrokeKind::Inside,
        );
    };
    match i {
        0 => line(&[
            [-3., 0.],
            [-3., -5.],
            [-1., -5.],
            [-1., 0.],
            [-1., -7.],
            [1., -7.],
            [1., 0.],
            [1., -5.],
            [3., -5.],
            [3., 1.],
            [3., -3.],
            [5., -3.],
            [5., 3.],
            [2., 7.],
            [-2., 7.],
            [-7., 1.],
            [-6., 0.],
            [-3., 2.],
        ]),
        1 => line(&[[-6., -7.], [7., 1.], [1., 2.], [-2., 7.], [-6., -7.]]),
        2 => bx(14.),
        3 => line(&[[0., -7.], [7., 0.], [0., 7.], [-7., 0.], [0., -7.]]),
        4 => {
            p.circle_stroke(c, 6., stroke);
        }
        5 => {
            line(&[[-6., 6.], [6., -6.], [6., 2.]]);
            line(&[[-2., -6.], [6., -6.]])
        }
        6 => line(&[
            [-7., 7.],
            [-6., 3.],
            [4., -7.],
            [7., -4.],
            [-3., 6.],
            [-7., 7.],
        ]),
        7 => {
            line(&[[-6., -4.], [-6., -6.], [6., -6.], [6., -4.]]);
            line(&[[0., -6.], [0., 6.]]);
            line(&[[-3., 6.], [3., 6.]])
        }
        8 => {
            bx(15.);
            line(&[[-6., 4.], [-2., 0.], [1., 3.], [4., 1.], [6., 3.]]);
            p.circle_filled(c + vec2(2., -3.), 1.3, col);
        }
        9 => line(&[
            [-2., 6.],
            [-7., 1.],
            [1., -7.],
            [7., -1.],
            [0., 6.],
            [-2., 6.],
            [7., 6.],
        ]),
        _ => {
            bx(14.);
            line(&[[-3., -2.], [3., -2.]]);
            line(&[[-3., 2.], [1., 2.]])
        }
    }
}
fn pill() -> Frame {
    Frame::new()
        .fill(palette().card)
        .stroke(Stroke::new(1.0_f32, palette().border))
        .shadow(Shadow {
            offset: [0, 2],
            blur: 10,
            spread: 0,
            color: Color32::from_black_alpha(if palette().bg.r() > 128 { 26 } else { 0 }),
        })
        .corner_radius(12)
        .inner_margin(4)
}
fn boxui(ctx: &Context, key: &str, pos: Pos2, f: impl FnOnce(&mut Ui)) {
    Area::new(Id::new(key))
        .movable(false)
        .order(Order::Middle)
        .fixed_pos(pos)
        .show(ctx, |ui| {
            pill().show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing = vec2(3., 1.);
                    f(ui);
                });
            });
        });
}
fn pick_opt(ui: &mut Ui, i: &mut usize, labels: &[&str]) -> bool {
    let old = *i;
    *i = (*i).min(labels.len() - 1);
    ComboBox::from_id_salt(labels[0])
        .width(91.)
        .selected_text(labels[*i])
        .show_ui(ui, |ui| {
            for (j, s) in labels.iter().enumerate() {
                ui.selectable_value(i, j, *s);
            }
        });
    old != *i
}
impl App {
    fn sidebar(&mut self, ctx: &Context) {
        SidePanel::left("side")
            .exact_width(252.)
            .resizable(false)
            .frame(Frame::new().fill(palette().panel).inner_margin(16))
            .show(ctx, |ui| {
                let full = ui.max_rect();
                let (head, _) = ui.allocate_exact_size(vec2(full.width(), 32.), Sense::hover());
                let mark = self.logo.get_or_insert_with(|| {
                    let src = image::load_from_memory(include_bytes!("../icon.png"))
                        .unwrap()
                        .to_rgba8();
                    ui.ctx().load_texture(
                        "arc-logo",
                        ColorImage::from_rgba_unmultiplied([256, 256], src.as_raw()),
                        TextureOptions::LINEAR,
                    )
                });
                ui.painter().image(
                    mark.id(),
                    Rect::from_center_size(head.left_center() + vec2(18., 0.), Vec2::splat(32.)),
                    Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
                    Color32::WHITE,
                );
                let mcp =
                    Rect::from_center_size(head.left_center() + vec2(88., 0.), vec2(68., 32.));
                let res = ui
                    .interact(mcp, ui.id().with("connect"), Sense::click())
                    .on_hover_text(tr("Подключить Codex или Claude", "Connect Codex or Claude"));
                let pal = palette();
                ui.painter()
                    .rect_filled(mcp, 8, if res.hovered() { pal.on } else { pal.card });
                center(ui.painter(), mcp.center(), "MCP", 13., pal.fg);
                if res.clicked() {
                    self.file_menu = None;
                    self.mode(1);
                    let focus = plan::index(self.p())
                        .into_iter()
                        .find(|(_, _, t)| t.uid == self.spotlight)
                        .map(|(_, _, t)| (t.uid.clone(), t.text.clone()));
                    self.connection = Some(connect::Connection::new(self.root.clone(), focus))
                }
                let settings =
                    Rect::from_center_size(head.right_center() - vec2(54., 0.), Vec2::splat(30.));
                if control(ui, settings, "settings", "", 0)
                    .on_hover_text(tr("Настройки", "Settings"))
                    .clicked()
                {
                    self.settings_open = true
                }
                let hide =
                    Rect::from_center_size(head.right_center() - vec2(15., 0.), vec2(30., 30.));
                if control(ui, hide, "panel", "", 0)
                    .on_hover_text(tr("Скрыть панель", "Hide sidebar"))
                    .clicked()
                {
                    self.side = false
                }
                ui.add_space(12.);
                let search = Frame::new()
                    .fill(palette().bg)
                    .corner_radius(9)
                    .stroke(Stroke::new(1_f32, palette().border))
                    .inner_margin(Margin {
                        left: 36,
                        right: 10,
                        top: 8,
                        bottom: 8,
                    })
                    .show(ui, |ui| {
                        let field = ui.add(
                            TextEdit::singleline(&mut self.query)
                                .frame(false)
                                .desired_width(f32::INFINITY)
                                .hint_text(
                                    RichText::new(tr("Поиск по картам", "Search maps"))
                                        .color(palette().dim),
                                ),
                        );
                        if ctx.input_mut(|i| i.consume_key(Modifiers::CTRL, Key::K)) {
                            field.request_focus()
                        }
                        field.has_focus()
                    });
                glyph(
                    ui.painter(),
                    search.response.rect.left_center() + vec2(17., 0.),
                    "search",
                    palette().dim,
                );
                if self.query.is_empty() && !search.inner {
                    rect(
                        ui.painter(),
                        Rect::from_center_size(
                            search.response.rect.right_center() - vec2(28., 0.),
                            vec2(40., 20.),
                        ),
                        5.,
                        palette().panel,
                        palette().border,
                    );
                    ui.painter().text(
                        search.response.rect.right_center() - vec2(28., 0.),
                        Align2::CENTER_CENTER,
                        "Ctrl K",
                        FontId::proportional(11.),
                        palette().dim,
                    );
                }
                ui.add_space(16.);
                let (section, _) = ui.allocate_exact_size(vec2(full.width(), 28.), Sense::hover());
                label(
                    ui.painter(),
                    section.left_center() + vec2(5., 0.),
                    tr("Проекты", "Projects"),
                    13.,
                    palette().dim,
                );
                if control(
                    ui,
                    Rect::from_center_size(
                        section.right_center() - vec2(15., 0.),
                        Vec2::splat(27.),
                    ),
                    "plus",
                    "",
                    0,
                )
                .on_hover_text(tr("Создать проект", "New project"))
                .clicked()
                {
                    self.open(Edit::Project(None, String::new()))
                }
                let dock = full.height() > 565.;
                if dock {
                    summary(
                        ui,
                        Rect::from_min_size(
                            full.left_bottom() - vec2(0., 90.),
                            vec2(full.width(), 88.),
                        ),
                        progress(self.p()),
                    );
                }
                let limit = full.bottom() - if dock { 105. } else { 0. };
                let mut clip = ui.clip_rect();
                clip.max.y = limit;
                ui.set_clip_rect(clip);
                let q = self.query.to_lowercase();
                let mut choice = None;
                ScrollArea::vertical()
                    .id_salt("projects")
                    .max_height((ui.available_height() * 0.28).max(44.))
                    .show(ui, |ui| {
                        for (i, p) in self.data.iter().enumerate() {
                            if !p.name.to_lowercase().contains(&q)
                                && !p.nodes.iter().any(|n| matches(n, &q))
                            {
                                continue;
                            }
                            let (r, res) = ui.allocate_exact_size(
                                vec2(ui.available_width(), 36.),
                                Sense::click(),
                            );
                            if self.idx == i || res.hovered() {
                                ui.painter().rect_filled(
                                    r,
                                    8,
                                    if self.idx == i {
                                        palette().on
                                    } else {
                                        palette().card
                                    },
                                );
                            }
                            let c = r.left_center();
                            glyph(
                                ui.painter(),
                                c + vec2(18., 0.),
                                "folder",
                                if self.idx == i {
                                    palette().acc
                                } else {
                                    palette().dim
                                },
                            );
                            nav_label(
                                r.width() - 84.,
                                ui.painter(),
                                c + vec2(36., 0.),
                                &p.name,
                                14.,
                                if self.idx == i {
                                    palette().acc
                                } else {
                                    palette().fg
                                },
                            );
                            ui.painter().text(
                                r.right_center() - vec2(8., 0.),
                                Align2::RIGHT_CENTER,
                                format!("{}%", percent(progress(p))),
                                FontId::proportional(12.),
                                palette().dim,
                            );
                            if res.clicked() {
                                choice = Some(i)
                            }
                            if res.secondary_clicked() {
                                self.menu =
                                    Some((res.interact_pointer_pos().unwrap(), Target::Project(i)))
                            }
                            res.on_hover_text(&p.name);
                        }
                    });
                if let Some(i) = choice {
                    self.select(i)
                }
                ui.add_space(8.);
                ui.separator();
                ui.add_space(8.);
                for (next, k, title) in [
                    (false, "route", tr("Этапы карты", "Stages")),
                    (true, "next", tr("Что делать дальше", "What’s next")),
                ] {
                    let r = Rect::from_min_size(ui.cursor().min, vec2(ui.available_width(), 36.));
                    let active = next == self.next_view;
                    if control(ui, r, k, title, if active { 1 } else { 0 }).clicked() {
                        self.next_view = next
                    }
                    if !next {
                        ui.painter().text(
                            r.right_center() - vec2(8., 0.),
                            Align2::RIGHT_CENTER,
                            self.p()
                                .nodes
                                .iter()
                                .filter(|n| n.stage())
                                .count()
                                .to_string(),
                            FontId::proportional(12.),
                            palette().dim,
                        );
                    }
                }
                if self.next_view {
                    self.agenda(ui, limit);
                    return;
                }
                if self.p().nodes.is_empty() {
                    ui.add_space(8.);
                    let r = Rect::from_min_size(ui.cursor().min, vec2(ui.available_width(), 36.));
                    if control(ui, r, "plus", tr("Добавить этап", "Add stage"), 0).clicked()
                    {
                        self.mode(11)
                    }
                    return;
                }
                ui.add_space(8.);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.;
                    for (i, (title, w)) in [
                        (tr("Все", "All"), 39.),
                        (tr("Мои", "Mine"), 42.),
                        (tr("В работе", "Active"), 76.),
                        (tr("Готово", "Done"), 62.),
                    ]
                    .iter()
                    .enumerate()
                    {
                        let (r, res) = ui.allocate_exact_size(vec2(*w, 30.), Sense::click());
                        if res.clicked() {
                            self.filter = i
                        }
                        let active = self.filter == i;
                        center(
                            ui.painter(),
                            r.center(),
                            title,
                            12.,
                            if active {
                                palette().acc
                            } else if res.hovered() {
                                palette().fg
                            } else {
                                palette().dim
                            },
                        );
                        ui.painter().line_segment(
                            [r.left_bottom(), r.right_bottom()],
                            Stroke::new(
                                if active { 2_f32 } else { 1_f32 },
                                if active {
                                    palette().acc
                                } else {
                                    palette().border
                                },
                            ),
                        );
                    }
                });
                ui.add_space(5.);
                ScrollArea::vertical()
                    .id_salt("stages")
                    .max_height((limit - ui.cursor().top()).max(24.))
                    .show(ui, |ui| {
                        for (i, n) in self.data[self.idx].nodes.iter().enumerate() {
                            let v = counts(&n.tasks);
                            if n.art == 6
                                || !matches(n, &q)
                                || ![true, v[2] > 0, v[1] > v[0], v[1] > 0 && v[1] == v[0]]
                                    [self.filter]
                            {
                                continue;
                            }
                            let (r, res) = ui.allocate_exact_size(
                                vec2(ui.available_width(), 32.),
                                Sense::click(),
                            );
                            if n.stage()
                                && matches!(self.drag, Some(Drag::Task(..)))
                                && ctx.input(|v| {
                                    v.pointer.interact_pos().is_some_and(|p| r.contains(p))
                                })
                            {
                                self.drop_side = Some(i);
                                ui.painter().rect_filled(r, 7, palette().on);
                            }
                            if res.hovered() || self.selected == Some(i) {
                                ui.painter().rect_filled(
                                    r,
                                    7,
                                    if self.selected == Some(i) {
                                        palette().on
                                    } else {
                                        palette().card
                                    },
                                );
                            }
                            let c = r.left_center();
                            if v[1] > 0 {
                                ring(ui.painter(), c + vec2(18., 0.), 7., v)
                            } else {
                                icon(ui.painter(), c + vec2(18., 0.), 6, palette().dim)
                            }
                            nav_label(
                                r.width() - 84.,
                                ui.painter(),
                                c + vec2(36., 0.),
                                &n.name,
                                13.,
                                palette().fg,
                            );
                            if v[1] > 0 {
                                ui.painter().text(
                                    r.right_center() - vec2(8., 0.),
                                    Align2::RIGHT_CENTER,
                                    format!("{}/{}", v[0], v[1]),
                                    FontId::proportional(12.),
                                    palette().dim,
                                );
                            }
                            if res.clicked() {
                                self.focus = Some(i)
                            }
                            if res.secondary_clicked() {
                                self.menu =
                                    Some((res.interact_pointer_pos().unwrap(), Target::Card(i)))
                            }
                            res.on_hover_text(&n.name);
                        }
                    });
            });
    }
    fn bars(&mut self, ctx: &Context) {
        let s = progress(self.p());

        TopBottomPanel::top("head")
            .exact_height(56.)
            .frame(
                Frame::new()
                    .fill(palette().panel)
                    .inner_margin(Margin::symmetric(16, 10)),
            )
            .show(ctx, |ui| {
                let r = ui.max_rect();
                let mut x = r.left();
                if !self.side {
                    if control(
                        ui,
                        Rect::from_min_size(r.min, Vec2::splat(34.)),
                        "panel",
                        "",
                        0,
                    )
                    .on_hover_text(tr("Показать панель", "Show sidebar"))
                    .clicked()
                    {
                        self.side = true
                    }
                    x += 45.;
                }
                let plus = Rect::from_min_size(r.right_top() - vec2(243., 0.), vec2(96., 36.));
                if control(ui, plus, "plus", tr("Этап", "Stage"), 2).clicked() {
                    self.mode(11)
                }
                let export = Rect::from_min_size(plus.min - vec2(148., 0.), vec2(140., 36.));
                let (main, arrow) = split(
                    ui,
                    export,
                    "export",
                    tr("Экспорт", "Export"),
                    self.file_menu.is_some(),
                );
                if main.clicked() {
                    self.file_menu = None;
                    self.export()
                }
                if arrow
                    .on_hover_text(tr("Экспорт и импорт карт", "Export and import maps"))
                    .clicked()
                {
                    self.file_menu = if self.file_menu.is_some() {
                        None
                    } else {
                        Some(Rect::from_min_max(
                            pos2(export.right() - 30., export.top()),
                            export.max,
                        ))
                    }
                }
                if r.width() > 740. {
                    label(
                        ui.painter(),
                        pos2(x, r.center().y),
                        tr("Проекты", "Projects"),
                        14.,
                        palette().dim,
                    );
                    label(
                        ui.painter(),
                        pos2(x + 76., r.center().y),
                        "/",
                        15.,
                        palette().dim,
                    );
                    x += 97.;
                }
                let compact = export.left() - x < 260.;
                let button = Rect::from_min_size(
                    export.min - vec2(if compact { 40. } else { 120. }, 0.),
                    vec2(if compact { 34. } else { 112. }, 36.),
                );
                if control(
                    ui,
                    button,
                    "context",
                    if compact {
                        ""
                    } else {
                        tr("Контекст", "Context")
                    },
                    1,
                )
                .on_hover_text(tr(
                    "Контекст проекта и профили агентов",
                    "Project context and agent profiles",
                ))
                .clicked()
                {
                    self.open(Edit::Context(self.p().arc_context.clone(), false))
                }
                let width = (button.left() - x - 55.).min(500.).max(60.);
                let mut job = eframe::egui::text::LayoutJob::simple_singleline(
                    self.p().name.clone(),
                    FontId::proportional(17.),
                    palette().fg,
                );
                job.wrap.max_width = width;
                job.wrap.max_rows = 1;
                job.wrap.break_anywhere = true;
                let text = ui.painter().layout_job(job);
                let size = text.size();
                let origin = pos2(x, r.center().y - size.y / 2.);
                ui.painter().galley(origin, text, palette().fg);
                let title = ui
                    .interact(
                        Rect::from_min_size(origin, size),
                        ui.id().with("title"),
                        Sense::click(),
                    )
                    .on_hover_text(&self.p().name);
                if title.secondary_clicked() {
                    self.menu = Some((
                        title.interact_pointer_pos().unwrap(),
                        Target::Project(self.idx),
                    ))
                }
                let edit =
                    Rect::from_center_size(pos2(x + size.x + 23., r.center().y), Vec2::splat(30.));
                window::caption(ui, r, edit.right() + 3., button.left() - 4.);
                if control(ui, edit, "pen", "", 0)
                    .on_hover_text(tr("Переименовать проект", "Rename project"))
                    .clicked()
                    || title.double_clicked()
                {
                    self.open(Edit::Project(Some(self.idx), self.p().name.clone()))
                }
            });
        TopBottomPanel::bottom("foot")
            .exact_height(33.)
            .frame(
                Frame::new()
                    .fill(palette().panel)
                    .inner_margin(Margin::symmetric(15, 6)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    if self.warning.is_empty() {
                        ui.label(
                            RichText::new(tr("● Сохранено", "● Saved"))
                                .size(12.)
                                .color(palette().green),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(
                                RichText::new(if english() {
                                    format!("My tasks  {}    ·    Progress  {}%", s[2], percent(s))
                                } else {
                                    format!(
                                        "Мои задачи  {}    ·    Прогресс  {}%",
                                        s[2],
                                        percent(s)
                                    )
                                })
                                .size(12.)
                                .color(palette().dim),
                            );
                        });
                    } else {
                        ui.colored_label(palette().red, &self.warning);
                    }
                });
            });
    }
    fn overlay(&mut self, ctx: &Context, r: Rect) {
        let c = r.center_top();
        let bottom = r.bottom() - 59.;
        let width = if r.width() > 560. { 35. } else { 29. };
        boxui(
            ctx,
            "tools",
            c + vec2(-(width + 3.) * 5.5 - 13., 18.),
            |ui| {
                for i in 0..11 {
                    let (btn, res) = ui.allocate_exact_size(vec2(width, 34.), Sense::click());
                    if self.tool == i || res.hovered() {
                        ui.painter().rect_filled(
                            btn,
                            10,
                            if self.tool == i {
                                palette().solid
                            } else {
                                palette().on
                            },
                        );
                    }
                    icon(
                        ui.painter(),
                        btn.center(),
                        i,
                        if self.tool == i {
                            palette().ink
                        } else {
                            palette().fg
                        },
                    );
                    if res.clicked() {
                        self.pick(i)
                    }
                    res.on_hover_text(names()[i]);
                    if i == 1 || i == 9 {
                        ui.separator();
                    }
                }
            },
        );
        if matches!(self.tool, 2 | 3 | 4 | 6) {
            boxui(ctx, "ink", c + vec2(-86., 70.), |u| {
                u.color_edit_button_srgba(&mut self.ink);
                u.add(Slider::new(&mut self.weight, 1.0..=7.).show_value(false));
            });
        }
        if self.tool == 5 {
            boxui(ctx, "links", c + vec2(-257., 70.), |u| {
                let mut changed = pick_opt(
                    u,
                    &mut self.style.curve,
                    &[
                        tr("Плавная", "Curved"),
                        tr("Прямая", "Straight"),
                        tr("Угловая", "Elbow"),
                    ],
                );
                changed |= pick_opt(
                    u,
                    &mut self.style.dash,
                    &[
                        tr("Сплошная", "Solid"),
                        tr("Пунктир", "Dashed"),
                        tr("Точки", "Dotted"),
                    ],
                );
                changed |= pick_opt(u, &mut self.style.heads, &["→", "↔", "←", "—"]);
                changed |= u
                    .selectable_value(&mut self.style.hard, false, tr("Связано", "Related"))
                    .changed();
                changed |= u
                    .selectable_value(&mut self.style.hard, true, tr("Сначала", "Required"))
                    .on_hover_text(tr(
                        "Нельзя начать вторую задачу до завершения первой",
                        "Finish the first task before starting the second",
                    ))
                    .changed();
                let mut col = color(&self.style.color);
                if u.color_edit_button_srgba(&mut col).changed() {
                    self.style.color = hex(col);
                    changed = true
                }
                if let Some(i) = self.edge {
                    if changed {
                        let v = serde_json::to_value(&self.style).unwrap();
                        let e = self.pm().edges[i].as_array_mut().unwrap();
                        e.truncate(2);
                        e.push(v);
                        self.commit()
                    }
                    if confirm_remove(u, tr("Удалить связь?", "Remove link?")) {
                        self.pm().edges.remove(i);
                        self.mode(1);
                        self.commit()
                    }
                }
            });
        }
        let tip = match self.tool {
            5 => {
                if self.edge.is_some() {
                    tr("Измени связь · Esc — готово", "Edit link · Esc to finish")
                } else if self.link.is_some() {
                    tr(
                        "Выбери зависимую задачу или этап",
                        "Select the dependent task or stage",
                    )
                } else {
                    tr(
                        "Выбери задачу или заголовок этапа",
                        "Select a task or stage heading",
                    )
                }
            }
            7 | 8 | 10 | 11 => tr(
                "Укажи место на карте · Esc — отмена",
                "Choose a position · Esc to cancel",
            ),
            9 => tr("Выбери элемент для удаления", "Select an item to remove"),
            _ => "",
        };
        if !tip.is_empty() {
            boxui(
                ctx,
                "tip",
                c + vec2(-101., if self.tool == 5 { 115. } else { 70. }),
                |u| {
                    u.label(RichText::new(tip).size(12.));
                },
            );
        }
        boxui(ctx, "zoom", pos2(r.left() + 18., bottom), |ui| {
            ui.spacing_mut().button_padding = vec2(8., 5.);
            ui.spacing_mut().interact_size = vec2(28., 28.);
            if ui
                .add_sized([25., 26.], Button::new("−").frame(false))
                .clicked()
            {
                self.zoom(0.8)
            }
            ui.label(format!("{}%", (self.z * 100.).round()));
            if ui
                .add_sized([25., 26.], Button::new("+").frame(false))
                .clicked()
            {
                self.zoom(1.25)
            }
            if ui
                .add(Button::new("⛶").frame(false))
                .on_hover_text(tr("Вся карта", "Fit to view"))
                .clicked()
            {
                self.fit = true
            }
        });
        boxui(ctx, "history", pos2(r.left() + 143., bottom), |u| {
            u.spacing_mut().interact_size = vec2(29., 28.);
            if u.add_enabled(
                !self.undo.is_empty(),
                Button::new("↶").frame(false).min_size(Vec2::splat(25.)),
            )
            .on_hover_text(tr("Отменить", "Undo"))
            .clicked()
            {
                self.history(true)
            }
            if u.add_enabled(
                !self.redo.is_empty(),
                Button::new("↷").frame(false).min_size(Vec2::splat(25.)),
            )
            .on_hover_text(tr("Повторить", "Redo"))
            .clicked()
            {
                self.history(false)
            }
        });
    }
    fn zoom(&mut self, f: f32) {
        let z = (self.z * f).clamp(0.02, 3.);
        self.offset *= z / self.z;
        self.z = z
    }
    fn keys(&mut self, ctx: &Context) {
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.menu = None;
            self.file_menu = None;
            if let Some(Drag::Move(i, orig)) = self.drag.take() {
                let n = &mut self.pm().nodes[i];
                n.x = orig.x;
                n.y = orig.y
            }
            self.mode(1);
            return;
        }
        if ctx.wants_keyboard_input()
            || self.menu.is_some()
            || self.file_menu.is_some()
            || self.drag.is_some()
        {
            return;
        }
        let ctrl = ctx.input(|i| i.modifiers.command);
        let key = |k| ctx.input(|i| i.key_pressed(k));
        if ctrl {
            if key(Key::Z) {
                self.history(!ctx.input(|i| i.modifiers.shift))
            }
            if key(Key::Y) {
                self.history(false)
            }
            if ctx.input(|i| i.focused) {
                ctx.request_repaint_after(Duration::from_millis(32));
                let down = unsafe {
                    windows_sys::Win32::UI::Input::KeyboardAndMouse::GetKeyState(0x56) < 0
                };
                let press = down && !self.paste_down;
                self.paste_down = down;
                if press
                    || key(Key::V)
                    || ctx.input(|i| i.events.iter().any(|e| matches!(e, Event::Paste(_))))
                {
                    if let Ok(im) = arboard::Clipboard::new().and_then(|mut c| c.get_image()) {
                        if let Some(rgba) = image::RgbaImage::from_raw(
                            im.width as u32,
                            im.height as u32,
                            im.bytes.into_owned(),
                        ) {
                            self.picture(image::DynamicImage::ImageRgba8(rgba))
                        }
                    }
                }
            }
        } else {
            self.paste_down = false;
            for (i, k) in [
                Key::H,
                Key::Num1,
                Key::Num2,
                Key::Num3,
                Key::Num4,
                Key::Num5,
                Key::Num6,
                Key::Num7,
                Key::Num8,
                Key::Num9,
                Key::Num0,
            ]
            .iter()
            .enumerate()
            {
                if key(*k) {
                    self.pick(i)
                }
            }
        }
    }
}
impl eframe::App for App {
    fn clear_color(&self, _: &Visuals) -> [f32; 4] {
        palette().bg.to_normalized_gamma_f32()
    }
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        self.frame(ctx)
    }
}
impl App {
    pub fn frame(&mut self, ctx: &Context) {
        if self.viewport_state.is_none() {
            ctx.send_viewport_cmd(ViewportCommand::Maximized(true));
        }
        self.appearance(ctx);
        self.resize_frame(ctx);
        ctx.request_repaint_after(Duration::from_secs(2));
        self.external();
        if ctx.input(|i| i.viewport().close_requested())
            && !self.exit_ok
            && (!self.warning.is_empty() || self.edit.is_some())
        {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            self.closing = true;
        }
        let modal = self.notice.is_some()
            || self.closing
            || self.connection.is_some()
            || self.edit.is_some()
            || self.settings_open
            || self.welcome
            || self.pending_delete.is_some();
        let edge_drag =
            !modal && self.menu.is_none() && self.file_menu.is_none() && window::edges(ctx);
        if !modal {
            if ctx.input_mut(|i| i.consume_key(Modifiers::CTRL, Key::Comma)) {
                self.settings_open = true;
            }
            self.keys(ctx)
        }
        self.drop_side = None;
        if self.side {
            self.sidebar(ctx)
        }
        self.bars(ctx);
        CentralPanel::default()
            .frame(Frame::new().fill(palette().bg))
            .show(ctx, |ui| {
                let r = ui.max_rect();
                let m = ctx.input(|i| i.pointer.interact_pos()).unwrap_or_default();
                let blocked = edge_drag
                    || modal
                    || self.menu.is_some()
                    || self.file_menu.is_some()
                    || ctx.memory(|m| m.any_popup_open())
                    || (m.y
                        < r.top()
                            + if self.tool == 5 {
                                156.
                            } else if self.tool > 1 {
                                114.
                            } else {
                                66.
                            }
                        && (m.x - r.center().x).abs() < if self.tool == 5 { 290. } else { 232. })
                    || (m.y > r.bottom() - 64. && m.x < r.left() + 230.)
                    || (r.width() > 730. && m.x > r.right() - 180. && m.y > r.bottom() - 122.);
                let empty = self.p().nodes.is_empty();
                let intro = empty && self.tool <= 1 && r.height() > 380.;
                let start = Rect::from_center_size(r.center() + vec2(0., 74.), vec2(194., 38.));
                self.board(ui, r, blocked || (intro && start.contains(m)));
                if empty {
                    journey(ui.painter(), r);
                }
                if intro {
                    let p = ui.painter();
                    let mid = r.center();

                    center(
                        p,
                        mid,
                        tr("Начните с первого этапа", "Start with a stage"),
                        if r.width() > 700. { 38. } else { 28. },
                        palette().fg,
                    );
                    center(
                        p,
                        mid + vec2(0., 31.),
                        tr(
                            "Затем добавьте задачи и свяжите их на карте",
                            "Add tasks and connect them on the map",
                        ),
                        14.,
                        palette().dim,
                    );
                    if ui
                        .put(
                            start,
                            Button::new(
                                RichText::new(tr("+  Выбрать место", "+  Choose position"))
                                    .color(palette().ink),
                            )
                            .fill(palette().solid),
                        )
                        .clicked()
                        && !blocked
                    {
                        self.mode(11)
                    }
                }
                self.overlay(ctx, r);
            });
        if self.closing || self.notice.is_some() {
            let p = palette();
            let mut cancel = ctx.input(|i| i.key_pressed(Key::Escape));
            let mut accept = false;
            Modal::new(Id::new("notice"))
                .frame(
                    Frame::window(&ctx.style())
                        .fill(p.card)
                        .corner_radius(16)
                        .inner_margin(22),
                )
                .show(ctx, |ui| {
                    ui.set_width(410.);
                    let title = if self.closing {
                        tr("Закрыть Arc?", "Close Arc?")
                    } else {
                        "Arc"
                    };
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(title).size(22.).color(p.fg));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            cancel |= ui.button("×").clicked();
                        });
                    });
                    ui.add_space(12.);
                    let body = if self.closing {
                        tr(
                            "Несохранённые изменения будут потеряны.",
                            "Unsaved changes will be lost.",
                        )
                    } else {
                        self.notice.as_deref().unwrap_or_default()
                    };
                    ScrollArea::vertical().max_height(220.).show(ui, |ui| {
                        ui.label(RichText::new(body).size(15.).color(p.fg));
                    });
                    ui.add_space(18.);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let (label, bg, fg) = if self.closing {
                            (
                                tr("Закрыть без сохранения", "Discard and close"),
                                Color32::from_rgb(180, 45, 65),
                                Color32::WHITE,
                            )
                        } else {
                            (tr("Понятно", "OK"), p.solid, p.ink)
                        };
                        accept = ui
                            .add_sized(
                                [108., 34.],
                                Button::new(RichText::new(label).color(fg)).fill(bg),
                            )
                            .clicked();
                        if self.closing {
                            cancel |= ui.button(tr("Отмена", "Cancel")).clicked();
                        }
                    });
                });
            if self.closing {
                if accept && !cancel {
                    self.exit_ok = true;
                    ctx.send_viewport_cmd(ViewportCommand::Close)
                }
                if cancel {
                    self.closing = false
                }
            } else if accept || cancel || ctx.input(|i| i.key_pressed(Key::Enter)) {
                self.notice = None
            }
            return;
        }
        if let Some(t) = self.pending_delete {
            self.delete_dialog(ctx, t);
            return;
        }
        if self.connection.is_some() {
            let profiles: Vec<_> = self
                .p()
                .arc_context
                .profiles
                .iter()
                .map(|pr| pr.name.clone())
                .collect();
            let name = self.p().name.clone();
            if self.connection.as_mut().unwrap().show(
                ctx,
                &self.root,
                &name,
                &profiles,
                !self.warning.is_empty(),
            ) {
                self.connection = None
            }
            return;
        }
        if self.welcome {
            self.welcome_dialog(ctx);
            return;
        }
        if self.settings_open {
            self.preferences(ctx);
            return;
        }
        if let Some(anchor) = self.file_menu {
            let mut action = None;
            let res = Area::new(Id::new("file-menu"))
                .pivot(Align2::RIGHT_TOP)
                .fixed_pos(anchor.right_bottom() + vec2(0., 6.))
                .order(Order::Foreground)
                .show(ctx, |ui| {
                    pill().show(ui, |ui| {
                        ui.spacing_mut().item_spacing = vec2(0., 2.);
                        for (i, (k, s)) in [
                            ("export", tr("Экспортировать в JSON…", "Export to JSON…")),
                            ("import", tr("Импортировать из JSON…", "Import from JSON…")),
                        ]
                        .iter()
                        .enumerate()
                        {
                            let row = Rect::from_min_size(ui.cursor().min, vec2(232., 34.));
                            if control(ui, row, k, s, 0).clicked() {
                                action = Some(i)
                            }
                        }
                    });
                });
            let outside = res.response.clicked_elsewhere()
                && !ctx
                    .input(|i| i.pointer.interact_pos())
                    .is_some_and(|p| anchor.contains(p));
            if let Some(i) = action {
                self.file_menu = None;
                if i == 0 {
                    self.export()
                } else {
                    self.import()
                }
            } else if outside {
                self.file_menu = None
            }
        }
        if let Some((pos, t)) = self.menu {
            let mut action = None;
            let res = Area::new(Id::new("context"))
                .fixed_pos(pos)
                .order(Order::Foreground)
                .show(ctx, |ui| {
                    pill().show(ui, |ui| {
                        for (i, s) in [
                            tr("✎   Редактировать", "✎   Edit"),
                            tr("◫   Дублировать", "◫   Duplicate"),
                            tr("×   Удалить", "×   Delete"),
                        ]
                        .iter()
                        .enumerate()
                        {
                            if ui
                                .add_sized(
                                    [170., 30.],
                                    Button::new(RichText::new(*s).color(if i == 2 {
                                        palette().red
                                    } else {
                                        palette().fg
                                    }))
                                    .frame(false),
                                )
                                .clicked()
                            {
                                action = Some(i)
                            }
                        }
                    });
                });
            if let Some(i) = action {
                self.context(t, i)
            } else if res.response.clicked_elsewhere()
                && !ctx.input(|i| i.pointer.secondary_clicked())
            {
                self.menu = None
            }
        }
        if self.edit.is_some() {
            if !matches!(self.edit, Some(Edit::Inline(..))) {
                ctx.layer_painter(LayerId::new(Order::Middle, Id::new("shade")))
                    .rect_filled(ctx.screen_rect(), 0, Color32::from_black_alpha(135));
            }
            self.form(ctx)
        }
    }
}
impl App {
    fn resize_frame(&mut self, ctx: &Context) {
        let state = ctx.input(|i| {
            (
                i.screen_rect().size(),
                i.viewport().maximized.unwrap_or(false),
                i.viewport().fullscreen.unwrap_or(false),
                i.pixels_per_point(),
            )
        });
        if self.viewport_state != Some(state) {
            self.viewport_state = Some(state);
            self.redraw = 4;
            if self.p().nodes.is_empty() {
                self.fit = true
            }
        }
        if self.redraw > 0 {
            self.redraw -= 1;
            ctx.request_repaint_after(Duration::from_millis(16));
        }
    }
    fn delete_dialog(&mut self, ctx: &Context, t: Target) {
        let (title, name, detail) = match t {
            Target::Project(i) => (
                tr("Удалить проект?", "Delete project?"),
                self.data[i].name.as_str(),
                tr(
                    "Все этапы, задачи и заметки проекта будут удалены.",
                    "All stages, tasks and notes in this project will be removed.",
                ),
            ),
            Target::Card(i) => (
                tr("Удалить элемент?", "Delete item?"),
                self.p().nodes[i].name.as_str(),
                tr(
                    "Элемент и его связи будут удалены с карты.",
                    "This item and its connections will be removed from the map.",
                ),
            ),
        };
        let p = palette();
        let mut cancel = ctx.input(|i| i.key_pressed(Key::Escape));
        let mut confirm = false;
        Modal::new(Id::new("remove-item"))
            .frame(
                Frame::window(&ctx.style())
                    .fill(p.card)
                    .corner_radius(18)
                    .inner_margin(24),
            )
            .show(ctx, |ui| {
                ui.set_width(374.);
                ui.spacing_mut().item_spacing = vec2(10., 12.);
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(38.), Sense::hover());
                    let c = r.center();
                    let painter = ui.painter();
                    painter.circle_filled(c, 19., p.red.gamma_multiply(0.16));
                    let st = Stroke::new(1.7_f32, p.red);
                    painter.rect_stroke(
                        Rect::from_center_size(c + vec2(0., 2.), vec2(14., 15.)),
                        3,
                        st,
                        StrokeKind::Inside,
                    );
                    for (w, y) in [(9., -6.), (3., -9.)] {
                        painter.line_segment([c + vec2(-w, y), c + vec2(w, y)], st);
                    }
                    for x in [-2., 2.] {
                        painter.line_segment([c + vec2(x, -2.), c + vec2(x, 5.)], st);
                    }
                    ui.label(RichText::new(title).size(22.));
                });
                ui.label(RichText::new(short(name, 85)).size(16.).color(p.fg));
                ui.label(RichText::new(detail).color(p.dim));
                ui.add_space(5.);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    confirm = ui
                        .add_sized(
                            [116., 36.],
                            Button::new(
                                RichText::new(tr("Удалить", "Delete")).color(Color32::WHITE),
                            )
                            .fill(Color32::from_rgb(185, 49, 66)),
                        )
                        .clicked();
                    cancel |= ui
                        .add_sized([104., 36.], Button::new(tr("Отмена", "Cancel")))
                        .clicked();
                });
            });
        if cancel || confirm {
            self.pending_delete = None;
            if confirm && !cancel {
                self.apply_action(t, 2)
            }
        }
    }
}

fn nav_label(width: f32, p: &Painter, pt: Pos2, text: &str, size: f32, color: Color32) {
    let mut job = eframe::egui::text::LayoutJob::simple_singleline(
        text.to_owned(),
        FontId::proportional(size),
        color,
    );
    job.wrap.max_width = width.max(1.);
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    let g = p.layout_job(job);
    p.galley(pt - vec2(0., g.size().y / 2.), g, color);
}
