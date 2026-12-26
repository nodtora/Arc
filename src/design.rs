use super::*;
pub fn glyph(p: &Painter, c: Pos2, k: &str, col: Color32) {
    let st = Stroke::new(1.5_f32, col);
    let line = |pts: &[(f32, f32)]| {
        p.add(Shape::line(
            pts.iter().map(|(x, y)| c + vec2(*x, *y)).collect(),
            st,
        ));
    };
    match k {
        "context" => {
            p.rect_stroke(
                Rect::from_center_size(c, vec2(15., 17.)),
                3,
                st,
                StrokeKind::Inside,
            );
            line(&[(-3., -3.), (3., -3.)]);
            line(&[(-3., 1.), (3., 1.)]);
            line(&[(-3., 5.), (0., 5.)]);
        }
        "search" => {
            p.circle_stroke(c - vec2(1.5, 1.5), 5.4, st);
            line(&[(2.5, 2.5), (7., 7.)])
        }
        "panel" => {
            p.rect_stroke(
                Rect::from_center_size(c, vec2(18., 16.)),
                4,
                st,
                StrokeKind::Inside,
            );
            line(&[(-3., -7.), (-3., 7.)])
        }
        "export" => {
            line(&[(-7., 3.), (-7., 7.), (7., 7.), (7., 3.)]);
            line(&[(0., -8.), (0., 2.)]);
            line(&[(-4., -2.), (0., 2.), (4., -2.)])
        }
        "import" => {
            line(&[(-7., 3.), (-7., 7.), (7., 7.), (7., 3.)]);
            line(&[(0., 2.), (0., -8.)]);
            line(&[(-4., -4.), (0., -8.), (4., -4.)])
        }
        "plus" => {
            line(&[(-6., 0.), (6., 0.)]);
            line(&[(0., -6.), (0., 6.)])
        }
        "pen" => line(&[
            (-6., 6.),
            (-5., 2.),
            (4., -7.),
            (7., -4.),
            (-2., 5.),
            (-6., 6.),
        ]),
        "folder" => line(&[
            (-8., 6.),
            (-8., -6.),
            (-2., -6.),
            (0., -4.),
            (8., -4.),
            (8., 6.),
            (-8., 6.),
        ]),
        "route" => {
            for y in [-5., 1.] {
                line(&[(-3., y), (7., y)]);
                p.circle_filled(c + vec2(-7., y), 1.4, col);
            }
            line(&[(-3., 7.), (3., 7.)]);
            p.circle_filled(c + vec2(-7., 7.), 1.4, col);
        }
        "next" => {
            p.circle_stroke(c, 8., st);
            line(&[(-3., 0.), (3., 0.)]);
            line(&[(0., -3.), (3., 0.), (0., 3.)])
        }
        "settings" => {
            for y in [-5., 1., 7.] {
                line(&[(-8., y), (8., y)]);
                let pt = c + vec2(if y == 1. { 4. } else { -3. }, y);
                p.circle_filled(pt, 2.4, palette().panel);
                p.circle_stroke(pt, 2.4, st);
            }
        }
        _ => {}
    }
}
pub fn control(ui: &mut Ui, r: Rect, k: &str, text: &str, kind: u8) -> Response {
    let res = ui
        .allocate_rect(r, Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    let p = ui.painter();
    let hot = res.hovered();
    let color = match kind {
        2 => palette().ink,
        3 => palette().acc,
        _ if hot || kind == 1 => palette().fg,
        _ => palette().dim,
    };
    let bg = match kind {
        2 => palette().solid,
        3 => palette().on,
        _ if hot => palette().border,
        1 => palette().card,
        _ => Color32::TRANSPARENT,
    };
    p.rect_filled(r, 8, bg);
    if kind == 1 {
        p.rect_stroke(
            r,
            8,
            Stroke::new(1_f32, palette().border),
            StrokeKind::Inside,
        );
    }
    if res.has_focus() {
        p.rect_stroke(
            r.expand(1.),
            9,
            Stroke::new(1.5_f32, palette().acc),
            StrokeKind::Outside,
        );
    }
    if text.is_empty() {
        glyph(p, r.center(), k, color)
    } else {
        let left = r.left_center();
        glyph(p, left + vec2(18., 0.), k, color);
        label(p, left + vec2(36., 0.), text, 14., color);
    }
    res
}
pub fn split(ui: &mut Ui, r: Rect, k: &str, text: &str, open: bool) -> (Response, Response) {
    let cut = r.right() - 30.;
    let main = Rect::from_min_max(r.min, pos2(cut, r.max.y));
    let arrow = Rect::from_min_max(pos2(cut, r.min.y), r.max);
    let a = ui
        .allocate_rect(main, Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    let b = ui
        .allocate_rect(arrow, Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    let p = ui.painter();
    p.rect_filled(r, 8, palette().card);
    if a.hovered() {
        let radius = CornerRadius {
            nw: 8,
            sw: 8,
            ne: 0,
            se: 0,
        };
        p.rect_filled(main, radius, palette().border);
    }
    let hot = b.hovered() || open;
    if hot {
        let radius = CornerRadius {
            nw: 0,
            sw: 0,
            ne: 8,
            se: 8,
        };
        p.rect_filled(arrow, radius, palette().border);
    }
    let line = Stroke::new(1_f32, palette().border);
    p.rect_stroke(r, 8, line, StrokeKind::Inside);
    p.line_segment([pos2(cut, r.top() + 8.), pos2(cut, r.bottom() - 8.)], line);
    let left = main.left_center();
    glyph(p, left + vec2(18., 0.), k, palette().fg);
    label(p, left + vec2(36., 0.), text, 14., palette().fg);
    let c = arrow.center() + vec2(0., if open { -1. } else { 0.5 });
    let d = if open { -2.5 } else { 2.5 };
    p.add(Shape::line(
        vec![c + vec2(-4., -d), c + vec2(0., d), c + vec2(4., -d)],
        Stroke::new(1.6_f32, if hot { palette().fg } else { palette().dim }),
    ));
    (a, b)
}
pub fn summary(ui: &Ui, r: Rect, s: [usize; 3]) {
    let p = ui.painter();
    let a = r.min;
    let pct = percent(s);
    p.rect(
        r,
        12,
        palette().card,
        Stroke::new(1_f32, palette().border),
        StrokeKind::Inside,
    );
    label(
        p,
        a + vec2(14., 21.),
        tr("Прогресс проекта", "Project progress"),
        13.,
        palette().fg,
    );
    p.text(
        r.right_top() + vec2(-14., 21.),
        Align2::RIGHT_CENTER,
        format!("{pct}%"),
        FontId::proportional(14.),
        palette().acc,
    );
    for i in 0..32 {
        let dx = (r.width() - 26.) / 32.;
        p.rect_filled(
            Rect::from_min_size(a + vec2(14. + dx * i as f32, 40.), vec2(dx - 2., 11.)),
            1,
            if i * 100 < pct * 32 {
                palette().acc
            } else {
                palette().border
            },
        );
    }
    label(
        p,
        a + vec2(14., 70.),
        &(if english() {
            format!("{} of {} complete", s[0], s[1])
        } else {
            format!("Выполнено {} из {}", s[0], s[1])
        }),
        12.,
        palette().dim,
    );
}
pub fn journey(p: &Painter, r: Rect) {
    let a = palette();
    let mid = r.center();
    let w = r.width().min(1040.);
    let y = mid.y - 92.;
    let l = mid.x - w * 0.32;
    let h = mid.x + w * 0.32;
    let start = mid.x - w * 0.18;
    let mut points = vec![pos2(r.left(), y), pos2(start - 18., y)];
    for j in 0..=36 {
        let t = j as f32 / 36.;
        points.push(pos2(
            start + 18. * (t * 2. - 1.),
            y + 42. * t * t * (3. - 2. * t),
        ));
    }
    points.push(pos2(r.right(), y + 42.));
    p.add(Shape::line(points, Stroke::new(1.35_f32, a.acc)));
    for (i, (x, t)) in [
        (l, tr("ИДЕЯ", "IDEA")),
        (mid.x, tr("ЭТАПЫ", "STAGES")),
        (h, tr("РЕЗУЛЬТАТ", "OUTCOME")),
    ]
    .iter()
    .enumerate()
    {
        let c = pos2(*x, y + if i == 0 { 0. } else { 42. });
        let b = Rect::from_center_size(c, vec2(if i == 2 { 118. } else { 94. }, 27.));
        p.rect(
            b,
            14,
            a.card,
            Stroke::new(1_f32, a.border),
            StrokeKind::Inside,
        );
        let q = b.left_center() + vec2(15., 0.);
        p.add(Shape::convex_polygon(
            vec![
                q - vec2(0., 6.),
                q + vec2(4., 0.),
                q + vec2(0., 6.),
                q - vec2(4., 0.),
            ],
            a.acc,
            Stroke::NONE,
        ));
        p.text(
            c + vec2(8., 0.),
            Align2::CENTER_CENTER,
            t,
            FontId::monospace(11.),
            a.fg,
        );
    }
}
