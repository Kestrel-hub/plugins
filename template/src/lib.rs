use kestrel_plugin::{Request, Response};

const MANIFEST: &str = include_str!("../manifest.json");

pub fn handle(req: &Request) -> Response {
    if req.event != "command" {
        return Response::empty();
    }
    match req.text.trim() {
        "" | "help" => Response::reply("Try !app @name@ ping"),
        "ping" => Response::reply("Pong!"),
        _ => Response::reply("Unknown option. Try help."),
    }
}

kestrel_plugin::export!(MANIFEST, crate::handle);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_only() {
        let mut req = Request {
            event: "command".into(),
            text: "ping".into(),
            ..Request::default()
        };
        assert_eq!(handle(&req), Response::reply("Pong!"));
        req.text = "@everyone".into();
        assert_eq!(handle(&req), Response::reply("Unknown option. Try help."));
        req.event = "message".into();
        assert_eq!(handle(&req), Response::empty());
    }

    #[test]
    fn package_matches_manifest() {
        let m: kestrel_plugin::serde_json::Value =
            kestrel_plugin::serde_json::from_str(MANIFEST).unwrap();
        assert_eq!(m["name"], env!("CARGO_PKG_NAME"));
        assert_eq!(m["version"], env!("CARGO_PKG_VERSION"));
    }
}
