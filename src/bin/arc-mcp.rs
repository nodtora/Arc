#![allow(dead_code)]
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use eframe::egui::{pos2, Pos2};
use serde_json::{json, Value as V};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{self, BufRead, Write},
    path::Path,
};
#[path = "../model.rs"]
mod model;
use model::*;
#[path = "../plan.rs"]
mod plan;
const TOOLS: [(&str, &str, &[&str]); 5] = [
    ("list_maps", "Карты в Arc", &[]),
    ("open_map", "Этапы, задачи и связи карты", &["map"]),
    ("find_task", "Поиск по тексту и заметкам", &["map", "query"]),
    (
        "get_task",
        "Подробности задачи и зависимости",
        &["map", "uid"],
    ),
    ("next_actions", "Решения и очередность работы", &["map"]),
];
fn schema() -> V {
    V::Array(TOOLS.iter().map(|(name,desc,keys)|{
let mut props=json!({});for k in *keys{props[*k]=json!({"type":"string","minLength":1})}
json!({"name":name,"description":desc,"annotations":{"readOnlyHint":true},"inputSchema":{"type":"object","properties":props,"required":keys,"additionalProperties":false}})}).collect())
}
fn call(path: &Path, name: &str, a: V) -> Result<V, String> {
    let keys = TOOLS.iter().find(|t| t.0 == name).ok_or("Unknown tool")?.2;
    if a.as_object().map(|v| v.len()) != Some(keys.len())
        || keys.iter().any(|k| a[*k].as_str().unwrap_or("").is_empty())
    {
        return Err("Invalid arguments".into());
    }
    let maps = parse(&fs::read(path).map_err(|e| e.to_string())?)?;
    if name == "list_maps" {
        return Ok(json!(maps
            .iter()
            .map(|p| json!({"map":p.name,"progress":progress(p)}))
            .collect::<Vec<_>>()));
    }
    let mut iter = maps.iter().filter(|p| a["map"] == p.name);
    let p = iter.next().ok_or("Карта не найдена")?;
    if iter.next().is_some() {
        return Err("Имя карты неоднозначно".into());
    }
    if name == "next_actions" {
        return Ok(json!(plan::next(p).into_iter().map(|(i,_,t,g,r)|json!({"stage":p.nodes[i].name,"uid":t.uid,"text":t.text,"group":(["decision","ready","active","blocked"][g]),"reason":r})).collect::<Vec<_>>()));
    }
    let waits = plan::blockers(p);
    let mut tasks = vec![];
    let q = a["query"].as_str().unwrap_or("").to_lowercase();
    for (i, indices, t) in plan::index(p) {
        if name == "get_task" && a["uid"] != t.uid {
            continue;
        }
        if name == "find_task"
            && ![&t.text, &t.note, &t.waiting]
                .iter()
                .any(|s| s.to_lowercase().contains(&q))
        {
            continue;
        }
        let n = &p.nodes[i];
        let mut obj = json!({"stage":n.name,"stage_id":n.id,"path":indices,"uid":t.uid,"text":t.text,"status":plan::STATES[plan::state(t)],"waiting":t.waiting,"note":t.note,"priority":t.priority,"owner":t.owner,"due":t.due,"blocked_by":waits.get(&t.uid)});
        if name == "get_task" {
            obj["stage_note"] = json!(n.note);
            obj["links"] = json!(p
                .edges
                .iter()
                .filter(|e| (0..2).any(|k| plan::endpoint(p, e, k)
                    .is_some_and(|(node, u)| node.id == n.id
                        && u.map_or(true, |x| plan::contains(x, &t.uid)))))
                .collect::<Vec<_>>());
            return Ok(obj);
        }
        tasks.push(obj)
    }
    match name {
        "get_task" => Err("Задача не найдена".into()),
        "open_map" => Ok(
            json!({"map":p.name,"nodes":p.nodes.iter().map(|n|json!({"id":n.id,"name":n.name,"note":n.note,"due":n.due,"priority":n.priority})).collect::<Vec<_>>(),"tasks":tasks,"edges":p.edges}),
        ),
        _ => Ok(json!(tasks)),
    }
}
fn main() {
    let Some(file) = std::env::args_os().nth(1) else {
        return;
    };
    let path = Path::new(&file);
    for line in io::stdin().lock().lines().map_while(Result::ok) {
        let Ok(req) = serde_json::from_str::<V>(&line) else {
            continue;
        };
        let Some(id) = req.get("id") else { continue };
        let a = &req["params"];
        let mut resp = json!({"jsonrpc":"2.0","id":id});
        resp["result"] = match req["method"].as_str().unwrap_or("") {
            "initialize" => {
                let v = match a["protocolVersion"].as_str() {
                    Some(v @ ("2025-11-25" | "2025-06-18" | "2025-03-26" | "2024-11-05")) => v,
                    _ => "2025-11-25",
                };
                json!({"protocolVersion":v,"serverInfo":{"name":"arc","version":env!("CARGO_PKG_VERSION")},"capabilities":{"tools":{}}})
            }
            "ping" => json!({}),
            "tools/list" => json!({"tools":schema()}),
            "tools/call" => {
                let r = call(
                    path,
                    a["name"].as_str().unwrap_or(""),
                    a.get("arguments").cloned().unwrap_or(json!({})),
                );
                json!({"isError":r.is_err(),"content":[{"type":"text","text":r.map(|v|v.to_string()).unwrap_or_else(|e|e)}]})
            }
            _ => {
                resp["error"] = json!({"code":-32601,"message":"Method not found"});
                V::Null
            }
        };
        if resp.get("error").is_some() {
            resp.as_object_mut().unwrap().remove("result");
        }
        let mut out = io::stdout().lock();
        if writeln!(out, "{resp}").and_then(|_| out.flush()).is_err() {
            break;
        }
    }
}

fn english() -> bool {
    false
}
fn tr(ru: &'static str, _: &str) -> &'static str {
    ru
}
