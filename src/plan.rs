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
fn number(
    ts: &mut [Task],
    parent: &str,
    reserved: &HashSet<String>,
    used: &mut HashSet<String>,
    initial: bool,
) {
    for t in ts {
        if t.uid.trim().is_empty() || used.contains(&t.uid) {
            // Derive a reproducible identity until the GUI saves it. Never take
            // an explicit ID from a later entry or revive a dangling reference.
            let seed = if initial {
                format!(
                    "legacy-{}",
                    &hash(format!("{parent}\0{}", t.text).as_bytes())[..20]
                )
            } else {
                format!(
                    "t{:x}",
                    std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap()
                        .as_nanos()
                )
            };
            let mut uid = seed.clone();
            let mut suffix = 1;
            while reserved.contains(&uid) || used.contains(&uid) {
                suffix += 1;
                uid = format!("{seed}-{suffix}");
            }
            t.uid = uid;
        }
        used.insert(t.uid.clone());
        if t.status == "done" {
            t.done = true
        }
        t.status = STATES[state(t)].into();
        number(&mut t.children, &t.uid, reserved, used, initial);
    }
}
pub fn normalize(p: &mut Project, initial: bool) {
    normalize_after(p, initial, None)
}
pub fn normalize_after(p: &mut Project, initial: bool, old: Option<&Project>) {
    let mut reserved: HashSet<_> = index(p)
        .into_iter()
        .map(|(_, _, t)| t.uid.clone())
        .collect();
    for edge in &p.edges {
        for key in ["from_task", "to_task"] {
            if let Some(uid) = edge[2][key].as_str() {
                reserved.insert(uid.to_owned());
            }
        }
    }
    let mut used = HashSet::new();
    for n in &mut p.nodes {
        number(
            &mut n.tasks,
            &n.id.to_string(),
            &reserved,
            &mut used,
            initial,
        );
        sync(&mut n.tasks);
    }
    if !initial {
        let ids: HashMap<_, _> = index(p)
            .iter()
            .map(|(i, _, t)| (t.uid.clone(), p.nodes[*i].id))
            .collect();
        let previous: HashSet<_> = old
            .into_iter()
            .flat_map(index)
            .map(|(_, _, t)| t.uid.as_str())
            .collect();
        p.edges.retain_mut(|e| {
            for (k, key) in ["from_task", "to_task"].iter().enumerate() {
                if let Some(uid) = e[2][*key].as_str().filter(|s| !s.is_empty()) {
                    if let Some(id) = ids.get(uid) {
                        e[k] = serde_json::json!(*id);
                    } else if previous.contains(uid) {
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
    // A virtual vertex per required edge avoids expanding A × B leaf pairs.
    let mut graph: HashMap<Vertex, Vec<Vertex>> = HashMap::new();
    let mut incoming: HashMap<Vertex, usize> = HashMap::new();
    #[derive(Clone, Hash, PartialEq, Eq)]
    enum Vertex {
        Task(String),
        Edge(usize),
    }
    let mut link = |a: Vertex, b: Vertex| {
        incoming.entry(a.clone()).or_default();
        *incoming.entry(b.clone()).or_default() += 1;
        graph.entry(a).or_default().push(b);
    };
    for (i, e) in p
        .edges
        .iter()
        .enumerate()
        .filter(|(_, e)| e[2]["hard"] == true)
    {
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
        for uid in from {
            link(Vertex::Task(uid), Vertex::Edge(i))
        }
        for uid in to {
            link(Vertex::Edge(i), Vertex::Task(uid))
        }
    }
    let mut roots: Vec<_> = incoming
        .iter()
        .filter(|(_, deg)| **deg == 0)
        .map(|(v, _)| v.clone())
        .collect();
    let mut visited = 0;
    while let Some(v) = roots.pop() {
        visited += 1;
        for next in graph.remove(&v).unwrap_or_default() {
            let deg = incoming.get_mut(&next).unwrap();
            *deg -= 1;
            if *deg == 0 {
                roots.push(next)
            }
        }
    }
    if visited != incoming.len() {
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
#[allow(dead_code)]
#[derive(Clone, Debug)]
pub struct Cause {
    pub uid: Option<String>,
    pub stage: Option<u64>,
    pub label: String,
    pub edge: Option<usize>,
    pub unknown: bool,
}
pub type Causes = HashMap<String, Vec<Cause>>;
pub fn causes(p: &Project) -> Causes {
    let mut result = Causes::new();
    for (i, e) in p
        .edges
        .iter()
        .enumerate()
        .filter(|(_, e)| e[2]["hard"] == true)
    {
        let Some((target, task)) = endpoint(p, e, 1) else {
            continue;
        };
        let source = endpoint(p, e, 0);
        let cause = match source {
            Some((node, Some(t))) if !t.done => Cause {
                uid: Some(t.uid.clone()),
                stage: Some(node.id),
                label: format!("{} · {}", node.name, t.text),
                edge: Some(i),
                unknown: false,
            },
            Some((node, None)) if !node.tasks.is_empty() && percent(counts(&node.tasks)) < 100 => {
                Cause {
                    uid: None,
                    stage: Some(node.id),
                    label: node.name.clone(),
                    edge: Some(i),
                    unknown: false,
                }
            }
            _ if source.is_none_or(|(n, _)| n.tasks.is_empty()) => Cause {
                uid: None,
                stage: e[0].as_u64(),
                label: format!(
                    "{} #{}",
                    tr("Повреждённая зависимость", "Broken dependency"),
                    i + 1
                ),
                edge: Some(i),
                unknown: true,
            },
            _ => continue,
        };
        let mut targets = vec![];
        walk(
            task.map(std::slice::from_ref).unwrap_or(&target.tasks),
            &mut vec![],
            &mut targets,
        );
        for (_, t) in targets {
            result.entry(t.uid.clone()).or_default().push(cause.clone());
        }
    }
    for (stage, _, t) in index(p) {
        if !t.children.is_empty() && matches!(state(t), 2 | 3) {
            let mut children = vec![];
            walk(&t.children, &mut vec![], &mut children);
            for (_, child) in children {
                result.entry(child.uid.clone()).or_default().push(Cause {
                    uid: Some(t.uid.clone()),
                    stage: Some(p.nodes[stage].id),
                    label: t.text.clone(),
                    edge: None,
                    unknown: false,
                });
            }
        }
    }
    result
}
pub fn blockers(p: &Project) -> HashMap<String, Vec<String>> {
    causes(p)
        .into_iter()
        .map(|(id, items)| (id, items.into_iter().map(|c| c.label).collect()))
        .collect()
}
pub fn action_group(t: &Task, blocked: bool) -> usize {
    match state(t) {
        2 => 0,
        4 => 4,
        3 => 3,
        _ if blocked => 3,
        0 => 1,
        _ => 2,
    }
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
        let group = action_group(t, w.contains_key(&t.uid));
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
