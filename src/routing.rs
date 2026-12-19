use super::*;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

// A route may run along the outside of a padded rectangle.
fn clear(a: Pos2, b: Pos2, walls: &[Rect]) -> bool {
    let span = Rect::from_two_pos(a, b);
    !walls.iter().any(|r| {
        r.left() < span.right()
            && r.right() > span.left()
            && r.top() < span.bottom()
            && r.bottom() > span.top()
    })
}
fn simplify(points: Vec<Pos2>) -> Vec<Pos2> {
    let mut out: Vec<Pos2> = Vec::new();
    for q in points {
        if out.last() == Some(&q) {
            continue;
        }
        let n = out.len();
        if n >= 2 {
            let a = out[n - 1] - out[n - 2];
            let b = q - out[n - 1];
            if a.x * b.y == a.y * b.x && a.dot(b) > 0. {
                out.pop();
            }
        }
        out.push(q)
    }
    out
}
fn round(path: Vec<Pos2>, radius: f32) -> Vec<Pos2> {
    if radius == 0. || path.len() < 3 {
        return path;
    }
    let mut out = vec![path[0]];
    for t in path.windows(3) {
        let (a, b, c) = (t[0], t[1], t[2]);
        let d = radius.min(a.distance(b) * 0.5).min(b.distance(c) * 0.5);
        let (start, end) = (b + (a - b).normalized() * d, b + (c - b).normalized() * d);
        for i in 0..=10 {
            let u = i as f32 / 10.;
            let pt = start.lerp(b, u).lerp(b.lerp(end, u), u);
            if out.last() != Some(&pt) {
                out.push(pt)
            }
        }
    }
    out.push(*path.last().unwrap());
    out
}
// Only visit intersections of obstacle boundaries and port coordinates.
// Incoming direction is part of the state so turns can carry a penalty.
fn detour(a: Pos2, b: Pos2, walls: &[Rect], z: f32) -> Option<Vec<Pos2>> {
    let mut xs = vec![a.x, b.x];
    let mut ys = vec![a.y, b.y];
    for r in walls {
        xs.extend([r.left(), r.right()]);
        ys.extend([r.top(), r.bottom()]);
    }
    for l in [&mut xs, &mut ys] {
        l.sort_by(f32::total_cmp);
        l.dedup();
    }
    let key = |v: Pos2| {
        (
            xs.iter().position(|x| *x == v.x).unwrap(),
            ys.iter().position(|y| *y == v.y).unwrap(),
        )
    };
    let (x, y) = key(a);
    let start = (x, y, 2usize);
    let mut queue = BinaryHeap::new();
    let mut prev = HashMap::new();
    let mut best = HashMap::new();
    best.insert(start, 0u64);
    queue.push(Reverse((0u64, 0u64, start)));
    while let Some(Reverse((_, cost, state))) = queue.pop() {
        if best[&state] != cost {
            continue;
        }
        let (x, y, axis) = state;
        let q = pos2(xs[x], ys[y]);
        if q == b {
            let mut path = vec![b];
            let mut s = state;
            while s != start {
                s = prev[&s];
                path.push(pos2(xs[s.0], ys[s.1]));
            }
            path.reverse();
            return Some(path);
        }
        for (i, j, k) in [
            (x.wrapping_sub(1), y, 0),
            (x + 1, y, 0),
            (x, y.wrapping_sub(1), 1),
            (x, y + 1, 1),
        ] {
            if i >= xs.len() || j >= ys.len() {
                continue;
            }
            let to = pos2(xs[i], ys[j]);
            if !clear(q, to, walls) {
                continue;
            }
            let next = (i, j, k);
            let turn = if axis != 2 && axis != k { 32. * z } else { 0. };
            let g = cost + ((q.distance(to) + turn) * 1024.).ceil() as u64;
            if best.get(&next).is_some_and(|v| *v <= g) {
                continue;
            }
            best.insert(next, g);
            prev.insert(next, state);
            let h = ((b.x - to.x).abs() + (b.y - to.y).abs()) * 1024.;
            queue.push(Reverse((g + h as u64, g, next)));
        }
    }
    None
}
pub fn route(
    rects: &[Rect],
    src: usize,
    dst: usize,
    a: Rect,
    b: Rect,
    style: &Style,
    z: f32,
) -> Vec<Pos2> {
    let horizontal = src == dst
        || !style.from_task.is_empty()
        || !style.to_task.is_empty()
        || (a.center().x - b.center().x).abs() >= (a.width() + b.width()) / 2.;
    let right = a.center().x <= b.center().x;
    let down = a.center().y <= b.center().y;
    let side = if right { 0 } else { 1 };
    let vert = if down { 2 } else { 3 };
    let preferred = if src == dst {
        (0, 0)
    } else if horizontal {
        (side, side ^ 1)
    } else {
        (vert, vert ^ 1)
    };
    let port = |r: Rect, i| match i {
        0 => (r.right_center(), Vec2::X),
        1 => (r.left_center(), -Vec2::X),
        2 => (r.center_bottom(), Vec2::Y),
        _ => (r.center_top(), -Vec2::Y),
    };
    let mut choices = vec![preferred];
    for i in 0..4 {
        for j in 0..4 {
            if (i >= 2 && !style.from_task.is_empty())
                || (j >= 2 && !style.to_task.is_empty())
                || src == dst && i != j
                || preferred == (i, j)
            {
                continue;
            }
            choices.push((i, j));
        }
    }
    for padding in [16., 6., 1.] {
        let pad = padding * z;
        let walls: Vec<_> = rects.iter().map(|r| r.expand(pad)).collect();
        for &(i, j) in &choices {
            let (u, du) = port(a, i);
            let (v, dv) = port(b, j);
            if u == v {
                continue;
            }
            let start = u + du * pad;
            let end = v + dv * pad;
            if walls.iter().enumerate().any(|(k, r)| {
                k != src && !clear(u, start, &[*r]) || k != dst && !clear(v, end, &[*r])
            }) {
                continue;
            }
            let mid = (end - start) * du.abs() * 0.5;
            let simple = simplify(vec![start, start + mid, end - mid, end]);
            let mut path = vec![u];
            if style.curve == 1
                && i != j
                && rects.iter().enumerate().all(|(k, r)| {
                    k == src || k == dst || !r.expand(pad).intersects(Rect::from_two_pos(u, v))
                })
                && (v - u).dot(du) > 0.
                && (u - v).dot(dv) > 0.
            {
                return vec![u, v];
            }
            if simple.windows(2).all(|s| clear(s[0], s[1], &walls)) {
                path.extend(simple)
            } else if let Some(d) = detour(start, end, &walls, z) {
                path.extend(d)
            } else {
                continue;
            }
            path.push(v);
            let path = simplify(path);
            return round(path, if style.curve == 2 { 0. } else { pad * 0.95 });
        }
    }
    // Overlapping cards may have no exposed port. Never draw through their contents.
    vec![]
}
#[cfg(test)]
mod tests {
    use super::*;
    fn box_at(x: f32, y: f32) -> Rect {
        Rect::from_min_size(pos2(x, y), vec2(180., 200.))
    }
    #[test]
    fn avoid_middle_in_both_directions() {
        for z in [0.2, 1., 2.5] {
            for curve in 0..3 {
                let cards = [box_at(0., 0.), box_at(260., -30.), box_at(520., 0.)];
                for (i, j) in [(0, 2), (2, 0)] {
                    let path = route(
                        &cards,
                        i,
                        j,
                        cards[i],
                        cards[j],
                        &Style {
                            curve,
                            ..Default::default()
                        },
                        z,
                    );
                    assert!(path.len() > 4);
                    assert!(path.windows(2).all(|s| clear(s[0], s[1], &cards)));
                }
            }
        }
    }
    #[test]
    fn rounded_and_moving() {
        let mut cards = [box_at(0., 0.), box_at(250., 300.), box_at(500., 80.)];
        let visible = route(&cards, 0, 2, cards[0], cards[2], &Style::default(), 1.);
        assert!(visible.len() > 10);
        cards[1] = box_at(250., 0.);
        let moved = route(&cards, 0, 2, cards[0], cards[2], &Style::default(), 1.);
        assert_ne!(visible, moved);
        assert!(!moved.is_empty());
        assert!(moved.windows(2).all(|s| clear(s[0], s[1], &cards)));
    }
    #[test]
    fn same_card_tasks() {
        let cards = [box_at(0., 0.)];
        let row = |y| Rect::from_min_size(pos2(0., y), vec2(180., 30.));
        let path = route(
            &cards,
            0,
            0,
            row(30.),
            row(120.),
            &Style {
                from_task: "a".into(),
                to_task: "b".into(),
                ..Default::default()
            },
            1.,
        );
        assert!(path.len() > 10);
        assert!(path.iter().all(|q| q.x >= 180.));
    }
}
