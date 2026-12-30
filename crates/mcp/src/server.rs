use crate::tools::{list_tools, run_tool, Answer};
use serde_json::{json, Value};
use std::io::{BufRead, Read, Result, Write};
use std::path::PathBuf;

const NEWEST: &str = "2026-07-28";
const WITH_HELLO: [&str; 4] = ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];
const VERSION_KEY: &str = "io.modelcontextprotocol/protocolVersion";
const ABILITIES_KEY: &str = "io.modelcontextprotocol/clientCapabilities";
const MOST_LINE_BYTES: u64 = 64 * 1024;
const NOT_JSON: i32 = -32700;
const NOT_A_REQUEST: i32 = -32600;
const NO_METHOD: i32 = -32601;
const WRONG_PARAMS: i32 = -32602;
const WRONG_VERSION: i32 = -32022;
const LIST_MILLIS: u32 = 3_600_000;
const ABOUT: &str = "Strevo is the user's own planner on this computer. The get tools read it. The propose tools only leave a suggestion that the user accepts or turns down in Strevo. Nothing here can log a meal, tick a task, open a reward or unlock weights.";

pub struct Server {
    data: PathBuf,
}

struct Refusal {
    code: i32,
    message: String,
    data: Option<Value>,
}

impl Server {
    pub fn new(data: PathBuf) -> Server {
        Server { data }
    }

    pub fn serve(&mut self, mut r: impl BufRead, mut w: impl Write) -> Result<()> {
        loop {
            let mut b = Vec::new();
            let n = (&mut r)
                .take(MOST_LINE_BYTES + 1)
                .read_until(b'\n', &mut b)?;
            if n == 0 {
                return Ok(());
            }
            let is_long = n as u64 > MOST_LINE_BYTES;
            if is_long && b.last() != Some(&b'\n') {
                skip_line(&mut r)?;
            }
            let a = if is_long {
                Some(refusal(
                    Value::Null,
                    refuse(NOT_A_REQUEST, "That message is too long."),
                ))
            } else {
                self.answer(b.trim_ascii())
            };
            if let Some(a) = a {
                writeln!(w, "{a}")?;
                w.flush()?;
            }
        }
    }

    pub fn answer(&self, b: &[u8]) -> Option<Value> {
        if b.is_empty() {
            return None;
        }
        let Ok(v) = serde_json::from_slice::<Value>(b) else {
            return Some(refusal(Value::Null, refuse(NOT_JSON, "That is not JSON.")));
        };
        let id = match v.get("id") {
            Some(x) if x.is_string() || x.is_number() => Some(x.clone()),
            Some(_) => {
                let e = refuse(NOT_A_REQUEST, "The id must be text or a number.");
                return Some(refusal(Value::Null, e));
            }
            None => None,
        };
        let m = v.get("method").and_then(Value::as_str);
        let (Some(m), Some("2.0")) = (m, v.get("jsonrpc").and_then(Value::as_str)) else {
            let e = refuse(NOT_A_REQUEST, "That is not a request.");
            return Some(refusal(id.unwrap_or(Value::Null), e));
        };
        let id = id?;
        let p = v.get("params").unwrap_or(&Value::Null);
        Some(match self.reply(m, p) {
            Ok(r) => json!({ "jsonrpc": "2.0", "id": id, "result": r }),
            Err(e) => refusal(id, e),
        })
    }

    fn reply(&self, m: &str, p: &Value) -> std::result::Result<Value, Refusal> {
        check_version(m, p)?;
        match m {
            "initialize" => Ok(greet(p)),
            "server/discover" => Ok(json!({
                "resultType": "complete",
                "supportedVersions": versions(),
                "capabilities": { "tools": {} },
                "_meta": { "io.modelcontextprotocol/serverInfo": who() },
                "instructions": ABOUT,
                "ttlMs": LIST_MILLIS,
                "cacheScope": "private",
            })),
            "ping" => Ok(json!({ "resultType": "complete" })),
            "tools/list" => Ok(json!({
                "resultType": "complete",
                "tools": list_tools(),
                "ttlMs": LIST_MILLIS,
                "cacheScope": "private",
            })),
            "tools/call" => self.call(p),
            _ => Err(refuse(NO_METHOD, "Strevo does not know that method.")),
        }
    }

    fn call(&self, p: &Value) -> std::result::Result<Value, Refusal> {
        let Some(n) = p.get("name").and_then(Value::as_str) else {
            return Err(refuse(WRONG_PARAMS, "Name a tool."));
        };
        let a = match p.get("arguments") {
            None | Some(Value::Null) => json!({}),
            Some(x) => x.clone(),
        };
        let (text, is_error) = match run_tool(&self.data, n, a) {
            Answer::Text(s) => (s, false),
            Answer::Refused(s) => (s, true),
            Answer::Unknown => return Err(refuse(WRONG_PARAMS, "Unknown tool.")),
        };
        Ok(json!({
            "resultType": "complete",
            "content": [{ "type": "text", "text": text }],
            "isError": is_error,
        }))
    }
}

fn check_version(m: &str, p: &Value) -> std::result::Result<(), Refusal> {
    let meta = &p["_meta"];
    let Some(v) = meta.get(VERSION_KEY) else {
        if m == "server/discover" {
            return Err(refuse(WRONG_PARAMS, "The protocol version is missing."));
        }
        return Ok(());
    };
    if v.as_str() != Some(NEWEST) {
        return Err(Refusal {
            code: WRONG_VERSION,
            message: "Unsupported protocol version".into(),
            data: Some(json!({ "supported": versions(), "requested": v })),
        });
    }
    match meta.get(ABILITIES_KEY) {
        Some(x) if x.is_object() => Ok(()),
        _ => Err(refuse(WRONG_PARAMS, "The client capabilities are missing.")),
    }
}

fn versions() -> Vec<&'static str> {
    let mut l = vec![NEWEST];
    l.extend(WITH_HELLO);
    l
}

fn greet(p: &Value) -> Value {
    let asked = p.get("protocolVersion").and_then(Value::as_str);
    let mut v = WITH_HELLO[0];
    for x in WITH_HELLO {
        if asked == Some(x) {
            v = x;
        }
    }
    json!({
        "protocolVersion": v,
        "capabilities": { "tools": {} },
        "serverInfo": who(),
        "instructions": ABOUT,
    })
}

fn who() -> Value {
    json!({ "name": "strevo", "title": "Strevo", "version": env!("CARGO_PKG_VERSION") })
}

fn refuse(code: i32, message: &str) -> Refusal {
    Refusal {
        code,
        message: message.into(),
        data: None,
    }
}

fn refusal(id: Value, e: Refusal) -> Value {
    let mut x = json!({ "code": e.code, "message": e.message });
    if let Some(d) = e.data {
        x["data"] = d;
    }
    json!({ "jsonrpc": "2.0", "id": id, "error": x })
}

fn skip_line(r: &mut impl BufRead) -> Result<()> {
    loop {
        let b = r.fill_buf()?;
        if b.is_empty() {
            return Ok(());
        }
        let (n, is_end) = match b.iter().position(is_newline) {
            Some(k) => (k + 1, true),
            None => (b.len(), false),
        };
        r.consume(n);
        if is_end {
            return Ok(());
        }
    }
}

fn is_newline(b: &u8) -> bool {
    *b == b'\n'
}

#[cfg(test)]
mod tests;
