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
#[path = "../query.rs"]
mod query;
use query::schema;
#[path = "../metrics.rs"]
mod metrics;
fn call(path: &Path, name: &str, a: V, saved: &mut usize) -> Result<V, String> {
    let selective = query::validate(name, &a)?;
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
    if selective {
        let (reply, n) = query::read(p, name, &a)?;
        *saved = n;
        return Ok(reply);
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
    let mut meter = metrics::Meter::new(path);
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
                let mut saved = 0;
                let r = call(
                    path,
                    a["name"].as_str().unwrap_or(""),
                    a.get("arguments").cloned().unwrap_or(json!({})),
                    &mut saved,
                );
                let error = r.is_err();
                let text = r.map(|v| v.to_string()).unwrap_or_else(|e| e);
                meter.record(text.len(), saved, error);
                json!({"isError":error,"content":[{"type":"text","text":text}]})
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
