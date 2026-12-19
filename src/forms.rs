use super::*;
fn fields(ui: &mut Ui, prio: &mut usize, due: &mut String) {
    ui.horizontal_wrapped(|u| {
        ComboBox::from_id_salt("priority")
            .selected_text(priorities()[(*prio).min(3)])
            .show_ui(u, |u| {
                for (i, p) in priorities().iter().enumerate() {
                    u.selectable_value(prio, i, *p);
                }
            });
        let r = u.add(
            TextEdit::singleline(due)
                .hint_text(tr("ГГГГ-ММ-ДД", "YYYY-MM-DD"))
                .desired_width(90.),
        );
        r.on_hover_text(tr("Срок выполнения", "Due date"));
        u.menu_button("▦", |ui| {
            let now = chrono::Local::now().date_naive();
            use chrono::Datelike;
            let base = chrono::NaiveDate::parse_from_str(due, "%Y-%m-%d")
                .unwrap_or(now)
                .with_day(1)
                .unwrap();
            let id = ui.id().with("month");
            let mut day = ui
                .data_mut(|d| d.get_temp::<chrono::NaiveDate>(id))
                .unwrap_or(base);
            ui.horizontal(|u| {
                if u.button("‹").clicked() {
                    day = day - chrono::Months::new(1)
                }
                u.label(day.format("%m / %Y").to_string());
                if u.button("›").clicked() {
                    day = day + chrono::Months::new(1)
                }
            });
            ui.data_mut(|d| d.insert_temp(id, day));
            Grid::new("days").spacing([2., 3.]).show(ui, |u| {
                for label in [
                    tr("Пн", "Mo"),
                    tr("Вт", "Tu"),
                    tr("Ср", "We"),
                    tr("Чт", "Th"),
                    tr("Пт", "Fr"),
                    tr("Сб", "Sa"),
                    tr("Вс", "Su"),
                ] {
                    u.label(label);
                }
                u.end_row();
                for _ in 0..day.weekday().num_days_from_monday() {
                    u.label("");
                }
                for i in 1..=31 {
                    if let Some(date) = day.with_day(i) {
                        if u.selectable_label(date.to_string() == *due, i.to_string())
                            .clicked()
                        {
                            *due = date.to_string();
                            u.close_menu()
                        }
                        if date.weekday().number_from_monday() == 7 {
                            u.end_row()
                        }
                    }
                }
            });
            if ui.button(tr("Снять срок", "Clear date")).clicked() {
                due.clear();
                ui.close_menu()
            }
        });
    });
}
fn assignee(ui: &mut Ui, s: &mut String) {
    ComboBox::from_id_salt("who")
        .width(95.)
        .selected_text(owner(s).0)
        .show_ui(ui, |u| {
            for id in ["me", "ai", "both"] {
                u.selectable_value(s, id.into(), owner(id).0);
            }
        });
}
fn branches(ui: &mut Ui, ts: &mut Vec<Task>) {
    let mut remove = None;
    for (i, t) in ts.iter_mut().enumerate() {
        ui.push_id(i, |ui| {
            ui.separator();
            ui.horizontal(|u| {
                let mut b = t.done;
                if u.checkbox(&mut b, "").changed() {
                    check(t, b)
                }
                u.add(
                    TextEdit::singleline(&mut t.text)
                        .hint_text(tr("Что сделать?", "What needs doing?"))
                        .desired_width((u.available_width() - 150.).max(95.)),
                );
                assignee(u, &mut t.owner);
                if confirm_remove(
                    u,
                    tr(
                        "Убрать задачу со всеми подзадачами?",
                        "Remove this task and all subtasks?",
                    ),
                ) {
                    remove = Some(i)
                }
            });
            task_status(ui, t);
            ui.horizontal_wrapped(|u| {
                fields(u, &mut t.priority, &mut t.due);
                if u.button(tr("+ Подзадача", "+ Subtask")).clicked() {
                    t.children.push(Task {
                        owner: t.owner.clone(),
                        ..task("")
                    });
                    t.collapsed = false
                }
            });
            if !t.children.is_empty() {
                ui.indent("sub", |ui| branches(ui, &mut t.children));
            }
        });
    }
    if let Some(i) = remove {
        ts.remove(i);
    }
    sync(ts)
}
fn valid(d: &str) -> bool {
    d.is_empty() || chrono::NaiveDate::parse_from_str(d, "%Y-%m-%d").is_ok()
}
fn clean(ts: &mut Vec<Task>) -> bool {
    ts.retain(|t| !t.text.trim().is_empty() || !t.children.is_empty());
    ts.iter_mut()
        .all(|t| !t.text.trim().is_empty() && valid(&t.due) && clean(&mut t.children))
}
impl App {
    pub fn form(&mut self, ctx: &Context) {
        let Some(mut edit) = self.edit.take() else {
            return;
        };
        let mut ok = false;
        let mut cancel = ctx.input(|i| i.key_pressed(Key::Escape));
        let mut invalid = false;
        let mut win = Window::new(tr("Правка", "Edit"))
            .id(Id::new("edit"))
            .resizable(false)
            .collapsible(false)
            .title_bar(false)
            .frame(
                Frame::window(&ctx.style())
                    .fill(palette().card)
                    .inner_margin(16)
                    .corner_radius(14)
                    .stroke(Stroke::new(1.0_f32, palette().border)),
            );
        let inline = matches!(edit, Edit::Inline(..));
        if let Edit::Inline(_, _, _, _, pos) = &edit {
            win = win.fixed_pos(*pos).fixed_size([354., 245.])
        } else {
            win = win.anchor(Align2::CENTER_CENTER, Vec2::ZERO).fixed_size([
                if matches!(edit, Edit::Project(..)) {
                    380.
                } else {
                    640.
                },
                ctx.screen_rect().height() * 0.8,
            ])
        }
        let popup_was_open = ctx.memory(|m| m.any_popup_open());
        let fresh = self.fresh;
        self.fresh = false;
        let r = win.order(Order::Foreground).show(ctx, |ui| {
            let layer = ui.layer_id();
            ui.memory_mut(|m| m.set_modal_layer(layer));
            let enter = ui.input(|i| i.key_pressed(Key::Enter) && !i.modifiers.shift);
            match &mut edit {
                Edit::Project(i, name) => {
                    ui.heading(if i.is_some() {
                        tr("Название проекта", "Project name")
                    } else {
                        tr("Новый проект", "New project")
                    });
                    let r = ui.text_edit_singleline(name);
                    if fresh {
                        r.request_focus()
                    }
                    ok = enter;
                    invalid = name.trim().is_empty()
                        || self
                            .data
                            .iter()
                            .enumerate()
                            .any(|(j, q)| Some(j) != *i && q.name == name.trim());
                }
                Edit::Inline(_, _, add, a, _) => {
                    let r = ui.add(
                        TextEdit::multiline(&mut a.text)
                            .desired_rows(2)
                            .desired_width(f32::INFINITY)
                            .hint_text(if *add {
                                tr("Новая задача", "New task")
                            } else {
                                tr("Название", "Title")
                            }),
                    );
                    if fresh {
                        r.request_focus()
                    }
                    ui.horizontal(|ui| {
                        assignee(ui, &mut a.owner);
                    });
                    task_status(ui, a);
                    fields(ui, &mut a.priority, &mut a.due);
                    ok = enter;
                    invalid = a.text.trim().is_empty() || !valid(&a.due)
                }
                Edit::Card(i, n) => {
                    ui.heading(if n.art != 0 {
                        tr("Свойства", "Properties")
                    } else if i.is_some() {
                        tr("Редактирование", "Edit")
                    } else if n.kind == 2 {
                        tr("Новый этап", "New stage")
                    } else {
                        tr("Новая заметка", "New note")
                    });
                    if n.art != 0 {
                        ui.add(
                            TextEdit::singleline(&mut n.caption)
                                .hint_text(tr("Подпись", "Caption")),
                        );
                        ui.horizontal(|ui| {
                            ui.label(tr("Ширина", "Width"));
                            ui.add(DragValue::new(&mut n.w).range(8.0..=20000.));
                            ui.label(tr("Высота", "Height"));
                            ui.add(DragValue::new(&mut n.h).range(8.0..=20000.));
                            let mut c = color(&n.color);
                            if n.art != 8 && ui.color_edit_button_srgba(&mut c).changed() {
                                n.color = hex(c)
                            }
                        });
                    } else {
                        let r = ui.add(
                            TextEdit::singleline(&mut n.name)
                                .desired_width(f32::INFINITY)
                                .hint_text(tr("Название", "Title")),
                        );
                        if fresh {
                            r.request_focus()
                        }
                        fields(ui, &mut n.priority, &mut n.due);
                        ui.label(
                            RichText::new(tr("ЗАМЕТКИ", "NOTES"))
                                .small()
                                .color(palette().dim),
                        );
                        ui.add(
                            TextEdit::multiline(&mut n.note)
                                .desired_rows(3)
                                .desired_width(f32::INFINITY),
                        );
                        ui.label(
                            RichText::new(tr("ЗАДАЧИ И ИСПОЛНИТЕЛИ", "TASKS AND ASSIGNEES"))
                                .small()
                                .color(palette().dim),
                        );
                        ScrollArea::both()
                            .max_height((ctx.screen_rect().height() - 355.).max(140.))
                            .show(ui, |ui| {
                                ui.set_min_width(590.);
                                branches(ui, &mut n.tasks);
                            });
                        if ui.button(tr("+ Задача", "+ Task")).clicked() {
                            n.tasks.push(task(""))
                        }
                        invalid = n.name.trim().is_empty() || !valid(&n.due);
                    }
                }
            }
            ui.separator();
            ui.horizontal(|ui| {
                if ui.button(tr("Отмена", "Cancel")).clicked() {
                    cancel = true
                }
                if ui
                    .add_enabled(
                        !invalid,
                        Button::new(RichText::new(tr("Сохранить", "Save")).color(palette().ink))
                            .fill(palette().solid),
                    )
                    .clicked()
                {
                    ok = true
                }
                if invalid {
                    ui.label(
                        RichText::new(tr("Проверьте название и дату", "Check the title and date"))
                            .small()
                            .color(palette().red),
                    );
                }
            });
        });
        if cancel {
            return;
        }
        if inline
            && !popup_was_open
            && !fresh
            && r.is_some_and(|r| r.response.clicked_elsewhere())
            && !ctx.memory(|m| m.any_popup_open())
        {
            if invalid {
                return;
            }
            ok = true
        }
        if !ok || invalid {
            self.edit = Some(edit);
            return;
        }
        let mut grow = None;
        match edit {
            Edit::Project(i, name) => {
                let name = name.trim().to_owned();
                if let Some(i) = i {
                    self.data[i].name = name
                } else {
                    self.data.push(Project {
                        name,
                        ..Default::default()
                    });
                    self.idx = self.data.len() - 1;
                    self.query.clear();
                    self.fit = true;
                    self.filter = 0;
                    self.selected = None;
                }
            }
            Edit::Inline(i, path, add, mut t, _) => {
                t.text = t.text.trim().to_owned();
                let n = &mut self.pm().nodes[i];
                if add {
                    if !path.is_empty() {
                        item(&mut n.tasks, &path).collapsed = false
                    }
                    get(&mut n.tasks, &path).push(t)
                } else {
                    *item(&mut n.tasks, &path) = t
                }
                sync(&mut n.tasks);
                grow = Some(i)
            }
            Edit::Card(i, mut n) => {
                if !clean(&mut n.tasks) {
                    self.notify(tr(
                        "Проверьте название родительской задачи и сроки.",
                        "Check the parent task title and due dates.",
                    ));
                    self.edit = Some(Edit::Card(i, n));
                    return;
                }
                sync(&mut n.tasks);
                if let Some(i) = i {
                    let old = &self.p().nodes[i];
                    if old.stage() && n.tasks.is_empty() {
                        n.kind = 2
                    }
                    if n.art > 0 {
                        for q in &mut n.points {
                            q[0] *= n.w / old.w.max(1.);
                            q[1] *= n.h / old.h.max(1.)
                        }
                        if !n.caption.is_empty() {
                            n.name = n.caption.clone()
                        }
                    }
                    self.pm().nodes[i] = n;
                    grow = Some(i)
                } else {
                    n.id = self.p().id();
                    self.selected = Some(self.p().nodes.len());
                    self.pm().nodes.push(n)
                }
            }
        }
        if let Some(i) = grow {
            self.room(i)
        }
        self.commit();
        ctx.request_repaint()
    }
}
