use super::*;
use std::collections::{HashMap, HashSet};
pub const STATES: [&str; 5] = ["planned", "active", "decision", "blocked", "done"];
pub fn labels() -> [&'static str; 5] {
    [
        tr("Запланировано", "Planned"),
        tr("В работе", "In progress"),
        tr("Ждёт решения", "Awaiting decision"),
        tr("Заблокировано", "Blocked"),
        tr("Готово", "Done"),
    ]
}
pub fn state(t: &Task) -> usize {
    if t.done {
        4
    } else {
        STATES[..4].iter().position(|v| t.status == *v).unwrap_or(0)
    }
}
pub fn set(t: &mut Task, s: usize) {
    if s == 4 || t.done && s != 4 {
        check(t, s == 4)
    }
    t.status = STATES[s].into();
    t.done = s == 4;
}
pub fn walk<'a>(ts: &'a [Task], base: &mut PathT, out: &mut Vec<(PathT, &'a Task)>) {
    for (i, t) in ts.iter().enumerate() {
        base.push(i);
        out.push((base.clone(), t));
        walk(&t.children, base, out);
        base.pop();
    }
}
pub fn rows(n: &Node) -> Vec<(PathT, &Task)> {
    let mut out = vec![];
    walk(&n.tasks, &mut vec![], &mut out);
    out
}
pub fn index(p: &Project) -> Vec<(usize, PathT, &Task)> {
    p.nodes
        .iter()
        .enumerate()
        .flat_map(|(i, n)| rows(n).into_iter().map(move |(path, t)| (i, path, t)))
        .collect()
}
fn number(ts: &mut [Task], used: &mut HashSet<String>, seed: &str, seq: &mut usize) {
    for t in ts {
        *seq += 1;
        if t.uid.is_empty() || used.contains(&t.uid) {
            loop {
                let k = format!("{seed}-{}", *seq);
                if !used.contains(&k) {
                    t.uid = k;
                    break;
                }
                *seq += 1
            }
        }
        used.insert(t.uid.clone());
        if t.status == "done" {
            t.done = true
        }
        t.status = STATES[state(t)].into();
        number(&mut t.children, used, seed, seq)
    }
}
pub fn normalize(p: &mut Project, initial: bool) {
    let mut used = HashSet::new();
    let mut seq = 0;
    let seed = if initial {
        "t".to_string()
    } else {
        format!(
            "t{:x}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        )
    };
    for n in &mut p.nodes {
        number(&mut n.tasks, &mut used, &seed, &mut seq);
        sync(&mut n.tasks)
    }
    if !initial {
        let ids: HashMap<_, _> = index(p)
            .iter()
            .map(|(i, _, t)| (t.uid.clone(), p.nodes[*i].id))
            .collect();
        p.edges.retain_mut(|e| {
            for (k, key) in ["from_task", "to_task"].iter().enumerate() {
                if let Some(uid) = e[2][*key].as_str().filter(|s| !s.is_empty()) {
                    if let Some(id) = ids.get(uid) {
                        e[k] = serde_json::json!(*id)
                    } else {
                        return false;
                    }
                }
            }
            true
        });
    }
}
pub fn endpoint<'a>(
    p: &'a Project,
    e: &serde_json::Value,
    k: usize,
) -> Option<(&'a Node, Option<&'a Task>)> {
    let n = p.nodes.iter().find(|n| e[k] == n.id)?;
    let id = e[2][if k == 0 { "from_task" } else { "to_task" }]
        .as_str()
        .unwrap_or("");
    if id.is_empty() {
        Some((n, None))
    } else {
        rows(n)
            .into_iter()
            .find(|(_, t)| t.uid == id)
            .map(|(_, t)| (n, Some(t)))
    }
}
fn leaves_of(n: &Node, t: Option<&Task>) -> Vec<String> {
    let ts = t.map(std::slice::from_ref).unwrap_or(&n.tasks);
    let mut v = vec![];
    walk(ts, &mut vec![], &mut v);
    v.into_iter()
        .filter(|(_, t)| t.children.is_empty())
        .map(|(_, t)| t.uid.clone())
        .collect()
}
pub fn problem(p: &Project) -> Option<String> {
    let mut graph: HashMap<String, Vec<String>> = HashMap::new();
    for e in p.edges.iter().filter(|e| e[2]["hard"] == true) {
        let (Some((a, u)), Some((b, v))) = (endpoint(p, e, 0), endpoint(p, e, 1)) else {
            return Some(tr("Не найдена задача для связи", "Linked task not found").into());
        };
        let from = leaves_of(a, u);
        let to = leaves_of(b, v);
        if from.is_empty() || to.is_empty() {
            return Some(
                tr(
                    "Для обязательной связи нужны задачи с обеих сторон.",
                    "A required link needs tasks on both sides.",
                )
                .into(),
            );
        }
        for s in from {
            graph.entry(s).or_default().extend(to.clone())
        }
    }
    fn cycle<'a>(
        v: &'a str,
        g: &'a HashMap<String, Vec<String>>,
        seen: &mut HashSet<&'a str>,
        done: &mut HashSet<&'a str>,
    ) -> bool {
        if done.contains(v) {
            return false;
        }
        if !seen.insert(v) {
            return true;
        }
        if let Some(ids) = g.get(v) {
            for s in ids {
                if cycle(s, g, seen, done) {
                    return true;
                }
            }
        }
        done.insert(v);
        false
    }
    let (mut seen, mut done) = (HashSet::new(), HashSet::new());
    if graph.keys().any(|k| cycle(k, &graph, &mut seen, &mut done)) {
        return Some(
            tr(
                "Зависимость создаёт замкнутый круг.",
                "This dependency would create a cycle.",
            )
            .into(),
        );
    }
    None
}
#[allow(dead_code)]
pub fn contains(t: &Task, id: &str) -> bool {
    t.uid == id || t.children.iter().any(|c| contains(c, id))
}
pub fn blockers(p: &Project) -> HashMap<String, Vec<String>> {
    let mut waits: HashMap<String, Vec<String>> = HashMap::new();
    for e in p.edges.iter().filter(|e| e[2]["hard"] == true) {
        if let (Some((a, u)), Some((b, v))) = (endpoint(p, e, 0), endpoint(p, e, 1)) {
            let done = u
                .map(|t| t.done)
                .unwrap_or_else(|| percent(counts(&a.tasks)) == 100);
            if !done {
                let label = u
                    .map(|t| format!("{} · {}", a.name, t.text))
                    .unwrap_or_else(|| a.name.clone());
                let mut ts = vec![];
                walk(
                    v.map(std::slice::from_ref).unwrap_or(&b.tasks),
                    &mut vec![],
                    &mut ts,
                );
                for (_, t) in ts {
                    waits.entry(t.uid.clone()).or_default().push(label.clone())
                }
            }
        }
    }
    for (_, _, t) in index(p) {
        if !t.children.is_empty() && matches!(state(t), 2 | 3) {
            for c in &t.children {
                let mut ts = vec![];
                walk(std::slice::from_ref(c), &mut vec![], &mut ts);
                for (_, child) in ts {
                    waits
                        .entry(child.uid.clone())
                        .or_default()
                        .push(t.text.clone())
                }
            }
        }
    }
    waits
}
pub fn next(p: &Project) -> Vec<(usize, PathT, &Task, usize, String)> {
    let w = blockers(p);
    let mut out = vec![];
    for (i, path, t) in index(p) {
        let s = state(t);
        if t.done || (!t.children.is_empty() && s < 2) {
            continue;
        }
        let mut reasons = w.get(&t.uid).cloned().unwrap_or_default();
        if matches!(s, 2 | 3) && !t.waiting.is_empty() {
            reasons.insert(0, t.waiting.clone())
        }
        let reason = reasons.join(", ");
        let group = if s == 2 {
            0
        } else if s == 3 || w.contains_key(&t.uid) {
            3
        } else if s == 0 {
            1
        } else {
            2
        };
        out.push((i, path, t, group, reason))
    }
    out.sort_by_key(|(_, _, t, g, _)| {
        (
            *g,
            std::cmp::Reverse(t.priority),
            t.due.is_empty(),
            t.due.clone(),
        )
    });
    out
}
pub fn check_change(old: &Project, new: &Project) -> Option<String> {
    if let Some(e) = problem(new) {
        return Some(e);
    }
    let old_states: HashMap<_, _> = index(old)
        .into_iter()
        .map(|(_, _, t)| (&t.uid, state(t)))
        .collect();
    let blocks = blockers(new);
    for (_, _, t) in index(new) {
        if matches!(state(t), 1 | 4) && old_states.get(&t.uid) != Some(&state(t)) {
            if let Some(reasons) = blocks.get(&t.uid) {
                return Some(if english() {
                    format!("“{}” is waiting for: {}", t.text, reasons.join(", "))
                } else {
                    format!("«{}» ждёт завершения: {}", t.text, reasons.join(", "))
                });
            }
        }
    }
    None
}
