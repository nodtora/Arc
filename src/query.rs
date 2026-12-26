use super::*;
use std::collections::{HashSet, VecDeque};

const GROUPS: [&str; 5] = ["decision", "ready", "active", "blocked", "done"];
const TOOLS: [(&str, &str, &[&str]); 5] = [
    ("list_maps", "Maps and progress", &[]),
    ("open_map", "Map structure", &["map"]),
    ("find_task", "Query or filter tasks", &["map"]),
    ("get_task", "Task and prerequisites", &["map", "uid"]),
    (
        "next_actions",
        "view=summary or context (sections by title). Reuse rev as if_revision only with cached results.",
        &["map"],
    ),
];

fn fields(tool: &str, required: &[&str]) -> V {
    let string = json!({"type":"string","minLength":1});
    let mut props = json!({});
    for key in required {
        props[*key] = string.clone()
    }
    if tool == "list_maps" {
        return props;
    }
    props["if_revision"] = string.clone();
    props["detail"] = json!({"enum":["minimal","compact","standard","full"]});
    props["max_bytes"] = json!({"type":"integer","minimum":512,"maximum":65536});
    if tool == "get_task" {
        props["depth"] = json!({"type":"integer","minimum":0,"maximum":3});
        return props;
    }
    props["limit"] = json!({"type":"integer","minimum":1,"maximum":50});
    props["cursor"] = string.clone();
    props["stage_id"] = json!({"type":"integer","minimum":0});
    if tool == "open_map" {
        return props;
    }
    props["tags"] = json!({"type":"array","minItems":1,"items":string});
    props["profile"] = string.clone();
    props["status"] = json!({"type":"array","minItems":1,"items":{"enum":plan::STATES}});
    props["owner"] = json!({"type":"array","minItems":1,"items":{"type":"string"}});
    props["priority"] = json!({"type":"array","minItems":1,"items":{"enum":[0,1,2,3]}});
    match tool {
        "find_task" => props["query"] = string,
        "next_actions" => {
            props["group"] = json!({"enum":&GROUPS[..4]});
            props["sections"] = json!({"type":"array","minItems":1,"items":string});
            props["view"] = json!({"enum":["summary","list","context"]})
        }
        _ => (),
    }
    props
}
pub fn schema() -> V {
    let tools=TOOLS.iter().map(|(name,desc,keys)|{
        let mut props=fields(name,keys);
        for spec in props.as_object_mut().unwrap().values_mut(){
            if let Some(obj)=spec.as_object_mut(){obj.remove("minLength");}
        }
        let schema=json!({"type":"object","properties":props,"required":keys,"additionalProperties":false});
        json!({"name":name,"description":desc,"annotations":{"readOnlyHint":true},"inputSchema":schema})
    });
    V::Array(tools.collect())
}
fn valid(spec: &V, v: &V) -> bool {
    if let Some(options) = spec["enum"].as_array() {
        return options.contains(v);
    }
    match spec["type"].as_str() {
        Some("string") => v
            .as_str()
            .is_some_and(|s| s.len() >= spec["minLength"].as_u64().unwrap_or(0) as usize),
        Some("integer") => v.as_u64().is_some_and(|i| {
            i >= spec["minimum"].as_u64().unwrap_or(0)
                && i <= spec["maximum"].as_u64().unwrap_or(u64::MAX)
        }),
        Some("array") => v.as_array().is_some_and(|items| {
            !items.is_empty() && items.iter().all(|i| valid(&spec["items"], i))
        }),
        _ => false,
    }
}
pub fn validate(tool: &str, a: &V) -> Result<bool, String> {
    let keys = TOOLS.iter().find(|t| t.0 == tool).ok_or("Unknown tool")?.2;
    let props = fields(tool, keys);
    let args = a.as_object().ok_or("Invalid arguments")?;
    if keys.iter().any(|k| !args.contains_key(*k)) || args.iter().any(|(k, v)| !valid(&props[k], v))
    {
        return Err("Invalid arguments".into());
    }
    if tool == "find_task"
        && ![
            "query", "stage_id", "priority", "owner", "status", "profile", "tags",
        ]
        .iter()
        .any(|k| args.contains_key(*k))
    {
        return Err("Supply query or a filter".into());
    }
    Ok(args
        .keys()
        .any(|k| !keys.contains(&k.as_str()) && k != "query"))
}

struct Row<'a> {
    node: &'a Node,
    task: &'a Task,
    path: PathT,
    group: usize,
}
fn matches_filter(a: &V, key: &str, v: V) -> bool {
    a[key].as_array().is_none_or(|values| values.contains(&v))
}
fn render(row: &Row, causes: &plan::Causes, detail: &str, q: &str) -> V {
    let t = row.task;
    let mut obj = json!({"uid":t.uid,"text":t.text,"stage_id":row.node.id,"status":plan::STATES[plan::state(t)]});
    if matches!(detail, "standard" | "full") && !t.arc_tags.is_empty() {
        obj["tags"] = json!(labels(&t.arc_tags));
    }
    if row.group != 4 {
        obj["group"] = json!(GROUPS[row.group])
    }
    if !t.waiting.is_empty() {
        obj["waiting"] = json!(t.waiting)
    }
    if let Some(items) = causes.get(&t.uid) {
        obj["requires"] = V::Array(
            items
                .iter()
                .map(|c| {
                    if c.unknown {
                        return json!({"dependency_unknown":c.edge});
                    }
                    let mut r = if let Some(id) = &c.uid {
                        json!({"uid":id})
                    } else {
                        json!({"stage_id":c.stage})
                    };
                    if c.edge.is_none() {
                        r["parent"] = json!(true)
                    }
                    if detail != "minimal" {
                        r["reason"] = json!(c.label)
                    }
                    r
                })
                .collect(),
        );
    }
    if detail != "minimal" {
        if t.priority != 0 {
            obj["priority"] = json!(t.priority)
        }
        if !t.due.is_empty() {
            obj["due"] = json!(t.due)
        }
        if !t.owner.is_empty() {
            obj["owner"] = json!(t.owner)
        }
        obj["stage"] = json!(row.node.name);
    }
    if detail == "full" {
        obj["done"] = json!(t.done);
        obj["owner"] = json!(t.owner);
        obj["priority"] = json!(t.priority);
        obj["waiting"] = json!(t.waiting);
        obj["note"] = json!(t.note);
        obj["due"] = json!(t.due);
    }
    if matches!(detail, "standard" | "full") {
        if !t.note.is_empty() {
            obj["note"] = json!(t.note)
        }
        if !row.node.note.is_empty() {
            obj["stage_note"] = json!(row.node.note)
        }
        obj["path"] = json!(row.path);
    } else if !q.is_empty()
        && !t.text.to_lowercase().contains(q)
        && t.note.to_lowercase().contains(q)
    {
        obj["match"] = json!("note");
        let lower = t.note.to_lowercase();
        if let Some((before, _)) = lower.split_once(q) {
            let start = before.chars().count().saturating_sub(30);
            obj["snippet"] = json!(t.note.chars().skip(start).take(100).collect::<String>());
        }
    }
    obj
}

fn within(v: &V, budget: usize) -> bool {
    serde_json::to_vec(v).unwrap().len() <= budget
}
fn page(
    mut result: V,
    rows: &[&Row],
    start: usize,
    limit: usize,
    budget: usize,
    signature: &str,
    render: impl Fn(&Row) -> V,
) -> Result<V, String> {
    if start > rows.len() {
        return Err("invalid_cursor".into());
    }
    let mut count = rows.len().saturating_sub(start).min(limit);
    let mut items: Vec<_> = rows
        .iter()
        .skip(start)
        .take(count)
        .map(|r| render(r))
        .collect();
    loop {
        let end = start + count;
        let more = end < rows.len();
        result["partial"] = json!(more);
        if more {
            result["cursor"] = json!(format!("{signature}.{end}"));
        }
        result["items"] = V::Array(items);
        if within(&result, budget) {
            return Ok(result);
        }
        if count <= 1 {
            return Err("budget_too_small: increase max_bytes or reduce detail".into());
        }
        let V::Array(previous) = result["items"].take() else {
            unreachable!()
        };
        items = previous;
        items.pop();
        count -= 1;
    }
}

pub fn run(p: &Project, name: &str, a: &V) -> Result<V, String> {
    let (reply, _) = read(p, name, a)?;
    Ok(reply)
}
pub fn read(p: &Project, name: &str, a: &V) -> Result<(V, usize), String> {
    let mut args = a.clone();
    let expected = args
        .as_object_mut()
        .ok_or("Invalid arguments")?
        .remove("if_revision");
    let mut value = select(p, name, &args)?;
    // Fixed-width placeholder keeps the byte budget exact. Keep cursor in the
    // digest because a cached page with a stale continuation is not reusable.
    let digest = hash(&serde_json::to_vec(&(name, &args, &value)).unwrap());
    value["rev"] = json!(&digest[..16]);
    if expected.as_ref() == Some(&value["rev"]) {
        let size = value.to_string().len();
        let reply = json!({"unchanged":true});
        let saved = size.saturating_sub(reply.to_string().len());
        return Ok((reply, saved));
    }
    Ok((value, 0))
}
fn select(p: &Project, name: &str, a: &V) -> Result<V, String> {
    let detail = a["detail"].as_str().unwrap_or("compact");
    let budget = a["max_bytes"].as_u64().unwrap_or(4096) as usize;
    let summary = a["view"] == "summary";
    let limit = a["limit"].as_u64().unwrap_or(if summary { 7 } else { 10 }) as usize;
    let query = a["query"].as_str().unwrap_or("").to_lowercase();
    let rev = hash(&serde_json::to_vec(p).unwrap());
    let mut options = a.clone();
    options.as_object_mut().unwrap().remove("cursor");
    options.as_object_mut().unwrap().remove("max_bytes");
    let signature = hash(&serde_json::to_vec(&(name, &rev, options)).unwrap());
    let signature = &signature[..24];
    let mut start = 0;
    if let Some(cursor) = a["cursor"].as_str() {
        let (key, pos) = cursor.split_once('.').ok_or("invalid_cursor")?;
        if key != signature {
            return Err("stale_cursor: restart the query".into());
        }
        start = pos.parse().map_err(|_| "invalid_cursor")?;
    }
    let ctx = &p.arc_context;
    let profile = a["profile"]
        .as_str()
        .map(|n| {
            ctx.profiles
                .iter()
                .find(|r| r.name == n)
                .ok_or("Unknown profile. Use next_actions view=context")
        })
        .transpose()?;
    let mut result = json!({"rev":"0000000000000000"});
    if a["view"] == "context" || a.get("sections").is_some() {
        if a["view"] == "context"
            && [
                "group", "status", "priority", "owner", "stage_id", "tags", "cursor", "limit",
            ]
            .iter()
            .any(|k| a.get(*k).is_some())
        {
            return Err("Use sections or profile for context".into());
        }
        let mut selected = Vec::new();
        if let Some(keys) = a["sections"].as_array() {
            for key in keys {
                let i = ctx
                    .sections
                    .iter()
                    .position(|s| s.title == *key)
                    .ok_or("Unknown section")?;
                if !selected.contains(&i) {
                    selected.push(i)
                }
            }
        } else if let Some(pr) = profile {
            selected = pr.sections.clone();
        } else if detail == "full" {
            selected.extend(0..ctx.sections.len())
        } else {
            result["sections"] = json!(ctx.sections.iter().map(|s| &s.title).collect::<Vec<_>>());
            result["profiles"] = json!(ctx.profiles.iter().map(|r| &r.name).collect::<Vec<_>>());
        }
        result["context"] = json!({});
        for i in selected {
            let section = ctx.sections.get(i).ok_or("Missing profile section")?;
            result["context"][&section.title] = json!(section.text);
        }
        if a["view"] == "context" {
            return if within(&result, budget) {
                Ok(result)
            } else {
                Err("budget_too_small: request fewer sections or increase max_bytes".into())
            };
        }
    }
    let role_tags = profile.map(|pr| labels(&pr.tags)).unwrap_or_default();
    let tags: Vec<_> = a["tags"]
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|t| labels(t.as_str().unwrap()))
        .collect();
    if a.get("tags").is_some() && tags.is_empty() {
        return Err("Empty tag".into());
    }
    let causes = plan::causes(p);
    let all: Vec<_> = plan::index(p)
        .into_iter()
        .map(|(i, path, task)| Row {
            node: &p.nodes[i],
            path,
            task,
            group: plan::action_group(task, causes.contains_key(&task.uid)),
        })
        .collect();

    if let Some(problem) = plan::problem(p) {
        result["warning"] = json!(problem);
        result["incomplete_graph"] = json!(true);
    }
    if name == "get_task" {
        let uid = a["uid"].as_str().unwrap();
        let depth = a["depth"].as_u64().unwrap_or(1);
        let mut queue = VecDeque::from([(uid.to_owned(), 0)]);
        let mut seen = HashSet::new();
        let mut tasks = vec![];
        let mut partial = false;
        while let Some((id, d)) = queue.pop_front() {
            if !seen.insert(id.clone()) {
                continue;
            }
            let row = all
                .iter()
                .find(|r| r.task.uid == id)
                .ok_or("Task not found")?;
            if tasks.len() >= 24 {
                partial = true;
                break;
            }
            if let Some(deps) = causes.get(&id) {
                for dep in deps {
                    if dep.unknown {
                        partial = true;
                        continue;
                    }
                    if dep.uid.as_ref().is_some_and(|id| seen.contains(id)) {
                        continue;
                    }
                    if d >= depth {
                        partial = true;
                        continue;
                    }
                    if queue.len() >= 24 {
                        partial = true;
                        break;
                    }
                    if let Some(src) = &dep.uid {
                        queue.push_back((src.clone(), d + 1))
                    } else {
                        for t in all.iter().filter(|t| {
                            Some(t.node.id) == dep.stage
                                && !t.task.done
                                && t.task.children.is_empty()
                        }) {
                            if queue.len() >= 24 {
                                partial = true;
                                break;
                            }
                            queue.push_back((t.task.uid.clone(), d + 1));
                        }
                    }
                }
            }
            tasks.push(render(row, &causes, detail, ""));
        }
        result["focus"] = json!(uid);
        // Keep labels for dependencies beyond the returned frontier only.
        loop {
            let included: HashSet<_> = tasks.iter().filter_map(|t| t["uid"].as_str()).collect();
            if detail == "full" {
                result["links"] = V::Array(
                    p.edges
                        .iter()
                        .filter(|e| {
                            (0..2).any(|k| {
                                plan::endpoint(p, e, k).is_some_and(|(node, u)| {
                                    all.iter().any(|r| {
                                        included.contains(r.task.uid.as_str())
                                            && node.id == r.node.id
                                            && u.is_none_or(|x| plan::contains(x, &r.task.uid))
                                    })
                                })
                            })
                        })
                        .cloned()
                        .collect(),
                );
            }
            result["partial"] = json!(partial);
            result["tasks"] = json!(tasks);
            for item in result["tasks"].as_array_mut().unwrap() {
                if let Some(deps) = item.get_mut("requires").and_then(V::as_array_mut) {
                    for dep in deps {
                        if dep["uid"].as_str().is_some_and(|id| included.contains(id)) {
                            dep.as_object_mut().unwrap().remove("reason");
                        }
                    }
                }
            }
            if within(&result, budget) {
                return Ok(result);
            }
            if tasks.len() <= 1 {
                return Err("budget_too_small: increase max_bytes or reduce detail".into());
            }
            tasks.pop();
            partial = true;
        }
    }
    let mut rows: Vec<_> = all
        .iter()
        .filter(|r| {
            let t = r.task;
            if name == "next_actions" && (t.done || (!t.children.is_empty() && plan::state(t) < 2))
            {
                return false;
            }
            if name == "find_task" && t.done && a["status"].is_null() {
                return false;
            }
            if profile.is_some() || !tags.is_empty() {
                let task_tags = labels(&t.arc_tags);
                if let Some(pr) = profile {
                    if (!pr.stages.is_empty() || !role_tags.is_empty())
                        && !pr.stages.contains(&r.node.id)
                        && !role_tags.iter().any(|tag| task_tags.contains(tag))
                    {
                        return false;
                    }
                }
                if !tags.is_empty() && !tags.iter().any(|tag| task_tags.contains(tag)) {
                    return false;
                }
            }
            a["stage_id"].as_u64().is_none_or(|id| id == r.node.id)
                && a["group"].as_str().is_none_or(|g| g == GROUPS[r.group])
                && matches_filter(a, "priority", json!(t.priority))
                && matches_filter(a, "status", json!(plan::STATES[plan::state(t)]))
                && matches_filter(a, "owner", json!(t.owner))
                && (query.is_empty()
                    || [&t.text, &t.note, &t.waiting]
                        .iter()
                        .any(|s| s.to_lowercase().contains(&query)))
        })
        .collect();
    if name == "next_actions" {
        rows.sort_by_key(|r| {
            (
                r.group,
                std::cmp::Reverse(r.task.priority),
                r.task.due.is_empty(),
                &r.task.due,
            )
        });
    }
    result["total"] = json!(rows.len());
    if summary {
        let [done, total, _] = progress(p);
        result["progress"] = json!({"done":done,"total":total});
        if let Some(goal) = p.extra.get("goal").and_then(V::as_str) {
            result["goal"] = json!(goal)
        }
        let mut groups = [vec![], vec![], vec![], vec![]];
        for r in rows.drain(..) {
            groups[r.group].push(r)
        }
        for (i, group) in groups.iter().enumerate() {
            result["groups"][GROUPS[i]] = json!(group.len())
        }
        for i in 0..groups.iter().map(Vec::len).max().unwrap_or(0) {
            for g in [1, 0, 3, 2] {
                if let Some(row) = groups[g].get(i) {
                    rows.push(*row)
                }
            }
        }
    }
    if name == "open_map" {
        result["map"] = json!(p.name);
        result["nodes"] = V::Array(
            p.nodes
                .iter()
                .filter(|n| a["stage_id"].as_u64().is_none_or(|id| id == n.id))
                .map(|n| {
                    let mut v = json!({"id":n.id,"name":n.name});
                    if detail == "full" || detail == "standard" {
                        v["note"] = json!(n.note);
                        v["priority"] = json!(n.priority);
                        v["due"] = json!(n.due)
                    }
                    v
                })
                .collect(),
        );
        if detail == "full" {
            result["edges"] = json!(p.edges)
        }
    }
    page(result, &rows, start, limit, budget, signature, |row| {
        render(row, &causes, detail, &query)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn demo() -> Project {
        parse(include_bytes!("../demo/Night-Radio.json"))
            .unwrap()
            .remove(0)
    }
    fn ask(p: &Project, name: &str, a: V) -> V {
        assert_eq!(validate(name, &a), Ok(true));
        run(p, name, &a).unwrap()
    }
    #[test]
    fn scoped_read_preserves_external_blockers() {
        let mut p = demo();
        p.nodes[2].tasks[1].arc_tags = " #SHIP, ship; video ".into();
        p.arc_context.profiles = vec![Profile {
            name: "editor".into(),
            tags: "Ship".into(),
            ..Default::default()
        }];
        let v = ask(
            &p,
            "next_actions",
            json!({"map":p.name,"profile":"editor","view":"summary"}),
        );
        assert_eq!(v["total"], 1);
        assert_eq!(v["groups"]["blocked"], 1);
        assert_eq!(v["items"][0]["requires"][0]["uid"], "d");
        assert_eq!(v["progress"]["total"], 6);
        let f = ask(
            &p,
            "find_task",
            json!({"map":p.name,"tags":["#ship"],"detail":"standard"}),
        );
        assert_eq!(f["items"][0]["tags"], json!(["ship", "video"]));
        p.arc_context.profiles[0].stages = vec![1];
        assert_eq!(
            ask(&p, "find_task", json!({"map":p.name,"profile":"editor"}))["total"],
            2
        );
        assert_eq!(
            ask(
                &p,
                "find_task",
                json!({"map":p.name,"profile":"editor","tags":["unmatched"]})
            )["total"],
            0
        );
        assert!(run(
            &p,
            "next_actions",
            &json!({"map":p.name,"profile":"missing"})
        )
        .is_err());
    }
    #[test]
    fn context_is_selective() {
        let mut p = demo();
        p.arc_context.sections = vec![
            Section {
                title: "Art".into(),
                text: "x".repeat(900),
                ..Default::default()
            },
            Section {
                title: "Story".into(),
                text: "A".into(),
                ..Default::default()
            },
        ];
        p.arc_context.profiles = vec![Profile {
            name: "writer".into(),
            sections: vec![1],
            ..Default::default()
        }];
        let mut a = json!({"map":p.name,"view":"context","profile":"writer"});
        let v = ask(&p, "next_actions", a.clone());
        assert_eq!(v["context"], json!({"Story":"A"}));
        assert!(v.get("items").is_none());
        a["if_revision"] = v["rev"].clone();
        p.arc_context.remove_section(0);
        assert_eq!(
            ask(&p, "next_actions", a.clone()),
            json!({"unchanged":true})
        );
        p.arc_context.sections[0].text = "B".into();
        assert_eq!(ask(&p, "next_actions", a)["context"]["Story"], "B");
        let q = json!({"map":p.name,"sections":["Story"],"view":"summary","max_bytes":512});
        assert_eq!(ask(&p, "next_actions", q.clone())["context"]["Story"], "B");
        p.arc_context.sections[0].text = "я".repeat(600);
        assert!(run(&p, "next_actions", &q).is_err());
        assert!(run(
            &p,
            "next_actions",
            &json!({"map":p.name,"sections":["other"]})
        )
        .is_err());
    }
    #[test]
    fn conditional_reads() {
        let mut p = demo();
        let mut a = json!({"map":p.name,"view":"summary"});
        let first = ask(&p, "next_actions", a.clone());
        a["if_revision"] = first["rev"].clone();
        assert_eq!(
            ask(&p, "next_actions", a.clone()),
            json!({"unchanged":true})
        );
        a["limit"] = json!(1);
        assert_ne!(ask(&p, "next_actions", a.clone())["rev"], first["rev"]);
        a.as_object_mut().unwrap().remove("limit");
        p.nodes[0].name.push_str(" edited");
        let mut plain = a.clone();
        plain.as_object_mut().unwrap().remove("if_revision");
        let changed = ask(&p, "next_actions", plain);
        assert_ne!(changed["rev"], first["rev"]);
        assert_eq!(ask(&p, "next_actions", a), changed);
        assert!(validate("next_actions", &json!({"map":"a","if_revision":false})).is_err());
    }
    #[test]
    fn old_calls_and_strict_options() {
        assert_eq!(validate("next_actions", &json!({"map":"a"})), Ok(false));
        assert_eq!(
            validate("find_task", &json!({"map":"a","query":"x"})),
            Ok(false)
        );
        for opt in [
            json!({"limit":0}),
            json!({"limit":51}),
            json!({"cursor":1}),
            json!({"group":"x"}),
            json!({"owner":[]}),
            json!({"priority":[4]}),
            json!({"max_bytes":511}),
            json!({"status":["open"]}),
            json!({"detail":"short"}),
            json!({"unknown":true}),
        ] {
            let mut a = opt;
            a["map"] = json!("a");
            assert!(validate("next_actions", &a).is_err());
        }
    }
    #[test]
    fn brief_and_lookup() {
        let p = demo();
        let summary = ask(&p, "next_actions", json!({"map":p.name,"view":"summary"}));
        assert_eq!(
            summary["groups"],
            json!({"ready":2,"decision":0,"active":1,"blocked":2})
        );
        assert_eq!(summary["progress"], json!({"done":1,"total":6}));
        let context = ask(&p, "get_task", json!({"map":p.name,"uid":"f","depth":2}));
        assert_eq!(context["tasks"][1]["waiting"], "Studio confirmation");
        assert_eq!(context["tasks"][0]["requires"][0]["uid"], "d");
        assert_eq!(context["partial"], false);
        let scoped = ask(
            &p,
            "find_task",
            json!({"map":p.name,"stage_id":3,"status":["planned"],"priority":[0]}),
        );
        assert_eq!(scoped["total"], 2);
        assert_eq!(scoped["items"][1]["group"], "blocked");
        let done = ask(&p, "find_task", json!({"map":p.name,"status":["done"]}));
        assert_eq!(done["total"], 1);
    }
    #[test]
    fn pages_and_staleness() {
        let mut p = demo();
        let mut a = json!({"map":p.name,"limit":1,"max_bytes":512});
        let first = ask(&p, "next_actions", a.clone());
        assert!(within(&first, 512));
        a["cursor"] = first["cursor"].clone();
        let second = ask(&p, "next_actions", a.clone());
        assert_ne!(first["items"][0]["uid"], second["items"][0]["uid"]);
        a["stage_id"] = json!(3);
        assert!(run(&p, "next_actions", &a).is_err());
        a.as_object_mut().unwrap().remove("stage_id");
        p.nodes[0].tasks[0].text = "🌎".repeat(900);
        assert!(run(&p, "next_actions", &a).is_err());
        assert!(run(
            &p,
            "get_task",
            &json!({"map":p.name,"uid":"a","max_bytes":512})
        )
        .is_err());
    }
    #[test]
    fn broken_dependency_and_cycle() {
        let mut p = demo();
        p.edges[1][2]["from_task"] = json!("missing");
        let r = ask(&p, "get_task", json!({"map":p.name,"uid":"f","depth":2}));
        assert!(r["warning"].is_string());
        assert_eq!(r["tasks"][0]["group"], "blocked");
        assert_eq!(r["tasks"][0]["requires"][0]["dependency_unknown"], 1);
        p.edges[1][2]["from_task"] = json!("d");
        p.edges
            .push(json!([3,2,{"hard":true,"from_task":"f","to_task":"d"}]));
        let r = ask(&p, "get_task", json!({"map":p.name,"uid":"f","depth":3}));
        assert_eq!(r["tasks"].as_array().unwrap().len(), 2);
        assert!(r["warning"].is_string());
    }
}
