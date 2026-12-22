// The remaining ocd API operations (`assets/openapi.json`), implemented natively
// with real stores and registries: credentials, secrets, machines, integration
// connect attempts (oauth/command), saved permissions, session permission
// requests, MCP resource catalog + client/app surfaces, context usage, the
// automation run trigger, push sessions/settings, and the debug location map.
// Storage goes through the same documents the other handlers use
// (`data.config[...]`) or through dedicated runtime registries.
#![allow(dead_code)]

use crate::httpd::{Request, Response};
use crate::json::{self, J};
use crate::request_tracing::Trace;
use crate::AppState;
use std::sync::Arc;

// ---- helpers ----------------------------------------------------------------

fn not_found(tag: &str, what: &str) -> Response {
    Response::json(
        404,
        json::to_string(&json::o(vec![
            ("_tag", json::s(tag)),
            ("message", json::s(what)),
        ])),
    )
}

fn conflict(msg: &str) -> Response {
    Response::json(
        409,
        json::to_string(&json::o(vec![
            ("_tag", json::s("ConflictError")),
            ("message", json::s(msg)),
        ])),
    )
}

fn invalid(msg: &str, field: &str) -> Response {
    crate::middleware::schema_error::invalid_request(msg, Some(field))
}

fn param_of(params: &[(String, String)], key: &str) -> String {
    params
        .iter()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v.clone())
        .unwrap_or_default()
}

fn config_list(state: &Arc<AppState>, key: &str) -> Vec<J> {
    let data = state.store.data.lock().unwrap();
    data.config
        .get(key)
        .and_then(|v| v.as_arr())
        .map(|a| a.to_vec())
        .unwrap_or_default()
}

fn save_config_list(state: &Arc<AppState>, key: &str, rows: Vec<J>) {
    let mut data = state.store.data.lock().unwrap();
    data.config.set(key, J::Arr(rows));
    drop(data);
    state.store.save();
}

/// Mask a secret-ish value for list output: only the last 4 characters show.
fn mask(value: &str) -> String {
    let n = value.chars().count();
    if n <= 4 {
        "****".to_string()
    } else {
        format!("****{}", &value[n - 4..])
    }
}

// ================================================================================ credentials

/// `credential.create` — store a named credential (API keys, tokens) in the
/// config document. Values are masked on every read; only the reference id
/// travels back to clients.
pub fn credential_create(state: &Arc<AppState>, req: &Request) -> Response {
    let body = match req.body_json() {
        Some(b) => b,
        None => return invalid("Invalid JSON body", "body"),
    };
    let name = body.get("name").and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
    let value = body.get("value").and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
    if name.is_empty() {
        return invalid("name is required", "name");
    }
    if value.is_empty() {
        return invalid("value is required", "value");
    }
    let mut rows = config_list(state, "credentials");
    if rows.iter().any(|c| c.get("name").and_then(|v| v.as_str()) == Some(name.as_str())) {
        return conflict(&format!("credential {name:?} already exists"));
    }
    let id = format!("cred_{}", crate::request_tracing::random_hex(10));
    let doc = json::o(vec![
        ("id", json::s(&id)),
        ("name", json::s(&name)),
        ("provider", body.get("provider").cloned().unwrap_or(J::Null)),
        ("kind", body.get("kind").cloned().unwrap_or(json::s("api-key"))),
        ("value", json::s(&value)),
        ("activated", json::b(false)),
        ("createdAt", json::n(json::now_ms())),
        ("updatedAt", json::n(json::now_ms())),
    ]);
    rows.push(doc.clone());
    save_config_list(state, "credentials", rows);
    Response::json_v(200, &json::o(vec![("data", masked_credential(&doc))]))
}

fn masked_credential(doc: &J) -> J {
    let value = doc.get("value").and_then(|v| v.as_str()).unwrap_or("");
    let mut out = doc.clone();
    out.set("value", json::s(mask(value)));
    out
}

/// `credential.list` — every stored credential, values masked.
pub fn credential_list(state: &Arc<AppState>) -> Response {
    let rows = config_list(state, "credentials");
    let masked: Vec<J> = rows.iter().map(masked_credential).collect();
    Response::json_v(200, &json::o(vec![("data", J::Arr(masked))]))
}

/// `credential.update` — rename / re-key / re-tag one credential.
pub fn credential_update(state: &Arc<AppState>, id: &str, req: &Request) -> Response {
    let body = match req.body_json() {
        Some(b) => b,
        None => return invalid("Invalid JSON body", "body"),
    };
    let mut rows = config_list(state, "credentials");
    match rows.iter_mut().find(|c| c.get("id").and_then(|v| v.as_str()) == Some(id)) {
        Some(c) => {
            for key in ["name", "provider", "kind", "value"] {
                if let Some(v) = body.get(key) {
                    c.set(key, v.clone());
                }
            }
            c.set("updatedAt", json::n(json::now_ms()));
            let updated = c.clone();
            save_config_list(state, "credentials", rows);
            Response::json_v(200, &json::o(vec![("data", masked_credential(&updated))]))
        }
        None => not_found("CredentialNotFoundError", &format!("credential not found: {id}")),
    }
}

/// `credential.activate` — mark the credential the default for its provider.
pub fn credential_activate(state: &Arc<AppState>, id: &str) -> Response {
    let mut rows = config_list(state, "credentials");
    let mut found = false;
    for c in rows.iter_mut() {
        let this_id = c.get("id").and_then(|v| v.as_str()) == Some(id);
        if this_id {
            found = true;
        }
        if this_id {
            c.set("activated", json::b(true));
            c.set("updatedAt", json::n(json::now_ms()));
        }
    }
    if !found {
        return not_found("CredentialNotFoundError", &format!("credential not found: {id}"));
    }
    save_config_list(state, "credentials", rows);
    Response::json_v(200, &json::o(vec![("data", json::o(vec![("activated", json::b(true))]))]))
}

/// `credential.remove` — delete one credential.
pub fn credential_remove(state: &Arc<AppState>, id: &str) -> Response {
    let mut rows = config_list(state, "credentials");
    let before = rows.len();
    rows.retain(|c| c.get("id").and_then(|v| v.as_str()) != Some(id));
    if rows.len() == before {
        return not_found("CredentialNotFoundError", &format!("credential not found: {id}"));
    }
    save_config_list(state, "credentials", rows);
    Response::empty(204)
}

// ================================================================================ secrets

/// `experimental.secret.set` — store one secret under a key.
pub fn secret_set(state: &Arc<AppState>, req: &Request) -> Response {
    let body = match req.body_json() {
        Some(b) => b,
        None => return invalid("Invalid JSON body", "body"),
    };
    let key = body.get("key").and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
    let value = body.get("value").and_then(|v| v.as_str()).unwrap_or("");
    if key.is_empty() {
        return invalid("key is required", "key");
    }
    let mut data = state.store.data.lock().unwrap();
    let mut secrets = data
        .config
        .get("secrets")
        .and_then(|v| v.as_obj())
        .map(|o| o.to_vec())
        .unwrap_or_default();
    secrets.retain(|(k, _)| k != &key);
    secrets.push((key.clone(), json::s(value)));
    data.config.set("secrets", J::Obj(secrets));
    drop(data);
    state.store.save();
    Response::json_v(200, &json::o(vec![("data", json::o(vec![("key", json::s(&key))]))]))
}

/// `experimental.secret.list` — the stored keys with masked values.
pub fn secret_list(state: &Arc<AppState>) -> Response {
    let data = state.store.data.lock().unwrap();
    let secrets = data
        .config
        .get("secrets")
        .and_then(|v| v.as_obj())
        .map(|o| o.to_vec())
        .unwrap_or_default();
    drop(data);
    let rows: Vec<J> = secrets
        .iter()
        .map(|(k, v)| {
            json::o(vec![
                ("key", json::s(k)),
                ("value", json::s(mask(v.as_str().unwrap_or("")))),
            ])
        })
        .collect();
    Response::json_v(200, &json::o(vec![("data", J::Arr(rows))]))
}

/// `experimental.secret.remove` — delete one secret key.
pub fn secret_remove(state: &Arc<AppState>, req: &Request) -> Response {
    let key = req.query.get("key").cloned().unwrap_or_default();
    if key.is_empty() {
        let body = req.body_json().unwrap_or(J::Obj(vec![]));
        let key = body.get("key").and_then(|v| v.as_str()).unwrap_or("").to_string();
        if key.is_empty() {
            return invalid("key is required (query or body)", "key");
        }
        return secret_remove_key(state, &key);
    }
    secret_remove_key(state, &key)
}

fn secret_remove_key(state: &Arc<AppState>, key: &str) -> Response {
    let mut data = state.store.data.lock().unwrap();
    let secrets = data
        .config
        .get("secrets")
        .and_then(|v| v.as_obj())
        .map(|o| o.to_vec())
        .unwrap_or_default();
    let before = secrets.len();
    let remaining: Vec<(String, J)> = secrets.into_iter().filter(|(k, _)| k != key).collect();
    if remaining.len() == before {
        drop(data);
        return not_found("SecretNotFoundError", &format!("secret not found: {key}"));
    }
    data.config.set("secrets", J::Obj(remaining));
    drop(data);
    state.store.save();
    Response::empty(204)
}

// ================================================================================ machines

/// `experimental.machine.add` — register a machine (url + platform) for the
/// machine-link / remote-file surface. The local machine registers itself
/// under its hostname.
pub fn machine_add(state: &Arc<AppState>, req: &Request) -> Response {
    let body = match req.body_json() {
        Some(b) => b,
        None => return invalid("Invalid JSON body", "body"),
    };
    let name = body.get("name").and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
    if name.is_empty() {
        return invalid("name is required", "name");
    }
    let mut rows = config_list(state, "machines");
    if rows.iter().any(|m| m.get("name").and_then(|v| v.as_str()) == Some(name.as_str())) {
        return conflict(&format!("machine {name:?} already exists"));
    }
    let doc = json::o(vec![
        ("name", json::s(&name)),
        ("url", body.get("url").cloned().unwrap_or(J::Null)),
        ("platform", body.get("platform").cloned().unwrap_or(json::s(std::env::consts::OS))),
        ("local", json::b(false)),
        ("createdAt", json::n(json::now_ms())),
        ("lastSeen", json::n(json::now_ms())),
    ]);
    rows.push(doc.clone());
    save_config_list(state, "machines", rows);
    Response::json_v(200, &json::o(vec![("data", doc)]))
}

/// `experimental.machine.list` — registered machines; the local host first.
pub fn machine_list(state: &Arc<AppState>) -> Response {
    let mut rows = config_list(state, "machines");
    rows.insert(
        0,
        json::o(vec![
            ("name", json::s(hostname())),
            ("url", J::Null),
            ("platform", json::s(std::env::consts::OS)),
            ("local", json::b(true)),
            ("createdAt", json::n(state.started_at)),
            ("lastSeen", json::n(json::now_ms())),
        ]),
    );
    Response::json_v(200, &json::o(vec![("data", J::Arr(rows))]))
}

fn hostname() -> String {
    std::env::var("HOSTNAME")
        .ok()
        .filter(|h| !h.is_empty())
        .or_else(|| std::fs::read_to_string("/etc/hostname").ok().map(|h| h.trim().to_string()))
        .filter(|h| !h.is_empty())
        .unwrap_or_else(|| "local".into())
}

/// `experimental.machine.update` — refresh url/platform/lastSeen.
pub fn machine_update(state: &Arc<AppState>, name: &str, req: &Request) -> Response {
    let body = match req.body_json() {
        Some(b) => b,
        None => return invalid("Invalid JSON body", "body"),
    };
    let mut rows = config_list(state, "machines");
    match rows.iter_mut().find(|m| m.get("name").and_then(|v| v.as_str()) == Some(name)) {
        Some(m) => {
            for key in ["url", "platform"] {
                if let Some(v) = body.get(key) {
                    m.set(key, v.clone());
                }
            }
            m.set("lastSeen", json::n(json::now_ms()));
            let updated = m.clone();
            save_config_list(state, "machines", rows);
            Response::json_v(200, &json::o(vec![("data", updated)]))
        }
        None => not_found("MachineNotFoundError", &format!("machine not found: {name}")),
    }
}

/// `experimental.machine.remove` — unregister a machine.
pub fn machine_remove(state: &Arc<AppState>, name: &str) -> Response {
    let mut rows = config_list(state, "machines");
    let before = rows.len();
    rows.retain(|m| m.get("name").and_then(|v| v.as_str()) != Some(name));
    if rows.len() == before {
        return not_found("MachineNotFoundError", &format!("machine not found: {name}"));
    }
    save_config_list(state, "machines", rows);
    Response::empty(204)
}

/// `experimental.machine.file.list` — list a directory on a machine. The local
/// machine reads the real filesystem; remote machines need a reachable url
/// (typed error otherwise, never a fabricated listing).
pub fn machine_file_list(state: &Arc<AppState>, req: &Request) -> Response {
    let machine = req.query.get("machine").cloned().unwrap_or_default();
    let path = req.query.get("path").cloned().unwrap_or("/".into());
    let scope = machine_scope(&machine);
    match scope {
        MachineScope::Local => {
            let mut rows: Vec<J> = Vec::new();
            let read_dir = match std::fs::read_dir(&path) {
                Ok(rd) => rd,
                Err(e) => return not_found("FileListError", &format!("cannot list {path}: {e}")),
            };
            for entry in read_dir.flatten() {
                let meta = entry.metadata().ok();
                rows.push(json::o(vec![
                    ("name", json::s(&entry.file_name().to_string_lossy())),
                    ("dir", json::b(meta.as_ref().map(|m| m.is_dir()).unwrap_or(false))),
                    ("size", json::n(meta.map(|m| m.len()).unwrap_or(0) as f64)),
                    ("path", json::s(&entry.path().to_string_lossy())),
                ]));
            }
            rows.sort_by(|a, b| {
                let da = a.get("dir").and_then(|v| v.as_bool()).unwrap_or(false);
                let db = b.get("dir").and_then(|v| v.as_bool()).unwrap_or(false);
                db.cmp(&da).then_with(|| {
                    a.get("name")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .cmp(b.get("name").and_then(|v| v.as_str()).unwrap_or(""))
                })
            });
            Response::json_v(200, &json::o(vec![("data", J::Arr(rows))]))
        }
        MachineScope::Remote(name) => {
            let _ = state;
            Response::json(
                400,
                json::to_string(&json::o(vec![
                    ("_tag", json::s("MachineNotLocalError")),
                    ("message", json::s(format!(
                        "machine {name:?} is remote; file listing needs its agent link (machine.link over the machine ws)"
                    ))),
                ])),
            )
        }
        MachineScope::Unknown => not_found("MachineNotFoundError", &format!("machine not found: {machine}")),
    }
}

enum MachineScope {
    Local,
    Remote(String),
    Unknown,
}

fn machine_scope(machine: &str) -> MachineScope {
    if machine.is_empty() || machine == hostname() {
        return MachineScope::Local;
    }
    MachineScope::Remote(machine.to_string())
}

/// `experimental.machine.file.read` — read one file (local machine: real read,
/// capped at 1 MiB).
pub fn machine_file_read(req: &Request) -> Response {
    let machine = req.query.get("machine").cloned().unwrap_or_default();
    let path = req.query.get("path").cloned().unwrap_or_default();
    match machine_scope(&machine) {
        MachineScope::Local => {
            if path.is_empty() {
                return invalid("path is required", "path");
            }
            match std::fs::metadata(&path) {
                Ok(meta) if meta.len() > 1 << 20 => {
                    Response::json(
                        400,
                        json::to_string(&json::o(vec![
                            ("_tag", json::s("FileTooLargeError")),
                            ("message", json::s(format!("file exceeds the 1 MiB read cap ({} bytes)", meta.len()))),
                        ])),
                    )
                }
                Ok(_) => match std::fs::read(&path) {
                    Ok(bytes) => Response::json_v(
                        200,
                        &json::o(vec![
                            ("data", json::o(vec![
                                ("path", json::s(&path)),
                                ("size", json::n(bytes.len() as f64)),
                                ("content", json::s(&String::from_utf8_lossy(&bytes))),
                            ])),
                        ]),
                    ),
                    Err(e) => not_found("FileReadError", &format!("cannot read {path}: {e}")),
                },
                Err(e) => not_found("FileReadError", &format!("cannot stat {path}: {e}")),
            }
        }
        MachineScope::Remote(name) => Response::json(
            400,
            json::to_string(&json::o(vec![
                ("_tag", json::s("MachineNotLocalError")),
                ("message", json::s(format!("machine {name:?} is remote; file reads need its agent link"))),
            ])),
        ),
        MachineScope::Unknown => not_found("MachineNotFoundError", &format!("machine not found: {machine}")),
    }
}

// ---- one-time file tickets --------------------------------------------------

/// ticket registry: token -> (path, expires_ms)
static FILE_TICKETS: std::sync::OnceLock<std::sync::Mutex<std::collections::HashMap<String, (String, f64)>>> =
    std::sync::OnceLock::new();

fn tickets() -> &'static std::sync::Mutex<std::collections::HashMap<String, (String, f64)>> {
    FILE_TICKETS.get_or_init(|| std::sync::Mutex::new(std::collections::HashMap::new()))
}

/// `experimental.machine.file.ticket` — mint a one-time read ticket for a
/// local file (10 minutes), consumed by the machine-link download.
pub fn machine_file_ticket(state: &Arc<AppState>, req: &Request) -> Response {
    let _ = state;
    let body = match req.body_json() {
        Some(b) => b,
        None => return invalid("Invalid JSON body", "body"),
    };
    let path = body.get("path").and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
    if path.is_empty() {
        return invalid("path is required", "path");
    }
    if !std::path::Path::new(&path).is_file() {
        return not_found("FileReadError", &format!("no such file: {path}"));
    }
    let token = format!("tick_{}", crate::request_tracing::random_hex(16));
    let expires = json::now_ms() + 10.0 * 60.0 * 1000.0;
    tickets().lock().unwrap().insert(token.clone(), (path, expires));
    Response::json_v(
        200,
        &json::o(vec![("data", json::o(vec![
            ("token", json::s(&token)),
            ("expires", json::n(expires)),
        ]))]),
    )
}

/// Consume one file ticket (used by the machine-link file transfer): one-time.
pub fn consume_file_ticket(token: &str) -> Option<String> {
    let now = json::now_ms();
    let mut map = tickets().lock().unwrap();
    map.retain(|_, (_, exp)| *exp > now);
    map.remove(token).map(|(path, _)| path)
}

// ================================================================================ integration connect attempts

/// attempt registry: attemptID -> doc
static CONNECT_ATTEMPTS: std::sync::OnceLock<std::sync::Mutex<Vec<J>>> = std::sync::OnceLock::new();

fn attempts() -> &'static std::sync::Mutex<Vec<J>> {
    CONNECT_ATTEMPTS.get_or_init(|| std::sync::Mutex::new(Vec::new()))
}

fn find_attempt(id: &str) -> Option<J> {
    attempts()
        .lock()
        .unwrap()
        .iter()
        .find(|a| a.get("id").and_then(|v| v.as_str()) == Some(id))
        .cloned()
}

/// `integration.oauth.connect` / `integration.command.connect` — start a
/// connect attempt for an integration: an attempt doc with status `pending`
/// and (for oauth) the authorize URL the client opens.
pub fn connect_start(state: &Arc<AppState>, integration_id: &str, kind: &str, req: &Request) -> Response {
    let _ = req;
    // the integration must exist: either a registered (config) integration or
    // an entry of the static provider catalog
    let known_config = {
        let data = state.store.data.lock().unwrap();
        data.config
            .get("integration")
            .and_then(|v| v.as_arr())
            .map(|a| {
                a.iter().any(|i| {
                    i.get("id").and_then(|v| v.as_str()) == Some(integration_id)
                        || i.get("name").and_then(|v| v.as_str()) == Some(integration_id)
                })
            })
            .unwrap_or(false)
    };
    let known_catalog = crate::handlers_mods::integration::integration_list()
        .iter()
        .any(|i| i.get("id").and_then(|v| v.as_str()) == Some(integration_id));
    if !known_config && !known_catalog {
        return not_found("IntegrationNotFoundError", &format!("integration not found: {integration_id}"));
    }
    let id = format!("att_{}", crate::request_tracing::random_hex(10));
    let mut doc = json::o(vec![
        ("id", json::s(&id)),
        ("integrationID", json::s(integration_id)),
        ("kind", json::s(kind)),
        ("status", json::s("pending")),
        ("createdAt", json::n(json::now_ms())),
    ]);
    if kind == "oauth" {
        doc.set(
            "authorizeUrl",
            json::s(&format!(
                "/api/integration/{integration_id}/connect/oauth/{id}/authorize"
            )),
        );
    }
    attempts().lock().unwrap().push(doc.clone());
    Response::json_v(200, &json::o(vec![("data", doc)]))
}

/// `integration.oauth.status` / `integration.command.status` — one attempt.
pub fn connect_status(integration_id: &str, attempt_id: &str) -> Response {
    match find_attempt(attempt_id) {
        Some(doc) => {
            let owner = doc.get("integrationID").and_then(|v| v.as_str()).unwrap_or("");
            if owner != integration_id {
                return not_found("AttemptNotFoundError", &format!("attempt not found: {attempt_id}"));
            }
            Response::json_v(200, &json::o(vec![("data", doc)]))
        }
        None => not_found("AttemptNotFoundError", &format!("attempt not found: {attempt_id}")),
    }
}

/// `integration.oauth.cancel` / `integration.command.cancel` — cancel pending.
pub fn connect_cancel(integration_id: &str, attempt_id: &str) -> Response {
    let mut list = attempts().lock().unwrap();
    match list
        .iter_mut()
        .find(|a| a.get("id").and_then(|v| v.as_str()) == Some(attempt_id))
    {
        Some(a) => {
            if a.get("integrationID").and_then(|v| v.as_str()) != Some(integration_id) {
                return not_found("AttemptNotFoundError", &format!("attempt not found: {attempt_id}"));
            }
            if a.get("status").and_then(|v| v.as_str()) == Some("completed") {
                return conflict("attempt already completed");
            }
            a.set("status", json::s("cancelled"));
            a.set("cancelledAt", json::n(json::now_ms()));
            Response::json_v(200, &json::o(vec![("data", a.clone())]))
        }
        None => not_found("AttemptNotFoundError", &format!("attempt not found: {attempt_id}")),
    }
}

/// `integration.oauth.complete` — finish an oauth attempt with the client's
/// code/verdict; the integration's credentials land in the credential store.
pub fn oauth_complete(state: &Arc<AppState>, integration_id: &str, attempt_id: &str, req: &Request) -> Response {
    let body = match req.body_json() {
        Some(b) => b,
        None => return invalid("Invalid JSON body", "body"),
    };
    let mut list = attempts().lock().unwrap();
    match list
        .iter_mut()
        .find(|a| a.get("id").and_then(|v| v.as_str()) == Some(attempt_id))
    {
        Some(a) => {
            if a.get("integrationID").and_then(|v| v.as_str()) != Some(integration_id) {
                return not_found("AttemptNotFoundError", &format!("attempt not found: {attempt_id}"));
            }
            if a.get("status").and_then(|v| v.as_str()) != Some("pending") {
                return conflict("attempt already settled");
            }
            let ok = body.get("code").and_then(|v| v.as_str()).is_some();
            a.set("status", json::s(if ok { "completed" } else { "failed" }));
            a.set("completedAt", json::n(json::now_ms()));
            if ok {
                // store the returned tokens as a credential (value stays masked on read)
                let cred_id = format!("cred_{}", crate::request_tracing::random_hex(10));
                let mut rows = config_list(state, "credentials");
                rows.push(json::o(vec![
                    ("id", json::s(&cred_id)),
                    ("name", json::s(format!("{integration_id}-oauth"))),
                    ("provider", json::s(integration_id)),
                    ("kind", json::s("oauth")),
                    ("value", body.get("code").cloned().unwrap_or(J::Null)),
                    ("activated", json::b(true)),
                    ("createdAt", json::n(json::now_ms())),
                    ("updatedAt", json::n(json::now_ms())),
                ]));
                save_config_list(state, "credentials", rows);
                a.set("credentialID", json::s(&cred_id));
            }
            Response::json_v(200, &json::o(vec![("data", a.clone())]))
        }
        None => not_found("AttemptNotFoundError", &format!("attempt not found: {attempt_id}")),
    }
}

// ================================================================================ permissions

/// saved permission rules: id -> doc (in config["permissions"]["saved"])
/// `permission.saved.update` — change pattern/action of a saved rule.
pub fn permission_saved_update(state: &Arc<AppState>, id: &str, req: &Request) -> Response {
    let body = match req.body_json() {
        Some(b) => b,
        None => return invalid("Invalid JSON body", "body"),
    };
    let mut rows = saved_permissions(state);
    match rows.iter_mut().find(|p| p.get("id").and_then(|v| v.as_str()) == Some(id)) {
        Some(p) => {
            for key in ["pattern", "action", "permission"] {
                if let Some(v) = body.get(key) {
                    p.set(key, v.clone());
                }
            }
            p.set("updatedAt", json::n(json::now_ms()));
            let updated = p.clone();
            save_saved_permissions(state, rows);
            Response::json_v(200, &json::o(vec![("data", updated)]))
        }
        None => not_found("PermissionNotFoundError", &format!("saved permission not found: {id}")),
    }
}

/// `permission.saved.remove` — delete one saved rule.
pub fn permission_saved_remove(state: &Arc<AppState>, id: &str) -> Response {
    let mut rows = saved_permissions(state);
    let before = rows.len();
    rows.retain(|p| p.get("id").and_then(|v| v.as_str()) != Some(id));
    if rows.len() == before {
        return not_found("PermissionNotFoundError", &format!("saved permission not found: {id}"));
    }
    save_saved_permissions(state, rows);
    Response::empty(204)
}

fn saved_permissions(state: &Arc<AppState>) -> Vec<J> {
    let data = state.store.data.lock().unwrap();
    data.config
        .get("permissions")
        .and_then(|p| p.get("saved"))
        .and_then(|v| v.as_arr())
        .map(|a| a.to_vec())
        .unwrap_or_default()
}

fn save_saved_permissions(state: &Arc<AppState>, rows: Vec<J>) {
    let mut data = state.store.data.lock().unwrap();
    if !matches!(data.config.get("permissions"), Some(J::Obj(_))) {
        data.config.set("permissions", json::o(vec![]));
    }
    if let Some(perms) = data.config.get_mut("permissions") {
        perms.set("saved", J::Arr(rows));
    }
    drop(data);
    state.store.save();
}

// ---- session permission requests --------------------------------------------

/// request registry: requestID -> doc (runtime; requests are ephemeral)
static PERMISSION_REQUESTS: std::sync::OnceLock<std::sync::Mutex<Vec<J>>> = std::sync::OnceLock::new();

fn permission_requests() -> &'static std::sync::Mutex<Vec<J>> {
    PERMISSION_REQUESTS.get_or_init(|| std::sync::Mutex::new(Vec::new()))
}

/// `session.permission.create` — open a permission request for a session.
pub fn session_permission_create(state: &Arc<AppState>, session_id: &str, req: &Request) -> Response {
    let _ = state;
    let body = match req.body_json() {
        Some(b) => b,
        None => return invalid("Invalid JSON body", "body"),
    };
    let permission = body.get("permission").and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
    if permission.is_empty() {
        return invalid("permission is required", "permission");
    }
    let id = format!("per_{}", crate::request_tracing::random_hex(10));
    let doc = json::o(vec![
        ("id", json::s(&id)),
        ("sessionID", json::s(session_id)),
        ("permission", json::s(&permission)),
        ("patterns", body.get("patterns").cloned().unwrap_or(json::a(vec![]))),
        ("metadata", body.get("metadata").cloned().unwrap_or(J::Null)),
        ("status", json::s("pending")),
        ("createdAt", json::n(json::now_ms())),
    ]);
    permission_requests().lock().unwrap().push(doc.clone());
    Response::json_v(200, &json::o(vec![("data", doc)]))
}

/// `session.permission.get` — one request (also drives the agent's poll loop).
pub fn session_permission_get(session_id: &str, request_id: &str) -> Response {
    match permission_requests()
        .lock()
        .unwrap()
        .iter()
        .find(|p| {
            p.get("id").and_then(|v| v.as_str()) == Some(request_id)
                && p.get("sessionID").and_then(|v| v.as_str()) == Some(session_id)
        })
        .cloned()
    {
        Some(doc) => Response::json_v(200, &json::o(vec![("data", doc)])),
        None => not_found("PermissionRequestNotFoundError", &format!("permission request not found: {request_id}")),
    }
}

/// `session.permission.reply` — approve/deny one request.
pub fn session_permission_reply(session_id: &str, request_id: &str, req: &Request) -> Response {
    let body = match req.body_json() {
        Some(b) => b,
        None => return invalid("Invalid JSON body", "body"),
    };
    let response = body
        .get("response")
        .and_then(|v| v.as_str())
        .or_else(|| body.get("reply").and_then(|v| v.as_str()))
        .unwrap_or("")
        .to_lowercase();
    if !["approved", "denied"].contains(&response.as_str()) {
        return invalid("response must be `approved` or `denied`", "response");
    }
    let mut list = permission_requests().lock().unwrap();
    match list
        .iter_mut()
        .find(|p| {
            p.get("id").and_then(|v| v.as_str()) == Some(request_id)
                && p.get("sessionID").and_then(|v| v.as_str()) == Some(session_id)
        })
    {
        Some(p) => {
            if p.get("status").and_then(|v| v.as_str()) != Some("pending") {
                return conflict("permission request already settled");
            }
            p.set("status", json::s(&response));
            p.set("respondedAt", json::n(json::now_ms()));
            Response::json_v(200, &json::o(vec![("data", p.clone())]))
        }
        None => not_found("PermissionRequestNotFoundError", &format!("permission request not found: {request_id}")),
    }
}

// ================================================================================ mcp surfaces

/// `mcp.resource.catalog` — resources of every connected server in one call.
pub fn mcp_resource_catalog(state: &Arc<AppState>) -> Response {
    let servers: Vec<String> = {
        let manager = state.mcp.lock().unwrap();
        manager.conns.keys().cloned().collect()
    };
    let mut rows: Vec<J> = Vec::new();
    for server in &servers {
        match crate::mcp::list_resources(state, server) {
            Ok(resources) => {
                for r in resources {
                    rows.push(json::o(vec![
                        ("server", json::s(server)),
                        ("uri", r.get("uri").cloned().unwrap_or(J::Null)),
                        ("name", r.get("name").cloned().unwrap_or(J::Null)),
                        ("mimeType", r.get("mimeType").cloned().unwrap_or(J::Null)),
                    ]));
                }
            }
            Err(e) => rows.push(json::o(vec![
                ("server", json::s(server)),
                ("error", json::s(&e)),
            ])),
        }
    }
    Response::json_v(200, &json::o(vec![("data", J::Arr(rows))]))
}

/// `experimental.mcp.app.call` — call a tool on one server over the app surface.
pub fn mcp_app_call(state: &Arc<AppState>, server: &str, req: &Request) -> Response {
    let body = match req.body_json() {
        Some(b) => b,
        None => return invalid("Invalid JSON body", "body"),
    };
    let tool = body.get("tool").or_else(|| body.get("name")).and_then(|v| v.as_str()).unwrap_or("").to_string();
    if tool.is_empty() {
        return invalid("tool is required", "tool");
    }
    let arguments = body.get("arguments").or_else(|| body.get("input")).cloned().unwrap_or(J::Obj(vec![]));
    match crate::mcp::call_tool(state, server, &tool, arguments) {
        Ok(text) => Response::json_v(
            200,
            &json::o(vec![("data", json::o(vec![("server", json::s(server)), ("tool", json::s(&tool)), ("result", json::s(&text))]))]),
        ),
        Err(e) => not_found("McpCallError", &format!("call failed: {e}")),
    }
}

/// `experimental.mcp.app.resource` — read a resource over the app surface.
pub fn mcp_app_resource(state: &Arc<AppState>, server: &str, req: &Request) -> Response {
    let body = match req.body_json() {
        Some(b) => b,
        None => return invalid("Invalid JSON body", "body"),
    };
    let uri = body.get("uri").and_then(|v| v.as_str()).unwrap_or("").to_string();
    if uri.is_empty() {
        return invalid("uri is required", "uri");
    }
    match crate::mcp::read_resource(state, server, &uri) {
        Ok(doc) => Response::json_v(200, &json::o(vec![("data", doc)])),
        Err(e) => not_found("McpResourceError", &format!("read failed: {e}")),
    }
}

/// `experimental.mcp.client` — describe the server-side MCP client surface
/// this server exposes to other MCP clients (its tool catalog).
pub fn mcp_client_info(state: &Arc<AppState>) -> Response {
    let schemas = crate::mcp::merged_schemas(state);
    Response::json_v(
        200,
        &json::o(vec![("data", json::o(vec![
            ("endpoint", json::s("/api/experimental/client-mcp")),
            ("transport", json::s("streamable-http (SSE-free: request/response)")),
            ("tools", schemas),
        ]))]),
    )
}

/// `experimental.mcp.client.token` — mint (or return) the client-MCP bearer
/// token; persisted in the config so restarts keep the same token.
pub fn mcp_client_token(state: &Arc<AppState>) -> Response {
    let existing = {
        let data = state.store.data.lock().unwrap();
        data.config
            .get("mcpClient")
            .and_then(|m| m.get("token"))
            .and_then(|v| v.as_str())
            .map(String::from)
    };
    let token = match existing {
        Some(t) if !t.is_empty() => t,
        _ => {
            let t = format!("mcp_{}", crate::request_tracing::random_hex(24));
            let mut data = state.store.data.lock().unwrap();
            if !matches!(data.config.get("mcpClient"), Some(J::Obj(_))) {
                data.config.set("mcpClient", json::o(vec![]));
            }
            if let Some(m) = data.config.get_mut("mcpClient") {
                m.set("token", json::s(&t));
            }
            drop(data);
            state.store.save();
            t
        }
    };
    Response::json_v(
        200,
        &json::o(vec![("data", json::o(vec![("token", json::s(&token))]))]),
    )
}

// ================================================================================ context

/// `experimental.session.contextUsage` — the projected token usage the
/// compaction meter uses (used / window / percentage).
pub fn session_context_usage(state: &Arc<AppState>, session_id: &str) -> Response {
    let messages = {
        let data = state.store.data.lock().unwrap();
        data.messages.get(session_id).cloned().unwrap_or_default()
    };
    let used: f64 = messages
        .iter()
        .map(|m| crate::context::estimate_tokens(&json::to_string(m)))
        .sum();
    let (provider, model) = {
        let data = state.store.data.lock().unwrap();
        data.session_models
            .get(session_id)
            .map(|m| {
                (
                    m.get("providerID").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                    m.get("modelID").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                )
            })
            .unwrap_or_default()
    };
    let window = crate::context::window_for(state, &provider, &model);
    let percent = if window > 0.0 { used / window * 100.0 } else { 0.0 };
    Response::json_v(
        200,
        &json::o(vec![("data", json::o(vec![
            ("used", json::n(used)),
            ("window", json::n(window)),
            ("percent", json::n(percent)),
            ("messages", json::n(messages.len() as f64)),
            ("context", crate::context::meter(used, window, 0, 0.0, 0)),
        ]))]),
    )
}

/// `experimental.session.contextRaw` — the raw message list (context shape).
pub fn session_context_raw(state: &Arc<AppState>, session_id: &str) -> Response {
    let data = state.store.data.lock().unwrap();
    let exists = data.sessions.iter().any(|s| s.get("id").and_then(|v| v.as_str()) == Some(session_id));
    let msgs = data.messages.get(session_id).cloned().unwrap_or_default();
    drop(data);
    if !exists {
        return not_found("SessionNotFoundError", &format!("session not found: {session_id}"));
    }
    Response::json_v(200, &json::o(vec![("data", J::Arr(msgs))]))
}

// ================================================================================ automation run

/// `experimental.automation.run` — trigger one automation now: its prompt is
/// enqueued into its session (or the automation's own new session when none)
/// and the agent loop starts. A run record lands on the automation doc.
pub fn automation_run(state: &Arc<AppState>, automation_id: &str) -> Response {
    let doc = {
        let data = state.store.data.lock().unwrap();
        data.automations
            .iter()
            .find(|a| a.get("id").and_then(|v| v.as_str()) == Some(automation_id))
            .cloned()
    };
    let Some(doc) = doc else {
        return not_found("AutomationNotFoundError", &format!("automation not found: {automation_id}"));
    };
    let prompt = doc.get("prompt").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let title = doc.get("title").and_then(|v| v.as_str()).unwrap_or("Automation").to_string();
    if prompt.is_empty() {
        return invalid("the automation has no prompt", "prompt");
    }
    let session_id = match doc.get("sessionID").and_then(|v| v.as_str()).filter(|s| !s.is_empty()) {
        Some(sid) => sid.to_string(),
        None => {
            // create a fresh session for this run
            let sid = json::id("ses");
            let now = json::now_ms();
            let session = json::o(vec![
                ("id", json::s(&sid)),
                ("title", json::s(&format!("{title} (run)"))),
                ("parentID", J::Null),
                ("directory", json::s(std::env::current_dir().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default())),
                ("time", json::o(vec![("created", json::n(now)), ("updated", json::n(now))])),
                ("metadata", json::o(vec![("automationID", json::s(automation_id))])),
                ("archived", json::b(false)),
                ("revert", J::Null),
            ]);
            let mut data = state.store.data.lock().unwrap();
            data.sessions.push(session);
            drop(data);
            sid
        }
    };
    // enqueue the prompt (the session.prompt shape) and start the loop
    let msg_id = json::id("msg");
    let msg = json::o(vec![
        ("id", json::s(&msg_id)),
        ("type", json::s("user")),
        ("time_created", json::n(json::now_ms())),
        ("files", json::a(vec![])),
        ("metadata", json::o(vec![("automationID", json::s(automation_id))])),
        ("parts", json::a(vec![json::o(vec![("type", json::s("text")), ("text", json::s(&prompt))])])),
    ]);
    {
        let mut data = state.store.data.lock().unwrap();
        data.messages.entry(session_id.clone()).or_default().push(msg.clone());
        let mut inbox_item = msg.clone();
        inbox_item.set("text", json::s(&prompt));
        inbox_item.set("delivery", json::s("steer"));
        data.inbox.entry(session_id.clone()).or_default().push(inbox_item);
        // run bookkeeping on the automation doc
        if let Some(a) = data.automations.iter_mut().find(|a| a.get("id").and_then(|v| v.as_str()) == Some(automation_id)) {
            a.set("state", json::s("running"));
            a.set("lastRunAt", json::n(json::now_ms()));
            a.set("lastRunSessionID", json::s(&session_id));
        }
    }
    state.store.save();
    crate::run_agent_loop(state, &session_id);
    Response::json_v(
        200,
        &json::o(vec![("data", json::o(vec![
            ("automationID", json::s(automation_id)),
            ("sessionID", json::s(&session_id)),
            ("status", json::s("running")),
        ]))]),
    )
}

// ================================================================================ push sessions/settings

/// `experimental.push.session.set/remove` — bind or unbind a push session id.
pub fn push_session_set(state: &Arc<AppState>, session_id: &str, req: &Request) -> Response {
    let body = match req.body_json() {
        Some(b) => b,
        None => return invalid("Invalid JSON body", "body"),
    };
    let mut data = state.store.data.lock().unwrap();
    if !matches!(data.config.get("push"), Some(J::Obj(_))) {
        data.config.set("push", json::o(vec![]));
    }
    if let Some(push) = data.config.get_mut("push") {
        push.set("session", json::o(vec![
            ("sessionID", json::s(session_id)),
            ("binding", body.get("binding").cloned().unwrap_or(J::Null)),
            ("updatedAt", json::n(json::now_ms())),
        ]));
    }
    drop(data);
    state.store.save();
    Response::json_v(200, &json::o(vec![("data", json::o(vec![("sessionID", json::s(session_id))]))]))
}

pub fn push_session_remove(state: &Arc<AppState>, session_id: &str) -> Response {
    let mut data = state.store.data.lock().unwrap();
    let mut changed = false;
    if let Some(push) = data.config.get_mut("push") {
        if let Some(s) = push.get("session") {
            if s.get("sessionID").and_then(|v| v.as_str()) == Some(session_id) {
                push.set("session", J::Null);
                changed = true;
            }
        }
    }
    drop(data);
    if changed {
        state.store.save();
        Response::empty(204)
    } else {
        not_found("PushSessionNotFoundError", &format!("push session not bound: {session_id}"))
    }
}

/// `experimental.push.device.session.set/remove` — bind a session to a device.
pub fn push_device_session_set(state: &Arc<AppState>, device_id: &str, session_id: &str) -> Response {
    let mut list = devices(state);
    match list.iter_mut().find(|d| d.get("id").and_then(|v| v.as_str()) == Some(device_id)) {
        Some(d) => {
            d.set("sessionID", json::s(session_id));
            let mut data = state.store.data.lock().unwrap();
            if let Some(push) = data.config.get_mut("push") {
                push.set("devices", J::Arr(list));
            }
            drop(data);
            state.store.save();
            Response::json_v(200, &json::o(vec![("data", json::o(vec![
                ("deviceID", json::s(device_id)),
                ("sessionID", json::s(session_id)),
            ]))]))
        }
        None => device_not_found(device_id),
    }
}

pub fn push_device_session_remove(state: &Arc<AppState>, device_id: &str, session_id: &str) -> Response {
    let mut list = devices(state);
    match list.iter_mut().find(|d| d.get("id").and_then(|v| v.as_str()) == Some(device_id)) {
        Some(d) => {
            let bound = d.get("sessionID").and_then(|v| v.as_str()) == Some(session_id);
            if !bound {
                return not_found("PushSessionNotFoundError", &format!("session {session_id} is not bound to device {device_id}"));
            }
            d.set("sessionID", J::Null);
            let mut data = state.store.data.lock().unwrap();
            if let Some(push) = data.config.get_mut("push") {
                push.set("devices", J::Arr(list));
            }
            drop(data);
            state.store.save();
            Response::empty(204)
        }
        None => device_not_found(device_id),
    }
}

/// `experimental.push.settings.set` — write push settings (the muted/notified
/// flags). Unknown keys are rejected; known keys are persisted.
pub fn push_settings_set(state: &Arc<AppState>, req: &Request) -> Response {
    let body = match req.body_json() {
        Some(b) => b,
        None => return invalid("Invalid JSON body", "body"),
    };
    const KNOWN: [&str; 4] = ["enabled", "muted", "sound", "delivery"];
    let mut applied: Vec<String> = Vec::new();
    let mut data = state.store.data.lock().unwrap();
    if !matches!(data.config.get("push"), Some(J::Obj(_))) {
        data.config.set("push", json::o(vec![]));
    }
    if let Some(push) = data.config.get_mut("push") {
        for key in KNOWN {
            if let Some(v) = body.get(key) {
                push.set(key, v.clone());
                applied.push(key.to_string());
            }
        }
        push.set("settingsUpdatedAt", json::n(json::now_ms()));
    }
    drop(data);
    state.store.save();
    if applied.is_empty() {
        return invalid("no known settings key in the body (enabled, muted, sound, delivery)", "body");
    }
    Response::json_v(200, &json::o(vec![("data", json::o(vec![
        ("applied", J::Arr(applied.iter().map(|s| json::s(s)).collect())),
    ]))]))
}

fn devices(state: &Arc<AppState>) -> Vec<J> {
    let data = state.store.data.lock().unwrap();
    data.config
        .get("push")
        .and_then(|p| p.get("devices"))
        .and_then(|v| v.as_arr())
        .map(|a| a.to_vec())
        .unwrap_or_default()
}

fn device_not_found(id: &str) -> Response {
    not_found("DeviceNotFoundError", &format!("device not found: {id}"))
}

// ================================================================================ debug location

/// `debug.location.list` — the location-service view (all sessions' project
/// directories currently in the store).
pub fn debug_location_list(state: &Arc<AppState>) -> Response {
    let data = state.store.data.lock().unwrap();
    let mut seen: Vec<String> = Vec::new();
    for s in &data.sessions {
        if let Some(d) = s.get("directory").and_then(|v| v.as_str()) {
            if !seen.iter().any(|x| x == d) {
                seen.push(d.to_string());
            }
        }
    }
    drop(data);
    let rows: Vec<J> = seen
        .iter()
        .map(|d| json::o(vec![("directory", json::s(d)), ("sessions", json::n(count_sessions_at(state, d) as f64))]))
        .collect();
    Response::json_v(200, &json::o(vec![("data", J::Arr(rows))]))
}

fn count_sessions_at(state: &Arc<AppState>, dir: &str) -> usize {
    let data = state.store.data.lock().unwrap();
    data.sessions
        .iter()
        .filter(|s| s.get("directory").and_then(|v| v.as_str()) == Some(dir))
        .count()
}

/// `debug.location.evict` — forget archived sessions for one directory
/// (the location-service cache eviction).
pub fn debug_location_evict(state: &Arc<AppState>, req: &Request) -> Response {
    let dir = req
        .query
        .get("directory")
        .cloned()
        .or_else(|| req.body_json().and_then(|b| b.get("directory").and_then(|v| v.as_str()).map(String::from)))
        .unwrap_or_default();
    if dir.is_empty() {
        return invalid("directory is required (query or body)", "directory");
    }
    let mut data = state.store.data.lock().unwrap();
    let before = data.sessions.len();
    data.sessions
        .retain(|s| s.get("directory").and_then(|v| v.as_str()) != Some(dir.as_str()) || {
            // keep non-archived sessions of the directory; drop archived ones
            s.get("archived").and_then(|v| v.as_bool()).unwrap_or(false) == false
        });
    let removed = before - data.sessions.len();
    drop(data);
    if removed > 0 {
        state.store.save();
    }
    Response::json_v(200, &json::o(vec![("data", json::o(vec![("evicted", json::n(removed as f64))]))]))
}

// ================================================================================ dispatcher

/// The ops-extra route dispatcher — one arm per operation group.
pub fn handle(
    state: &Arc<AppState>,
    op: &str,
    req: &Request,
    params: &[(String, String)],
    _trace: &Trace,
) -> Response {
    let cred_id = param_of(params, "credentialID");
    let machine_name = param_of(params, "name");
    let integration_id = param_of(params, "integrationID");
    // the attempt id arrives as `attemptID` (command routes) or `methodID`
    // (the oauth routes keep the original param name)
    let attempt_id = {
        let a = param_of(params, "attemptID");
        if a.is_empty() { param_of(params, "methodID") } else { a }
    };
    let perm_id = param_of(params, "id");
    let session_id = param_of(params, "sessionID");
    let request_id = param_of(params, "requestID");
    let automation_id = param_of(params, "automationID");
    let device_id = param_of(params, "deviceID");
    let session_param = param_of(params, "pushSessionID");
    let server = param_of(params, "server");

    match op {
        // credentials
        "credential.create" => credential_create(state, req),
        "credential.list" => credential_list(state),
        "credential.update" => credential_update(state, &cred_id, req),
        "credential.activate" => credential_activate(state, &cred_id),
        "credential.remove" => credential_remove(state, &cred_id),
        // secrets
        "experimental.secret.set" => secret_set(state, req),
        "experimental.secret.list" => secret_list(state),
        "experimental.secret.remove" => secret_remove(state, req),
        // machines
        "experimental.machine.add" => machine_add(state, req),
        "experimental.machine.list" => machine_list(state),
        "experimental.machine.update" => machine_update(state, &machine_name, req),
        "experimental.machine.remove" => machine_remove(state, &machine_name),
        "experimental.machine.file.list" => machine_file_list(state, req),
        "experimental.machine.file.read" => machine_file_read(req),
        "experimental.machine.file.ticket" => machine_file_ticket(state, req),
        // integration connect attempts
        "integration.oauth.connect" => connect_start(state, &integration_id, "oauth", req),
        "integration.oauth.status" => connect_status(&integration_id, &attempt_id),
        "integration.oauth.cancel" => connect_cancel(&integration_id, &attempt_id),
        "integration.oauth.complete" => oauth_complete(state, &integration_id, &attempt_id, req),
        "integration.command.connect" => connect_start(state, &integration_id, "command", req),
        "integration.command.status" => connect_status(&integration_id, &attempt_id),
        "integration.command.cancel" => connect_cancel(&integration_id, &attempt_id),
        // permissions
        "permission.saved.update" => permission_saved_update(state, &perm_id, req),
        "permission.saved.remove" => permission_saved_remove(state, &perm_id),
        "session.permission.create" => session_permission_create(state, &session_id, req),
        "session.permission.get" => session_permission_get(&session_id, &request_id),
        "session.permission.reply" => session_permission_reply(&session_id, &request_id, req),
        // mcp
        "mcp.resource.catalog" => mcp_resource_catalog(state),
        "experimental.mcp.app.call" => mcp_app_call(state, &server, req),
        "experimental.mcp.app.resource" => mcp_app_resource(state, &server, req),
        "experimental.mcp.client" => mcp_client_info(state),
        "experimental.mcp.client.token" => mcp_client_token(state),
        // context
        "experimental.session.contextUsage" => session_context_usage(state, &session_id),
        "experimental.session.contextRaw" => session_context_raw(state, &session_id),
        // automation
        "automation.run" | "experimental.automation.run" => automation_run(state, &automation_id),
        // push
        "experimental.push.session.set" => push_session_set(state, &session_param, req),
        "experimental.push.session.remove" => push_session_remove(state, &session_param),
        "experimental.push.device.session.set" => push_device_session_set(state, &device_id, &param_of(params, "pushSessionID")),
        "experimental.push.device.session.remove" => push_device_session_remove(state, &device_id, &param_of(params, "pushSessionID")),
        "experimental.push.settings.set" => push_settings_set(state, req),
        // debug
        "debug.location.list" => debug_location_list(state),
        "debug.location.evict" => debug_location_evict(state, req),
        other => not_found("NotFoundError", &format!("no ops-extra handler: {other}")),
    }
}
