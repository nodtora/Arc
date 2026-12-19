use super::*;

fn state(ctx: &Context) -> (bool, bool) {
    ctx.input(|i| {
        (
            i.viewport().maximized.unwrap_or(false),
            i.viewport().fullscreen.unwrap_or(false),
        )
    })
}
fn toggle(ctx: &Context) {
    let (max, full) = state(ctx);
    ctx.send_viewport_cmd(if full {
        ViewportCommand::Fullscreen(false)
    } else {
        ViewportCommand::Maximized(!max)
    });
}

pub fn caption(ui: &mut Ui, r: Rect, drag_left: f32, drag_right: f32) {
    let ctx = ui.ctx().clone();
    let (max, full) = state(&ctx);
    let x = r.right() - 121.;
    let drag = Rect::from_min_max(
        pos2(drag_left, r.top() - 8.),
        pos2(drag_right, r.bottom() + 8.),
    );
    if drag.is_positive() {
        let hit = ui.interact(drag, ui.id().with("window-drag"), Sense::click_and_drag());
        if hit.double_clicked() {
            toggle(&ctx)
        } else if hit.drag_started_by(PointerButton::Primary) && !full {
            ctx.send_viewport_cmd(ViewportCommand::StartDrag)
        }
    }
    let p = palette();
    let painter = ui.painter();
    painter.line_segment(
        [pos2(x - 8., r.top() + 6.), pos2(x - 8., r.bottom() - 6.)],
        Stroke::new(1_f32, p.border),
    );
    let names = [
        tr("Свернуть", "Minimize"),
        if max || full {
            tr("Восстановить", "Restore")
        } else {
            tr("Развернуть", "Maximize")
        },
        tr("Закрыть", "Close"),
    ];
    for (i, name) in names.iter().enumerate() {
        let c = pos2(x + 20. + i as f32 * 41., r.center().y);
        let area = Rect::from_center_size(c, vec2(38., 32.));
        let res = ui
            .interact(area, ui.id().with(("caption", i)), Sense::click())
            .on_hover_text(*name);
        let hot = res.hovered();
        if hot {
            painter.rect_filled(
                area,
                8,
                if i == 2 {
                    Color32::from_rgb(193, 54, 67)
                } else {
                    p.on
                },
            );
        }
        let stroke = Stroke::new(
            1.45_f32,
            if hot && i == 2 {
                Color32::WHITE
            } else if hot {
                p.acc
            } else {
                p.fg
            },
        );
        match i {
            0 => {
                painter.line_segment([c + vec2(-6., 3.), c + vec2(6., 3.)], stroke);
            }
            1 if max || full => {
                painter.add(Shape::line(
                    vec![
                        c + vec2(-2., -4.),
                        c + vec2(-2., -6.),
                        c + vec2(6., -6.),
                        c + vec2(6., 2.),
                        c + vec2(4., 2.),
                    ],
                    stroke,
                ));
                painter.rect_stroke(
                    Rect::from_center_size(c + vec2(-1., 1.), Vec2::splat(11.)),
                    2,
                    stroke,
                    StrokeKind::Inside,
                );
            }
            1 => {
                painter.rect_stroke(
                    Rect::from_center_size(c, vec2(13., 12.)),
                    3,
                    stroke,
                    StrokeKind::Inside,
                );
            }
            _ => {
                for dy in [-5., 5.] {
                    painter.line_segment([c + vec2(-5., dy), c + vec2(5., -dy)], stroke);
                }
            }
        }
        if res.clicked() {
            match i {
                0 => ctx.send_viewport_cmd(ViewportCommand::Minimized(true)),
                1 => toggle(&ctx),
                _ => ctx.send_viewport_cmd(ViewportCommand::Close),
            }
        }
    }
}

// Native gestures keep Windows snapping and the system resize cursor.
pub fn edges(ctx: &Context) -> bool {
    let (max, full) = state(ctx);
    if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::F11)) {
        ctx.send_viewport_cmd(ViewportCommand::Fullscreen(!full))
    }
    if max || full {
        return false;
    }
    let Some(pt) = ctx.pointer_hover_pos() else {
        return false;
    };
    let r = ctx.screen_rect();
    if !r.contains(pt) {
        return false;
    }
    use ResizeDirection::*;
    let d = match (
        pt.x < 5.,
        pt.x > r.right() - 5.,
        pt.y < 5.,
        pt.y > r.bottom() - 5.,
    ) {
        (true, _, true, _) => NorthWest,
        (true, _, _, true) => SouthWest,
        (_, true, true, _) => NorthEast,
        (_, true, _, true) => SouthEast,
        (true, _, _, _) => West,
        (_, true, _, _) => East,
        (_, _, true, _) => North,
        (_, _, _, true) => South,
        _ => return false,
    };
    ctx.set_cursor_icon(match d {
        West | East => CursorIcon::ResizeHorizontal,
        North | South => CursorIcon::ResizeVertical,
        NorthWest | SouthEast => CursorIcon::ResizeNwSe,
        _ => CursorIcon::ResizeNeSw,
    });
    if ctx.input(|i| i.pointer.primary_pressed()) {
        ctx.send_viewport_cmd(ViewportCommand::BeginResize(d))
    }
    true
}
