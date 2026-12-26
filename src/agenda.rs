use super::*;
pub fn status_color(s: usize) -> Color32 {
    [
        palette().dim,
        palette().acc,
        palette().gold,
        palette().red,
        palette().green,
    ][s]
}
pub fn task_status(ui: &mut Ui, t: &mut Task) {
    let old = plan::state(t);
    let mut s = old;
    ComboBox::from_id_salt("status")
        .selected_text(RichText::new(plan::labels()[s]).color(status_color(s)))
        .show_ui(ui, |u| {
            for (i, l) in plan::labels().iter().enumerate() {
                u.selectable_value(&mut s, i, *l);
            }
        });
    if s != old {
        plan::set(t, s)
    }
    if matches!(s, 2 | 3) {
        ui.add(TextEdit::singleline(&mut t.waiting).hint_text(tr("Чего ждём?", "Waiting for…")));
    }
    ui.add(TextEdit::singleline(&mut t.arc_tags).hint_text(tr(
        "Теги через запятую · арт, демо",
        "Comma-separated tags · art, demo",
    )));
    ui.add(TextEdit::singleline(&mut t.note).hint_text(tr("Заметка", "Note")));
}
impl App {
    pub fn agenda(&mut self, ui: &mut Ui, limit: f32) {
        let mut hit = None;
        ScrollArea::vertical()
            .id_salt("next")
            .max_height((limit - ui.cursor().top()).max(24.))
            .show(ui, |ui| {
                let mut last = 9;
                for (i, path, t, g, reason) in plan::next(self.p()) {
                    let c = [palette().gold, palette().acc, palette().dim, palette().red][g];
                    if last != g {
                        ui.add_space(12.);
                        ui.colored_label(
                            c,
                            [
                                tr("Нужны решения", "Needs a decision"),
                                tr("Можно начать", "Ready to start"),
                                tr("В работе", "In progress"),
                                tr("Заблокировано", "Blocked"),
                            ][g],
                        );
                        last = g
                    }
                    let n = &self.p().nodes[i];
                    let active = t.uid == self.spotlight;
                    let card = Frame::new()
                        .fill(if active { palette().on } else { palette().card })
                        .corner_radius(10)
                        .inner_margin(10)
                        .show(ui, |u| {
                            u.set_min_width((u.available_width() - 1.).max(1.));
                            u.label(
                                RichText::new(short(&n.name, 27))
                                    .size(11.)
                                    .color(palette().dim),
                            );
                            u.label(RichText::new(&t.text).size(14.).color(palette().fg));
                            if !reason.is_empty() {
                                u.label(RichText::new(reason).size(12.).color(c));
                            }
                        })
                        .response
                        .interact(Sense::click())
                        .on_hover_cursor(CursorIcon::PointingHand);
                    if card.hovered() || active {
                        ui.painter().rect_stroke(
                            card.rect,
                            10,
                            Stroke::new(1_f32, palette().acc),
                            StrokeKind::Inside,
                        );
                    }
                    if card.clicked() {
                        hit = Some((i, path, t.uid.clone()))
                    }
                    ui.add_space(1.);
                }
                if last == 9 {
                    ui.label(tr("Нет открытых задач", "No open tasks"));
                }
            });
        if let Some((i, path, id)) = hit {
            self.spotlight = id;
            self.focus = Some(i);
            self.selected = Some(i);
            let n = &mut self.pm().nodes[i];
            n.collapsed = false;
            for k in 1..path.len() {
                item(&mut n.tasks, &path[..k]).collapsed = false;
            }
        }
    }
}
