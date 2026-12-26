use super::*;
pub fn label(p: &Painter, pt: Pos2, s: &str, size: f32, c: Color32) {
    p.text(
        pt,
        Align2::LEFT_CENTER,
        s,
        FontId::proportional(size.max(1.)),
        c,
    );
}
pub fn center(p: &Painter, pt: Pos2, s: &str, size: f32, c: Color32) {
    p.text(
        pt,
        Align2::CENTER_CENTER,
        s,
        FontId::proportional(size.max(1.)),
        c,
    );
}
pub fn rect(p: &Painter, r: Rect, radius: f32, fill: Color32, stroke: Color32) {
    p.rect(
        r,
        radius as u8,
        fill,
        Stroke::new(1.0_f32, stroke),
        StrokeKind::Inside,
    );
}
pub fn ring(p: &Painter, c: Pos2, r: f32, s: [usize; 3]) {
    let percent = percent(s);
    let col = if percent == 100 {
        palette().green
    } else {
        palette().acc
    };
    p.circle_stroke(c, r, Stroke::new((r / 5.).max(0.7), palette().border));
    if percent > 0 {
        let a = (0..=32)
            .map(|k| {
                c + Vec2::angled(std::f32::consts::TAU * (k as f32 * percent as f32 / 3200. - 0.25))
                    * r
            })
            .collect();
        p.add(Shape::line(a, Stroke::new((r / 5.).max(0.8), col)));
    }
    if percent == 100 {
        center(p, c, "✓", r * 1.35, col)
    }
}
pub fn short(s: &str, n: usize) -> String {
    let mut b: String = s.chars().take(n).collect();
    if s.chars().count() > n {
        b.push('…')
    }
    b
}
fn wrap(s: &str, max: f32, limit: usize) -> Vec<String> {
    fn width(c: char) -> f32 {
        if " .,!1iIlг:;/".contains(c) {
            0.38
        } else if c.is_uppercase() || "жшщмыю@".contains(c) {
            0.82
        } else {
            0.56
        }
    }
    let mut out = vec![];
    if s.is_empty() {
        return out;
    }
    for line in s.split('\n') {
        let mut text = String::new();
        let mut size = 0.;
        for word in line.split_whitespace() {
            let len = word.chars().map(width).sum::<f32>();
            if !text.is_empty() && size + len + 0.38 > max {
                out.push(std::mem::take(&mut text));
                size = 0.
            }
            if !text.is_empty() {
                text.push(' ');
                size += 0.38
            }
            for ch in word.chars() {
                if size + width(ch) > max {
                    out.push(std::mem::take(&mut text));
                    size = 0.
                }
                text.push(ch);
                size += width(ch)
            }
        }
        out.push(text);
    }
    if out.len() > limit {
        out.truncate(limit);
        out.last_mut().unwrap().push('…')
    }
    out
}
#[derive(Clone)]
struct Row {
    path: PathT,
    top: f32,
    height: f32,
    compact: bool,
    reason_lines: usize,
    indent: f32,
    lines: Vec<String>,
}
struct Layout {
    size: Vec2,
    title: Vec<String>,
    note: Vec<String>,
    rows: Vec<Row>,
    add: f32,
}
fn flow(ts: &[Task], base: &mut PathT, y: &mut f32, out: &mut Vec<Row>) {
    for (i, t) in ts.iter().enumerate() {
        base.push(i);
        let indent = (base.len() as f32 - 1.).min(5.) * 13.;
        let width = if t.owner == "me" { 164. } else { 175. }
            - indent
            - if t.children.is_empty() { 0. } else { 30. };
        let lines = wrap(&t.text, width / 12.5, usize::MAX);
        let h = 33.
            + lines.len().max(1) as f32 * 16.
            + if t.priority > 0 || !t.due.is_empty() {
                18.
            } else {
                0.
            };
        out.push(Row {
            path: base.clone(),
            top: *y,
            height: h,
            compact: false,
            reason_lines: 0,
            indent,
            lines,
        });
        *y += h;
        if !t.collapsed {
            flow(&t.children, base, y, out)
        }
        base.pop();
    }
}
fn layout(n: &Node) -> Layout {
    let title = wrap(&n.name, 14.4, usize::MAX);
    let note = if n.collapsed {
        vec![]
    } else {
        wrap(&n.note, 18., 3)
    };
    let mut y = 54. + title.len() as f32 * 21. + note.len() as f32 * 18.;
    let mut rows = vec![];
    if !n.collapsed {
        flow(&n.tasks, &mut vec![], &mut y, &mut rows)
    }
    let add = y;
    if n.stage() && !n.collapsed {
        y += 30.
    }
    if n.priority > 0 || !n.due.is_empty() || n.collapsed {
        y += 34.
    }
    let size = if n.art > 0 {
        vec2(n.w.max(1.), n.h.max(1.))
    } else {
        vec2(278., y + 10.)
    };
    Layout {
        size,
        title,
        note,
        rows,
        add,
    }
}
fn task_ref<'a>(mut ts: &'a [Task], path: &[usize]) -> &'a Task {
    for i in &path[..path.len() - 1] {
        ts = &ts[*i].children
    }
    &ts[*path.last().unwrap()]
}
fn badge(p: &Painter, pt: Pos2, date: &str, pr: usize, complete: bool, z: f32) {
    let mut x = pt.x;
    if !date.is_empty() {
        let late = !complete && date < chrono::Local::now().format("%Y-%m-%d").to_string().as_str();
        let s = chrono::NaiveDate::parse_from_str(date, "%Y-%m-%d")
            .map(|d| d.format("%d.%m.%Y").to_string())
            .unwrap_or_default();
        label(
            p,
            pt,
            &format!("◷ {s}"),
            11. * z,
            if late { palette().red } else { palette().dim },
        );
        x += 90. * z
    }
    if pr > 0 {
        label(
            p,
            pos2(x, pt.y),
            &format!("⚑ {}", priorities()[pr.min(3)]),
            11. * z,
            [
                palette().dim,
                palette().green,
                palette().gold,
                palette().red,
            ][pr.min(3)],
        )
    }
}
fn paint_card(
    p: &Painter,
    n: &Node,
    i: usize,
    l: &Layout,
    r: Rect,
    z: f32,
    active: bool,
    hover: Option<Pos2>,
    waits: &HashMap<String, Vec<String>>,
    spot: &str,
) {
    let at = |x, y| r.min + vec2(x, y) * z;
    let s = counts(&n.tasks);
    if z > 0.45 && palette().bg.r() > 128 {
        p.add(
            Shadow {
                offset: [0, (3. * z).min(9.) as i8],
                blur: (12. * z).min(36.) as u8,
                spread: 0,
                color: Color32::from_black_alpha(24),
            }
            .as_shape(r, 12. * z),
        );
    }
    rect(
        p,
        r,
        12. * z,
        palette().card,
        if active {
            palette().acc
        } else {
            palette().border
        },
    );
    if n.stage() && s[1] > 0 {
        p.text(
            at(196., 24.),
            Align2::RIGHT_CENTER,
            format!("{} / {}", s[0], s[1]),
            FontId::proportional((12. * z).max(1.)),
            palette().dim,
        );
    }
    let mut x = 16.;
    let stroke = Stroke::new((1.5 * z).max(0.6), palette().dim);
    if n.stage() {
        ring(p, at(25., 24.), 8. * z, s);
        x = 42.;
        let pts = if n.collapsed {
            [at(247., 20.), at(251., 24.), at(247., 28.)]
        } else {
            [at(245., 22.), at(249., 26.), at(253., 22.)]
        };
        p.add(Shape::line(pts.to_vec(), stroke));
    }
    let kind = if n.stage() {
        format!("{} {}", tr("Этап", "Stage"), i + 1)
    } else if n.kind == 7 {
        tr("Текст", "Text").into()
    } else {
        tr("Заметка", "Note").into()
    };
    label(p, at(x, 24.), &kind, 12. * z, palette().dim);
    let px = if n.stage() { 221. } else { 249. };
    p.add(Shape::line(
        vec![
            at(px - 6., 30.),
            at(px - 5., 26.),
            at(px + 3., 18.),
            at(px + 6., 21.),
            at(px - 2., 29.),
            at(px - 6., 30.),
        ],
        stroke,
    ));
    let mut y = 52.;
    for ln in &l.title {
        label(p, at(16., y), ln, 17. * z, palette().fg);
        y += 21.
    }
    for ln in &l.note {
        label(p, at(16., y), ln, 13. * z, palette().dim);
        y += 18.
    }
    if let Some(row) = l.rows.first() {
        p.line_segment(
            [at(15., row.top - 3.), at(263., row.top - 3.)],
            Stroke::new(z.min(1.), palette().border),
        );
    }
    for row in &l.rows {
        let t = task_ref(&n.tasks, &row.path);
        let y = row.top + 15.;
        let x = 32. + row.indent;
        let rr = Rect::from_min_size(at(3., row.top), vec2(272., row.height) * z);
        if hover.is_some_and(|h| rr.contains(h)) {
            p.rect_filled(rr, 4, palette().on);
        }
        if hover.is_some_and(|h| r.contains(h)) {
            label(p, at(5. + row.indent, y), "⠿", 11. * z, palette().dim);
        }
        if !spot.is_empty() && spot == t.uid {
            p.rect_filled(rr, 5, palette().on);
            p.rect_stroke(
                rr,
                5,
                Stroke::new(1.0_f32, palette().acc),
                StrokeKind::Inside,
            );
        }
        let st = counts(std::slice::from_ref(t));
        let full = st[0] == st[1];
        if !t.children.is_empty() {
            center(
                p,
                at(x - 13., y),
                if t.collapsed { "›" } else { "⌄" },
                14. * z,
                palette().dim,
            );
            label(
                p,
                at(188., y),
                &format!("{}/{}", st[0], st[1]),
                10. * z,
                palette().dim,
            )
        }
        p.circle_stroke(
            at(x, y),
            7. * z,
            Stroke::new(
                z.max(0.6),
                if full { palette().green } else { palette().dim },
            ),
        );
        if full {
            center(p, at(x, y), "✓", 11. * z, palette().green)
        } else if st[0] > 0 {
            p.circle_filled(at(x, y), 3. * z, palette().acc);
        }
        for (j, ln) in row.lines.iter().enumerate() {
            let pos = at(x + 13., y + 16. * j as f32);
            let text = p.text(
                pos,
                Align2::LEFT_CENTER,
                ln,
                FontId::proportional((12.5 * z).max(1.)),
                if full { palette().dim } else { palette().fg },
            );
            if full {
                p.line_segment(
                    [text.left_center(), text.right_center()],
                    Stroke::new(z.max(0.5), palette().dim),
                );
            }
        }
        let (who, c) = owner(&t.owner);
        let w = if t.owner == "me" { 49. } else { 39. };
        let b = Rect::from_min_size(at(252. - w, y - 8.), vec2(w, 16.) * z);

        center(p, b.center(), who, 11. * z, c);
        center(p, at(264., y), "+", 15. * z, palette().dim);
        let s = plan::state(t);
        let dep = waits.get(&t.uid);
        let eff = if dep.is_some() && s != 4 && s != 2 {
            3
        } else {
            s
        };
        let sy = y + 16. * row.lines.len().max(1) as f32;
        let c = status_color(eff);
        if !row.compact {
            let reason = block_reason(t, waits);
            let start = at(x + 13., sy + 1.);
            let width = (258. - x - 13.) * z;
            let line = |text: &str, dy: f32, offset: f32, rows: usize, color: Color32| {
                let mut job = eframe::egui::text::LayoutJob::simple(
                    text.to_owned(),
                    FontId::proportional((11.5 * z).max(1.)),
                    color,
                    (width - offset * z).max(1.),
                );
                job.wrap.max_rows = rows;
                job.wrap.break_anywhere = true;
                let g = p.layout_job(job);
                p.galley(start + vec2(offset * z, (dy - 7.) * z), g, color);
            };
            p.circle_filled(start + vec2(3. * z, 0.), 2.5 * z, c);
            if reason.is_empty() || row.reason_lines > 0 {
                line(plan::labels()[eff], 0., 10., 1, c);
                if !reason.is_empty() {
                    line(&reason, 16., 0., row.reason_lines, palette().dim)
                }
            } else {
                line(
                    &format!("{} · {}", plan::labels()[eff], reason),
                    0.,
                    10.,
                    1,
                    c,
                )
            }
        }
        badge(
            p,
            at(45. + row.indent, row.top + row.height - 10.),
            &t.due,
            t.priority,
            full,
            z,
        )
    }
    if !n.collapsed && n.stage() {
        label(
            p,
            at(18., l.add + 16.),
            tr("+  Добавить задачу", "+  Add task"),
            12. * z,
            palette().acc,
        )
    }
    if n.priority > 0 || !n.due.is_empty() || n.collapsed {
        let y = l.size.y - 22.;
        p.line_segment(
            [at(15., y - 17.), at(263., y - 17.)],
            Stroke::new(1.0_f32, palette().border),
        );
        badge(
            p,
            at(15., y),
            &n.due,
            n.priority,
            s[0] == s[1] && s[1] > 0,
            z,
        );
        if n.collapsed {
            label(
                p,
                at(213., y),
                &format!("{} / {}", s[0], s[1]),
                11. * z,
                palette().dim,
            )
        }
    }
}
fn art(p: &Painter, n: &Node, r: Rect, z: f32, tex: Option<&TextureHandle>) {
    let c = color(&n.color);
    let stroke = Stroke::new((n.weight * z).max(0.6), c);
    let fill = c.gamma_multiply(0.10);
    match n.art {
        2 => {
            p.rect(r, 9, fill, stroke, StrokeKind::Inside);
        }
        3 => {
            p.add(Shape::convex_polygon(
                vec![
                    r.center_top(),
                    r.right_center(),
                    r.center_bottom(),
                    r.left_center(),
                ],
                fill,
                stroke,
            ));
        }
        4 => {
            p.add(Shape::convex_polygon(
                (0..64)
                    .map(|k| {
                        r.center()
                            + r.size() * 0.5 * Vec2::angled(k as f32 * std::f32::consts::TAU / 64.)
                    })
                    .collect(),
                fill,
                stroke,
            ));
        }
        6 => {
            let v: Vec<_> = n
                .points
                .iter()
                .map(|a| r.min + vec2(a[0], a[1]) * z)
                .collect();
            if v.len() == 1 {
                p.circle_filled(v[0], stroke.width / 2., c);
            } else {
                p.add(Shape::line(v, stroke));
            }
        }
        8 => {
            if let Some(t) = tex {
                p.image(
                    t.id(),
                    r,
                    Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
                    Color32::WHITE,
                );
            } else {
                rect(p, r, 3., palette().card, palette().acc);
                center(
                    p,
                    r.center(),
                    tr("Изображение", "Image"),
                    13. * z,
                    palette().dim,
                )
            }
        }
        _ => {}
    }
    if !n.caption.is_empty() {
        let gal = p.layout(
            n.caption.clone(),
            FontId::proportional(14. * z),
            palette().fg,
            r.width(),
        );
        p.with_clip_rect(r.intersect(p.clip_rect())).galley(
            r.center() - gal.size() / 2.,
            gal,
            palette().fg,
        )
    }
}
fn wire(p: &Painter, path: Vec<Pos2>, s: &Style, z: f32, mouse: Pos2) -> bool {
    if path.len() < 2 {
        return false;
    }
    let u = path[0];
    let v = *path.last().unwrap();
    let col = if s.hard {
        palette().gold
    } else if s.color.is_empty() {
        palette().acc
    } else {
        color(&s.color)
    };
    let stroke = Stroke::new((1.3 * z).max(0.7), col);
    if s.dash == 0 {
        p.add(Shape::line(path.clone(), stroke));
    } else {
        p.extend(Shape::dashed_line(
            &path,
            stroke,
            if s.dash == 1 { 6. * z } else { 1.3 * z },
            5. * z,
        ));
    }
    let head = |a: Pos2, b: Pos2| {
        let delta = (a - b).normalized() * 8. * z;
        let perp = delta.rot90() * 0.49;
        p.add(Shape::line(
            vec![a - delta + perp, a, a - delta - perp],
            stroke,
        ));
    };
    if s.hard || s.heads < 2 {
        head(v, path[path.len() - 2])
    }
    if !s.hard && (s.heads == 1 || s.heads == 2) {
        head(u, path[1])
    }
    path.windows(2).any(|l| {
        let d = l[1] - l[0];
        (l[0] + d * ((mouse - l[0]).dot(d) / d.length_sq().max(0.001)).clamp(0., 1.))
            .distance(mouse)
            < 6.
    })
}
#[derive(Clone)]
pub enum Drag {
    Pan(Vec2),
    Move(usize, Pos2),
    Task(usize, PathT),
    Art(Pos2, Node),
}
fn shape(start: Pos2, pos: Pos2, n: &mut Node, ratio: f32) {
    if n.art == 6 {
        let q = [pos.x - start.x, pos.y - start.y];
        if n.points.last() != Some(&q) {
            n.points.push(q)
        }
        return;
    }
    let mut v = pos - start;
    if v.length() < 5. {
        v = if n.art == 8 {
            vec2(320., 320. * ratio)
        } else {
            vec2(180., 112.)
        }
    }
    if n.art == 8 {
        v.y = v.x.abs() * ratio * if v.y < 0. { -1. } else { 1. }
    }
    let r = Rect::from_two_pos(start, start + v);
    n.x = r.left();
    n.y = r.top();
    n.w = r.width().max(8.);
    n.h = r.height().max(8.)
}
fn normalize(n: &mut Node) {
    if n.art != 6 {
        return;
    }
    let mut r = Rect::NOTHING;
    for a in &n.points {
        r.extend_with(pos2(a[0], a[1]))
    }
    r = r.expand(5.);
    n.x += r.left();
    n.y += r.top();
    n.w = r.width();
    n.h = r.height();
    for a in &mut n.points {
        a[0] -= r.left();
        a[1] -= r.top()
    }
}

fn block_reason(t: &Task, waits: &HashMap<String, Vec<String>>) -> String {
    let state = plan::state(t);
    if !t.waiting.is_empty() && matches!(state, 2 | 3) {
        return t.waiting.clone();
    }
    if !matches!(state, 2 | 4) {
        if let Some(v) = waits.get(&t.uid) {
            return v.join(", ");
        }
    }
    String::new()
}
fn board_layouts(project: &Project, waits: &HashMap<String, Vec<String>>) -> Vec<Layout> {
    let mut layouts: Vec<_> = project.nodes.iter().map(layout).collect();
    for (n, l) in project.nodes.iter().zip(&mut layouts) {
        if !n.stage() || l.rows.is_empty() {
            continue;
        }
        let clearance = project
            .nodes
            .iter()
            .filter(|b| b.art == 0 && b.y > n.y && (b.x - n.x).abs() < 278.)
            .map(|b| b.y - n.y - 14.)
            .fold(f32::INFINITY, f32::min);
        let mut available = (clearance - l.size.y).max(0.);
        let mut added = 0.;
        for row in &mut l.rows {
            row.top += added;
            let reason = block_reason(task_ref(&n.tasks, &row.path), waits);
            if !reason.is_empty() && available >= 16. {
                row.reason_lines = wrap(&reason, (198. - row.indent) / 12., 2)
                    .len()
                    .min((available / 16.) as usize);
                let grow = row.reason_lines as f32 * 16.;
                row.height += grow;
                added += grow;
                available -= grow;
            }
        }
        l.size.y += added;
        l.add += added;
        if clearance >= l.size.y {
            continue;
        }
        let mut saved = 0.;
        for row in &mut l.rows {
            row.top -= saved;
            let t = task_ref(&n.tasks, &row.path);
            if !waits.contains_key(&t.uid)
                && matches!(plan::state(t), 0 | 4)
                && !project
                    .edges
                    .iter()
                    .any(|e| e[1] == n.id && e[2]["hard"] == true)
            {
                row.compact = true;
                row.height -= 18.;
                saved += 18.;
            }
        }
        l.add -= saved;
        l.size.y -= saved;
    }
    layouts
}
impl App {
    pub fn room(&mut self, i: usize) {
        let mut order: Vec<_> = (0..self.p().nodes.len()).collect();
        order.sort_by(|a, b| self.p().nodes[*a].y.total_cmp(&self.p().nodes[*b].y));
        let mut moved = vec![i];
        for j in order {
            let n = &self.p().nodes[j];
            if n.art > 0 || n.y <= self.p().nodes[i].y {
                continue;
            }
            let mut y = n.y;
            for &k in &moved {
                let a = &self.p().nodes[k];
                if (a.x - n.x).abs() < 278. {
                    y = y.max(a.y + layout(a).size.y + 22.)
                }
            }
            if y > n.y {
                self.pm().nodes[j].y = y;
                moved.push(j)
            }
        }
    }
    pub fn board(&mut self, ui: &mut Ui, area: Rect, blocked: bool) {
        let ctx = ui.ctx().clone();
        let painter = ui.painter().with_clip_rect(area);
        let p = &painter;
        let waits = plan::blockers(self.p());
        let layouts = board_layouts(self.p(), &waits);
        let mut bounds = Rect::NOTHING;
        for (n, l) in self.p().nodes.iter().zip(&layouts) {
            bounds = bounds.union(Rect::from_min_size(n.pos(), l.size))
        }
        if !bounds.is_finite() {
            bounds = Rect::from_center_size(Pos2::ZERO, vec2(280., 200.))
        }
        if self.fit {
            self.z = ((area.width() - 65.) / bounds.width())
                .min((area.height() - 170.) / bounds.height())
                .clamp(0.02, 1.);
            self.offset = -bounds.center().to_vec2() * self.z;
            self.fit = false
        }
        if let Some(i) = self.focus.take() {
            if let Some(n) = self.data[self.idx].nodes.get(i) {
                self.z = 1.;
                self.offset = -n.pos().to_vec2()
                    - vec2(
                        layouts[i].size.x / 2.,
                        (layouts[i].size.y / 2.).min(area.height() / 2. - 90.),
                    );
                if !self.spotlight.is_empty() {
                    if let Some(row) = layouts[i]
                        .rows
                        .iter()
                        .find(|row| task_ref(&n.tasks, &row.path).uid == self.spotlight)
                    {
                        self.offset.y = -n.y - row.top - row.height / 2.
                    }
                }
                self.selected = Some(i)
            }
        }
        let ptr = ctx.input(|i| i.pointer.clone());
        let mouse = ptr.interact_pos().unwrap_or(pos2(-10000., -10000.));
        let allowed = !blocked && area.contains(mouse);
        if allowed && self.drag.is_none() {
            let scroll = ctx.input(|i| i.raw_scroll_delta.y);
            if scroll != 0. && !self.p().nodes.is_empty() {
                let z = (self.z * if scroll > 0. { 1.12 } else { 1. / 1.12 }).clamp(0.02, 3.);
                let q = mouse - area.center();
                self.offset = q - (q - self.offset) * (z / self.z);
                self.z = z
            }
        }
        let z = self.z;
        let origin = area.center() + self.offset;
        let world = |q: Pos2| ((q - origin) / z).to_pos2();
        let win = |q: Pos2| origin + q.to_vec2() * z;
        let here = world(mouse);
        let rects: Vec<_> = self
            .p()
            .nodes
            .iter()
            .zip(&layouts)
            .map(|(n, l)| Rect::from_min_size(win(n.pos()), l.size * z))
            .collect();
        let hit = rects.iter().rposition(|r| r.contains(mouse));

        let mut edge = None;
        let ids: HashMap<_, _> = self
            .p()
            .nodes
            .iter()
            .enumerate()
            .map(|(i, n)| (n.id, i))
            .collect();
        for (i, e) in self.p().edges.iter().enumerate() {
            if let (Some(a), Some(b)) = (
                e[0].as_u64().and_then(|id| ids.get(&id)),
                e[1].as_u64().and_then(|id| ids.get(&id)),
            ) {
                let style = serde_json::from_value(e[2].clone()).unwrap_or_default();
                let anchor =
                    |i: usize, uid: &str| {
                        let mut rect = rects[i];
                        if !uid.is_empty() {
                            if let Some(row) = layouts[i].rows.iter().find(|row| {
                                task_ref(&self.p().nodes[i].tasks, &row.path).uid == uid
                            }) {
                                rect.min.y += row.top * z;
                                rect.max.y = rect.min.y + row.height * z;
                            }
                        }
                        rect
                    };
                let style: Style = style;
                let ra = anchor(*a, &style.from_task);
                let rb = anchor(*b, &style.to_task);
                let path = routing::route(&rects, *a, *b, ra, rb, &style, z);
                let found = wire(p, path, &style, z, mouse);
                if found {
                    edge = Some(i)
                }
            }
        }
        for (i, &r) in rects.iter().enumerate() {
            if !r.intersects(area) {
                continue;
            }
            let n = &self.data[self.idx].nodes[i];
            let active = self.selected == Some(i) || self.link == Some(n.id);
            if n.art != 0 {
                let key = if !n.asset.is_empty() {
                    n.asset.clone()
                } else if !n.image.is_empty() {
                    hash(n.image.as_bytes())
                } else {
                    String::new()
                };
                if n.art == 8 && !self.textures.contains_key(&key) {
                    if let Some(img) =
                        bytes(&self.root, n).and_then(|b| image::load_from_memory(&b).ok())
                    {
                        let rgba = img.to_rgba8();
                        let im = ColorImage::from_rgba_unmultiplied(
                            [rgba.width() as usize, rgba.height() as usize],
                            rgba.as_raw(),
                        );
                        self.textures.insert(
                            key.clone(),
                            ctx.load_texture("image", im, TextureOptions::LINEAR),
                        );
                    }
                }
                art(p, n, r, z, self.textures.get(&key));
                if active || hit == Some(i) {
                    p.rect_stroke(
                        r.expand(2.),
                        2,
                        Stroke::new(1.0_f32, palette().acc),
                        StrokeKind::Outside,
                    );
                }
            } else {
                paint_card(
                    p,
                    n,
                    i,
                    &layouts[i],
                    r,
                    z,
                    active,
                    if allowed && hit == Some(i) {
                        Some(mouse)
                    } else {
                        None
                    },
                    &waits,
                    &self.spotlight,
                )
            }
        }
        let mut drop = self.drop_side.map(|i| (i, vec![], 0));
        if let Some(i) = hit {
            let local = (mouse - rects[i].min) / z;
            let l = &layouts[i];
            let n = &self.data[self.idx].nodes[i];
            let row = l
                .rows
                .iter()
                .find(|row| local.y >= row.top && local.y < row.top + row.height);
            if allowed && self.drag.is_none() {
                if let Some(row) = row {
                    let reason = block_reason(task_ref(&n.tasks, &row.path), &waits);
                    if !reason.is_empty() && local.y > row.top + 16. * row.lines.len() as f32 + 6. {
                        let zone = Rect::from_min_size(
                            rects[i].min + vec2(0., row.top) * z,
                            vec2(278., row.height) * z,
                        );
                        ui.interact(zone, ui.id().with(("reason", i, &row.path)), Sense::hover())
                            .on_hover_text(reason);
                    }
                }
            }
            if let Some(Drag::Task(src, path)) = &self.drag {
                if n.stage() {
                    let mut rr = rects[i];
                    let mut k = 0;
                    let target = if let Some(row) = row {
                        let f = (local.y - row.top) / row.height;
                        k = if f < 0.22 {
                            -1
                        } else if f > 0.78 {
                            1
                        } else {
                            0
                        };
                        rr = Rect::from_min_size(
                            rr.min + vec2(4., row.top) * z,
                            vec2(270., row.height) * z,
                        );
                        row.path.clone()
                    } else {
                        vec![]
                    };
                    if *src != i || !target.starts_with(path) {
                        if k == 0 {
                            p.rect_filled(rr, 6, palette().acc.gamma_multiply(0.22));
                        } else {
                            let y = if k < 0 { rr.top() } else { rr.bottom() };
                            p.line_segment(
                                [pos2(rr.left(), y), pos2(rr.right(), y)],
                                Stroke::new(2.0_f32, palette().acc),
                            );
                        }
                        drop = Some((i, target, k))
                    }
                }
            }
            if allowed && ptr.secondary_clicked() {
                self.selected = Some(i);
                self.menu = Some((mouse, Target::Card(i)));
                return;
            }
            if allowed && self.tool == 1 && self.drag.is_none() {
                if row.is_some() || local.y < 42. && local.x > 205. {
                    ctx.set_cursor_icon(CursorIcon::PointingHand)
                }
                if ptr.primary_pressed() {
                    self.selected = Some(i);
                    if n.art > 0 {
                        self.drag = Some(Drag::Move(i, n.pos()))
                    } else if local.y < 43. && local.x > 205. {
                        if n.stage() && local.x > 236. {
                            let a = &mut self.pm().nodes[i];
                            a.collapsed = !a.collapsed;
                            if !a.collapsed {
                                self.room(i)
                            }
                            self.commit()
                        } else {
                            self.open(Edit::Card(Some(i), n.clone()))
                        }
                        return;
                    } else if let Some(row) = row {
                        let path = row.path.clone();
                        let t = task_ref(&n.tasks, &path).clone();
                        let x = local.x - row.indent;
                        if (24.0..42.).contains(&x) {
                            let ts = &mut self.pm().nodes[i].tasks;
                            check(item(ts, &path), !t.done);
                            sync(ts);
                            self.commit()
                        } else if x >= 12. && x < 24. && !t.children.is_empty() {
                            let a = item(&mut self.pm().nodes[i].tasks, &path);
                            a.collapsed = !a.collapsed;
                            if !self.p().nodes[i].collapsed {
                                self.room(i)
                            }
                            self.commit()
                        } else if local.x > 253. {
                            self.open(Edit::Inline(
                                i,
                                path,
                                true,
                                Task {
                                    owner: t.owner,
                                    ..task("")
                                },
                                mouse,
                            ))
                        } else {
                            if ptr.primary_released() {
                                self.open(Edit::Inline(i, path, false, t, mouse))
                            } else {
                                self.drag = Some(Drag::Task(i, path))
                            }
                        }
                        return;
                    } else if n.stage() && !n.collapsed && local.y >= l.add && local.y < l.add + 30.
                    {
                        self.open(Edit::Inline(i, vec![], true, task(""), mouse));
                        return;
                    } else {
                        self.drag = Some(Drag::Move(i, n.pos()))
                    }
                }
            }
        }
        if allowed && ptr.primary_pressed() && self.drag.is_none() {
            if let Some(j) = edge.filter(|_| hit.is_none() && matches!(self.tool, 1 | 5)) {
                self.mode(5);
                self.edge = Some(j);
                self.style =
                    serde_json::from_value(self.p().edges[j][2].clone()).unwrap_or_default();
                if self.style.color.is_empty() {
                    self.style.color = "#c7bedf".into()
                }
                return;
            }
            match self.tool {
                0 | 1 => {
                    self.selected = None;
                    if !rects.is_empty() {
                        self.drag = Some(Drag::Pan(self.offset))
                    }
                }
                5 => {
                    if let Some(i) = hit {
                        let v = (mouse - rects[i].min) / z;
                        if self.p().nodes[i].art == 0 && v.x > 205. && v.y < 42. {
                            self.open(Edit::Card(Some(i), self.p().nodes[i].clone()));
                            return;
                        }
                        self.edge = None;
                        let row = layouts[i]
                            .rows
                            .iter()
                            .find(|r| v.y >= r.top && v.y < r.top + r.height);
                        let b = self.p().nodes[i].id;
                        if let Some(a) = self.link.take() {
                            let dst = row
                                .map(|q| task_ref(&self.p().nodes[i].tasks, &q.path).uid.clone())
                                .unwrap_or_default();
                            if a != b || (!dst.is_empty() && dst != self.style.from_task) {
                                let mut style = self.style.clone();
                                style.to_task = dst;
                                self.pm().connect(a, b, &style);
                                self.commit()
                            }
                            self.mode(1)
                        } else {
                            self.style.from_task = row
                                .map(|q| task_ref(&self.p().nodes[i].tasks, &q.path).uid.clone())
                                .unwrap_or_default();
                            self.link = Some(b)
                        }
                    }
                }
                9 => {
                    if let Some(i) = hit {
                        self.context(Target::Card(i), 2)
                    }
                }
                7 | 10 | 11 => {
                    let kind = if self.tool == 11 { 2 } else { self.tool as u8 };
                    self.open(Edit::Card(
                        None,
                        Node {
                            kind,
                            x: here.x,
                            y: here.y,
                            tasks: if kind == 2 { vec![task("")] } else { vec![] },
                            ..Default::default()
                        },
                    ));
                }
                _ => {
                    let mut n = Node {
                        id: self.p().id(),
                        art: self.tool as u8,
                        x: here.x,
                        y: here.y,
                        name: names()[self.tool].into(),
                        weight: self.weight,
                        color: hex(self.ink),
                        ..Default::default()
                    };
                    if n.art == 8 {
                        if let Some((id, _)) = &self.pic {
                            n.asset = id.clone()
                        } else {
                            return;
                        }
                    }
                    self.drag = Some(Drag::Art(here, n))
                }
            }
        }
        let released = ptr.primary_released();
        let id = Id::new("down");
        if ptr.primary_pressed() {
            ctx.data_mut(|d| d.insert_temp(id, mouse))
        }
        let start = ctx.data(|d| d.get_temp::<Pos2>(id)).unwrap_or(mouse);
        let delta = mouse - start;
        if let Some(mut drag) = self.drag.take() {
            match &mut drag {
                Drag::Pan(v) => {
                    ctx.set_cursor_icon(CursorIcon::Grabbing);
                    self.offset = *v + delta;
                }
                Drag::Move(i, orig) => {
                    let i = *i;
                    if delta.length() > 3. {
                        let n = &mut self.pm().nodes[i];
                        n.x = orig.x + delta.x / z;
                        n.y = orig.y + delta.y / z
                    }
                    if released {
                        if ptr.button_double_clicked(PointerButton::Primary) {
                            self.open(Edit::Card(Some(i), self.p().nodes[i].clone()))
                        } else if self.p().nodes[i].pos() != *orig {
                            self.commit()
                        }
                    }
                }
                Drag::Task(src, path) => {
                    if ptr.is_decidedly_dragging() {
                        let name = &task_ref(&self.p().nodes[*src].tasks, path).text;
                        let r = Rect::from_min_size(mouse + vec2(14., 10.), vec2(228., 33.));
                        rect(p, r, 9., palette().on, palette().acc);
                        label(
                            p,
                            r.left_center() + vec2(10., 0.),
                            &short(name, 24),
                            13.,
                            palette().fg,
                        )
                    }
                    if released {
                        if ptr.button_clicked(PointerButton::Primary) {
                            let t = task_ref(&self.p().nodes[*src].tasks, path).clone();
                            self.open(Edit::Inline(*src, path.clone(), false, t, mouse))
                        } else if let Some((i, target, k)) = drop {
                            if transfer(self.pm(), *src, path, i, target, k) {
                                self.selected = Some(i);
                                self.room(i);
                                self.commit()
                            }
                        }
                    }
                }
                Drag::Art(start, n) => {
                    shape(*start, here, n, self.pic.as_ref().map_or(1., |p| p.1));
                    let r = Rect::from_min_size(win(n.pos()), vec2(n.w, n.h) * z);
                    art(p, n, r, z, None);
                    if released {
                        normalize(n);
                        self.selected = Some(self.p().nodes.len());
                        self.pm().nodes.push(n.clone());
                        if self.tool != 6 {
                            self.mode(1)
                        }
                        self.commit()
                    }
                }
            }
            if !released && ptr.primary_down() {
                self.drag = Some(drag)
            }
            ctx.request_repaint();
        }
        if let Some(id) = self.link {
            if let Some(&j) = ids.get(&id) {
                p.line_segment(
                    [rects[j].center(), mouse],
                    Stroke::new(1.0_f32, palette().acc),
                );
            }
        }
        if area.width() > 730. && !rects.is_empty() {
            let mini =
                Rect::from_min_size(area.right_bottom() - vec2(176., 119.), vec2(158., 100.));
            rect(p, mini, 13., palette().card, palette().border);
            let k = (138. / bounds.width()).min(80. / bounds.height());
            let m = |q: Pos2| mini.center() + (q - bounds.center()) * k;
            let paint = p.with_clip_rect(mini.shrink(5.));
            let active = self.selected.unwrap_or_else(|| self.p().active());
            let mut chosen = None;
            let centers: Vec<_> = rects.iter().map(|r| m(world(r.center()))).collect();
            for e in &self.p().edges {
                if let (Some(a), Some(b)) = (
                    e[0].as_u64().and_then(|id| ids.get(&id)),
                    e[1].as_u64().and_then(|id| ids.get(&id)),
                ) {
                    paint.line_segment(
                        [centers[*a], centers[*b]],
                        Stroke::new(1.5_f32, palette().dim.gamma_multiply(0.6)),
                    );
                }
            }
            for (i, r) in rects.iter().enumerate() {
                let rc = Rect::from_two_pos(m(world(r.min)), m(world(r.max)))
                    .union(Rect::from_center_size(centers[i], Vec2::splat(10.)));
                let radius = (rc.width().min(rc.height()) * 0.28).clamp(2., 7.);
                if self.p().nodes[i].art == 0 {
                    let col = if active == i {
                        palette().acc
                    } else {
                        palette().dim
                    };
                    paint.circle(
                        centers[i],
                        radius,
                        palette().card,
                        Stroke::new(if active == i { 2.0_f32 } else { 1.5_f32 }, col),
                    );
                    if active == i {
                        paint.circle_filled(centers[i], radius * 0.55, col);
                    }
                } else {
                    paint.rect_filled(
                        rc,
                        2,
                        if active == i {
                            palette().acc
                        } else {
                            palette().border
                        },
                    );
                }
                if rc.contains(mouse) {
                    chosen = Some(i)
                }
            }
            paint.rect_stroke(
                Rect::from_two_pos(m(world(area.min)), m(world(area.max))),
                0,
                Stroke::new(1.0_f32, palette().acc.gamma_multiply(0.65)),
                StrokeKind::Inside,
            );
            if mini.contains(mouse)
                && ptr.primary_clicked()
                && self.edit.is_none()
                && self.menu.is_none()
            {
                if chosen.is_some() {
                    self.focus = chosen
                } else {
                    self.offset = -(bounds.center().to_vec2() + (mouse - mini.center()) / k) * z
                }
            }
        }
    }
}

#[cfg(test)]
#[test]
fn tight_column_keeps_active_labels_and_positions() {
    let mut p = Project::default();
    let mut busy = task("active");
    plan::set(&mut busy, 1);
    p.nodes.push(Node {
        kind: 2,
        tasks: vec![task("planned"), busy],
        ..Default::default()
    });
    let h = layout(&p.nodes[0]).size.y;
    p.nodes.push(Node {
        id: 1,
        kind: 2,
        y: h,
        ..Default::default()
    });
    let result = board_layouts(&p, &plan::blockers(&p));
    assert!(result[0].rows[0].compact);
    assert!(!result[0].rows[1].compact);
    assert_eq!(result[0].size.y, h - 18.);
    assert_eq!(p.nodes[1].y, h);
}
#[test]
fn blocker_space_respects_neighbor() {
    let mut p = Project::default();
    let mut t = task("Export");
    t.uid = "step".into();
    plan::set(&mut t, 3);
    t.waiting = "A long explanation for a dependency that needs a second line".into();
    p.nodes.push(Node {
        kind: 2,
        tasks: vec![t],
        ..Default::default()
    });
    let base = layout(&p.nodes[0]).size.y;
    let l = board_layouts(&p, &HashMap::new());
    assert_eq!(l[0].rows[0].reason_lines, 2);
    assert_eq!(l[0].size.y, base + 32.);
    p.nodes.push(Node {
        id: 1,
        kind: 2,
        y: base + 16.,
        ..Default::default()
    });
    let l = board_layouts(&p, &HashMap::new());
    assert_eq!(l[0].size.y, base);
    assert_eq!(l[0].rows[0].reason_lines, 0);
    assert!(!l[0].rows[0].compact);
}
