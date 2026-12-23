//! Reference ABI v2 plugin: per-server named counters backed by Kestrel's scoped KV store.
use kestrel_plugin::{Request, Response, kv_delete, kv_get_str, kv_set_str, serde_json};
use std::collections::BTreeMap;

const MANIFEST: &str = r#"{
  "abi": 2,
  "name": "tally",
  "version": "0.1.0",
  "description": "Keep per-server named counters using Kestrel's scoped KV storage.",
  "triggers": {
    "command": true,
    "message": false,
    "poll_minutes": 0
  },
  "capabilities": {
    "kv": true,
    "http": []
  },
  "config": [
    {
      "key": "label",
      "label": "Board title",
      "kind": "text",
      "required": false,
      "default": "Server tallies",
      "hint": "Heading shown when listing counters."
    },
    {
      "key": "max_counters",
      "label": "Maximum counters",
      "kind": "number",
      "required": false,
      "default": 20,
      "hint": "Maximum distinct counter names (1 to 50)."
    }
  ]
}"#;

const STORE_KEY: &str = "counters";

fn valid_counter(name: &str) -> bool {
    (1..=24).contains(&name.len())
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

fn load_counters() -> BTreeMap<String, u64> {
    kv_get_str(STORE_KEY)
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default()
}

fn save_counters(map: &BTreeMap<String, u64>) -> Result<(), i32> {
    if map.is_empty() {
        kv_delete(STORE_KEY)
    } else {
        let encoded = serde_json::to_string(map).map_err(|_| -2)?;
        kv_set_str(STORE_KEY, &encoded)
    }
}

pub fn handle(req: &Request) -> Response {
    let trimmed = req.text.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("help") {
        return Response::reply(
            "Use `!app tally add <name>`, `sub <name>`, `get <name>`, `reset <name>`, or `list`.",
        );
    }

    let label = req
        .config_str("label")
        .filter(|s| !s.trim().is_empty())
        .unwrap_or("Server tallies");
    let max_counters = req.config_u64("max_counters").unwrap_or(20).clamp(1, 50) as usize;

    let mut parts = trimmed.split_whitespace();
    let action = parts.next().unwrap_or("");
    let name = parts.next().unwrap_or("").to_ascii_lowercase();

    match action {
        "list" => {
            let map = load_counters();
            if map.is_empty() {
                return Response::reply(format!("{label}: no counters yet."));
            }
            let lines: Vec<String> = map.iter().map(|(k, v)| format!("• `{k}`: {v}")).collect();
            Response::reply(format!("**{label}**\n{}", lines.join("\n")))
        }
        "get" => {
            if !valid_counter(&name) {
                return Response::reply("Counter names use 1–24 letters, digits, `-`, or `_`.");
            }
            let map = load_counters();
            let count = map.get(&name).copied().unwrap_or(0);
            Response::reply(format!("`{name}`: {count}"))
        }
        "add" | "inc" => {
            if !valid_counter(&name) {
                return Response::reply("Counter names use 1–24 letters, digits, `-`, or `_`.");
            }
            let mut map = load_counters();
            if !map.contains_key(&name) && map.len() >= max_counters {
                return Response::reply(format!("Limit of {max_counters} counters reached."));
            }
            let next = map.get(&name).copied().unwrap_or(0).saturating_add(1);
            map.insert(name.clone(), next);
            match save_counters(&map) {
                Ok(()) => Response::reply(format!("`{name}` is now {next}.")),
                Err(_) => Response::reply("Could not save counter (storage unavailable or full)."),
            }
        }
        "sub" | "dec" => {
            if !valid_counter(&name) {
                return Response::reply("Counter names use 1–24 letters, digits, `-`, or `_`.");
            }
            let mut map = load_counters();
            let next = map.get(&name).copied().unwrap_or(0).saturating_sub(1);
            if next == 0 {
                map.remove(&name);
            } else {
                map.insert(name.clone(), next);
            }
            match save_counters(&map) {
                Ok(()) => Response::reply(format!("`{name}` is now {next}.")),
                Err(_) => Response::reply("Could not update counter."),
            }
        }
        "reset" | "del" => {
            if !valid_counter(&name) {
                return Response::reply("Counter names use 1–24 letters, digits, `-`, or `_`.");
            }
            let mut map = load_counters();
            if map.remove(&name).is_none() {
                return Response::reply(format!("`{name}` was already at 0."));
            }
            match save_counters(&map) {
                Ok(()) => Response::reply(format!("Reset `{name}`.")),
                Err(_) => Response::reply("Could not reset counter."),
            }
        }
        _ => Response::reply(
            "Unknown action. Use `add <name>`, `sub <name>`, `get <name>`, `reset <name>`, or `list`.",
        ),
    }
}

kestrel_plugin::export!(MANIFEST, crate::handle);

#[cfg(test)]
mod tests {
    use super::*;
    use kestrel_plugin::reset_test_kv;

    fn req(text: &str) -> Request {
        Request {
            event: "command".into(),
            guild: "1".into(),
            channel: "2".into(),
            author: "3".into(),
            text: text.into(),
            ..Request::default()
        }
    }

    #[test]
    fn counter_lifecycle() {
        reset_test_kv();
        assert!(handle(&req("help")).reply.unwrap().contains("tally add"));
        assert_eq!(
            handle(&req("add coffee")).reply.as_deref(),
            Some("`coffee` is now 1.")
        );
        assert_eq!(
            handle(&req("add coffee")).reply.as_deref(),
            Some("`coffee` is now 2.")
        );
        assert_eq!(
            handle(&req("get coffee")).reply.as_deref(),
            Some("`coffee`: 2")
        );
        assert_eq!(
            handle(&req("sub coffee")).reply.as_deref(),
            Some("`coffee` is now 1.")
        );
        assert!(handle(&req("list")).reply.unwrap().contains("`coffee`: 1"));
        assert_eq!(
            handle(&req("reset coffee")).reply.as_deref(),
            Some("Reset `coffee`.")
        );
        assert!(
            handle(&req("list"))
                .reply
                .unwrap()
                .contains("no counters yet")
        );
    }

    #[test]
    fn rejects_invalid_names_and_enforces_limit() {
        reset_test_kv();
        assert!(handle(&req("add ../bad")).reply.unwrap().contains("1–24"));
        let mut r = req("add one");
        r.config.insert("max_counters".into(), serde_json::json!(1));
        assert_eq!(handle(&r).reply.as_deref(), Some("`one` is now 1."));
        r.text = "add two".into();
        assert!(handle(&r).reply.unwrap().contains("Limit of 1"));
    }
}
