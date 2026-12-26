use super::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
type Extra = BTreeMap<String, serde_json::Value>;
#[derive(Default, Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Task {
    pub text: String,
    pub uid: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub arc_tags: String,
    pub status: String,
    pub waiting: String,
    pub note: String,
    pub owner: String,
    pub done: bool,
    pub priority: usize,
    pub due: String,
    pub collapsed: bool,
    pub children: Vec<Task>,
    #[serde(flatten)]
    pub extra: Extra,
}
#[derive(Default, Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Node {
    pub id: u64,
    pub name: String,
    pub note: String,
    pub x: f32,
    pub y: f32,
    pub tasks: Vec<Task>,
    pub priority: usize,
    pub due: String,
    pub collapsed: bool,
    #[serde(rename = "type")]
    pub kind: u8,
    pub art: u8,
    pub w: f32,
    pub h: f32,
    pub color: String,
    pub weight: f32,
    pub caption: String,
    pub points: Vec<[f32; 2]>,
    pub asset: String,
    pub image: String,
    #[serde(flatten)]
    pub extra: Extra,
}
#[derive(Default, Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Project {
    pub name: String,
    pub nodes: Vec<Node>,
    pub edges: Vec<serde_json::Value>,
    #[serde(default, skip_serializing_if = "Workspace::empty")]
    pub arc_context: Workspace,
    #[serde(flatten)]
    pub extra: Extra,
}
#[derive(Default, Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Style {
    pub color: String,
    pub heads: usize,
    pub curve: usize,
    pub hard: bool,
    pub from_task: String,
    pub to_task: String,
    pub dash: usize,
}
pub type PathT = Vec<usize>;
pub fn task(name: &str) -> Task {
    Task {
        text: name.into(),
        owner: "both".into(),
        ..Default::default()
    }
}
pub fn check(t: &mut Task, v: bool) {
    t.done = v;
    t.status = if v { "done" } else { "planned" }.into();
    for c in &mut t.children {
        check(c, v)
    }
}
pub fn sync(ts: &mut [Task]) {
    for t in ts {
        if !t.children.is_empty() {
            sync(&mut t.children);
            t.done = t.children.iter().all(|c| c.done);
            if t.done {
                t.status = "done".into()
            } else if t.status == "done" {
                t.status = "planned".into()
            }
        }
    }
}
pub fn counts(ts: &[Task]) -> [usize; 3] {
    let mut out = [0; 3];
    for t in ts {
        let s = if t.children.is_empty() {
            [t.done as usize, 1, (t.owner == "me" && !t.done) as usize]
        } else {
            counts(&t.children)
        };
        for i in 0..3 {
            out[i] += s[i]
        }
    }
    out
}
pub fn progress(p: &Project) -> [usize; 3] {
    p.nodes.iter().fold([0; 3], |mut r, n| {
        let v = counts(&n.tasks);
        for i in 0..3 {
            r[i] += v[i]
        }
        r
    })
}
pub fn percent([a, b, _]: [usize; 3]) -> usize {
    if a == 0 {
        0
    } else if a == b {
        100
    } else {
        ((100 * a + b / 2) / b).min(99)
    }
}
pub fn search(ts: &[Task], q: &str) -> bool {
    ts.iter().any(|t| {
        [&t.text, &t.note, &t.waiting]
            .iter()
            .any(|a| a.to_lowercase().contains(q))
            || q.strip_prefix('#')
                .is_some_and(|tag| labels(&t.arc_tags).iter().any(|v| v == tag))
            || search(&t.children, q)
    })
}
pub fn matches(n: &Node, q: &str) -> bool {
    q.is_empty()
        || n.name.to_lowercase().contains(q)
        || n.note.to_lowercase().contains(q)
        || search(&n.tasks, q)
}
pub fn get<'a>(mut ts: &'a mut Vec<Task>, path: &[usize]) -> &'a mut Vec<Task> {
    for &i in path {
        ts = &mut ts[i].children
    }
    ts
}
pub fn item<'a>(ts: &'a mut Vec<Task>, path: &[usize]) -> &'a mut Task {
    let (i, parent) = path.split_last().unwrap();
    &mut get(ts, parent)[*i]
}
pub fn transfer(
    p: &mut Project,
    src: usize,
    path: &[usize],
    dst: usize,
    mut target: PathT,
    where_: i8,
) -> bool {
    if path.is_empty() || src == dst && target.starts_with(path) {
        return false;
    }
    let (&idx, parent) = path.split_last().unwrap();
    let moved = get(&mut p.nodes[src].tasks, parent).remove(idx);
    if src == dst
        && target.starts_with(parent)
        && target.len() > parent.len()
        && target[parent.len()] > idx
    {
        target[parent.len()] -= 1
    }
    let d = &mut p.nodes[dst];
    d.collapsed = false;
    if target.is_empty() {
        d.tasks.push(moved)
    } else if where_ == 0 {
        let t = item(&mut d.tasks, &target);
        t.collapsed = false;
        t.children.push(moved)
    } else {
        let i = target.pop().unwrap() + usize::from(where_ > 0);
        get(&mut d.tasks, &target).insert(i, moved)
    }
    if p.nodes[src].tasks.is_empty() {
        p.nodes[src].kind = 2
    }
    sync(&mut p.nodes[src].tasks);
    sync(&mut p.nodes[dst].tasks);
    true
}
pub fn hash(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
pub fn parse(b: &[u8]) -> Result<Vec<Project>, String> {
    let mut v: Vec<Project> = serde_json::from_slice(b.strip_prefix(&[239, 187, 191]).unwrap_or(b))
        .map_err(|e| e.to_string())?;
    if v.is_empty() {
        return Err(tr("Пустой список проектов", "Empty project list").into());
    }
    for p in &mut v {
        plan::normalize(p, true)
    }
    Ok(v)
}
pub fn bytes(root: &Path, n: &Node) -> Option<Vec<u8>> {
    if n.asset.len() == 64 && n.asset.bytes().all(|c| c.is_ascii_hexdigit()) {
        fs::read(root.join("media").join(format!("{}.webp", n.asset))).ok()
    } else {
        B64.decode(&n.image).ok()
    }
}
pub fn atomic(file: &Path, b: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    let tmp = file.with_extension("arc9-tmp");
    let mut f = fs::File::create(&tmp)?;
    f.write_all(b)?;
    f.sync_all()?;
    drop(f);
    fs::rename(tmp, file)
}
pub fn export(root: &Path, mut projects: Vec<Project>, path: &Path) -> Result<(), String> {
    for p in &mut projects {
        for n in &mut p.nodes {
            if n.art == 8 && !n.asset.is_empty() {
                n.image = B64.encode(
                    bytes(root, n).ok_or(tr("Изображение недоступно", "Image unavailable"))?,
                );
                n.asset.clear()
            }
        }
    }
    let mut v = serde_json::to_value(projects).unwrap();
    for p in v.as_array_mut().unwrap() {
        for n in p["nodes"].as_array_mut().unwrap() {
            if n["asset"] == "" {
                n.as_object_mut().unwrap().remove("asset");
            }
        }
    }
    atomic(path, &serde_json::to_vec_pretty(&v).unwrap()).map_err(|e| e.to_string())
}
pub fn import(root: &Path, b: &[u8], taken: &[String]) -> Result<Vec<Project>, String> {
    let bad = || -> String {
        tr(
            "Файл не похож на карты Arc",
            "This file does not look like Arc maps",
        )
        .into()
    };
    let b = b.strip_prefix(&[239, 187, 191]).unwrap_or(b);
    let items = match serde_json::from_slice::<serde_json::Value>(b).map_err(|_| bad())? {
        serde_json::Value::Array(a) => a,
        o @ serde_json::Value::Object(_) => vec![o],
        _ => return Err(bad()),
    };
    if items.is_empty() || !items.iter().all(|p| p["nodes"].is_array()) {
        return Err(bad());
    }
    let mut v = parse(&serde_json::to_vec(&items).map_err(|e| e.to_string())?)
        .map_err(|e| format!("{}\n{e}", bad()))?;
    for p in &v {
        if let Some(e) = plan::problem(p) {
            return Err(format!("«{}»: {e}", p.name));
        }
    }
    let mut names = taken.to_vec();
    for p in &mut v {
        for n in &mut p.nodes {
            if n.art == 8 && n.asset.is_empty() && !n.image.is_empty() {
                if let Ok(img) = B64.decode(&n.image) {
                    if image::guess_format(&img).is_ok() {
                        let id = hash(&img);
                        let dir = root.join("media");
                        fs::create_dir_all(&dir)
                            .and_then(|_| atomic(&dir.join(format!("{id}.webp")), &img))
                            .map_err(|e| e.to_string())?;
                        n.asset = id;
                        n.image.clear()
                    }
                }
            }
        }
        let base = if p.name.trim().is_empty() {
            tr("Импортированная карта", "Imported map").to_string()
        } else {
            p.name.clone()
        };
        p.name = if names.contains(&base) {
            let suffix = tr(" · импорт", " · import");
            let mut name = format!("{base}{suffix}");
            let mut j = 2;
            while names.contains(&name) {
                name = format!("{base}{suffix} {j}");
                j += 1
            }
            name
        } else {
            base
        };
        names.push(p.name.clone())
    }
    Ok(v)
}
impl Node {
    pub fn stage(&self) -> bool {
        self.art == 0 && (self.kind == 2 || !self.tasks.is_empty())
    }
    pub fn pos(&self) -> Pos2 {
        pos2(self.x, self.y)
    }
}
impl Project {
    pub fn id(&self) -> u64 {
        self.nodes
            .iter()
            .map(|n| n.id)
            .chain(
                self.arc_context
                    .profiles
                    .iter()
                    .flat_map(|r| r.stages.iter().copied()),
            )
            .max()
            .unwrap_or(0)
            + 1
    }
    pub fn active(&self) -> usize {
        self.nodes
            .iter()
            .position(|n| {
                let [a, b, _] = counts(&n.tasks);
                a < b
            })
            .unwrap_or(0)
    }
    pub fn connect(&mut self, a: u64, b: u64, s: &Style) {
        if a == b && (s.from_task.is_empty() || s.to_task.is_empty() || s.from_task == s.to_task) {
            return;
        }
        let e = serde_json::json!([a, b, s]);
        if let Some(prev) = self.edges.iter_mut().find(|e| {
            e[0] == a
                && e[1] == b
                && e[2]["from_task"].as_str().unwrap_or("") == s.from_task
                && e[2]["to_task"].as_str().unwrap_or("") == s.to_task
        }) {
            *prev = e
        } else {
            self.edges.push(e)
        }
    }
    pub fn delete(&mut self, i: usize) {
        let id = self.nodes.remove(i).id;
        self.edges.retain(|e| e[0] != id && e[1] != id)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn move_branch() {
        let mut p = Project::default();
        p.nodes = vec![Node::default(), Node::default()];
        let mut a = task("a");
        a.children.push(task("child"));
        p.nodes[0].tasks = vec![a, task("b")];
        assert!(!transfer(&mut p, 0, &[0], 0, vec![0, 0], 0));
        assert!(transfer(&mut p, 0, &[0], 0, vec![1], 0));
        assert!(transfer(&mut p, 0, &[0, 0], 1, vec![], 0));
        check(&mut p.nodes[1].tasks[0], true);
        assert_eq!(progress(&p), [1, 2, 0]);
    }
    #[test]
    fn edges() {
        let mut p = Project::default();
        p.nodes.push(Node {
            id: 1,
            ..Default::default()
        });
        p.connect(1, 2, &Style::default());
        p.connect(1, 2, &Style::default());
        assert_eq!(p.edges.len(), 1);
        p.delete(0);
        assert!(p.edges.is_empty())
    }
}

pub fn labels(raw: &str) -> Vec<String> {
    let mut out = Vec::new();
    for t in raw
        .split([',', ';'])
        .map(|s| s.trim().trim_start_matches('#').trim().to_lowercase())
    {
        if !t.is_empty() && !out.contains(&t) {
            out.push(t)
        }
    }
    out
}
#[derive(Default, Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Workspace {
    pub sections: Vec<Section>,
    pub profiles: Vec<Profile>,
    #[serde(flatten)]
    pub extra: Extra,
}
#[derive(Default, Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Section {
    pub title: String,
    pub text: String,
    #[serde(flatten)]
    pub extra: Extra,
}
#[derive(Default, Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Profile {
    pub name: String,
    pub tags: String,
    pub stages: Vec<u64>,
    pub sections: Vec<usize>,
    #[serde(flatten)]
    pub extra: Extra,
}
impl Workspace {
    fn empty(&self) -> bool {
        self.sections.is_empty() && self.profiles.is_empty() && self.extra.is_empty()
    }
    pub fn remove_section(&mut self, i: usize) {
        self.sections.remove(i);
        for p in &mut self.profiles {
            p.sections.retain(|v| *v != i);
            for v in &mut p.sections {
                if *v > i {
                    *v -= 1
                }
            }
        }
    }
    pub fn valid(&self) -> bool {
        fn unique<'a>(xs: impl Iterator<Item = &'a String>) -> bool {
            let mut names = std::collections::HashSet::new();
            xs.map(|s| s.trim().to_lowercase())
                .all(|s| !s.is_empty() && names.insert(s))
        }
        unique(self.sections.iter().map(|s| &s.title))
            && unique(self.profiles.iter().map(|p| &p.name))
    }
}
