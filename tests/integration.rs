//! Mock penerima inject NFPRouter: token benar/salah, pending -> accepted,
//! rejected, dan NFPRouter mati. Protokol persis dari source NFPRouter:
//! POST /api/inject/request + header X-Inject-Token -> 202 {id},
//! GET /api/inject/status -> {pending, result:{id,status}}, GET /health.
use pencari_ai_gratis::*;
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};

const TOKEN: &str = "token-uji-0123456789-0123456789-abcd";

struct Mock {
    base: String,
    status: Arc<Mutex<String>>, // pending | accepted | rejected
    last_body: Arc<Mutex<String>>,
}

fn start_mock() -> Mock {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let status = Arc::new(Mutex::new("pending".to_string()));
    let last_body = Arc::new(Mutex::new(String::new()));
    let (st, lb) = (status.clone(), last_body.clone());
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut s) = stream else { continue };
            let (st, lb) = (st.clone(), lb.clone());
            std::thread::spawn(move || {
                let mut buf = Vec::new();
                let mut chunk = [0u8; 4096];
                // Baca header dulu, lalu body sesuai Content-Length.
                let mut header_end = None;
                while header_end.is_none() {
                    match s.read(&mut chunk) {
                        Ok(0) => break,
                        Ok(n) => {
                            buf.extend_from_slice(&chunk[..n]);
                            header_end = buf
                                .windows(4)
                                .position(|w| w == b"\r\n\r\n")
                                .map(|p| p + 4);
                        }
                        Err(_) => break,
                    }
                }
                let Some(he) = header_end else { return };
                let head = String::from_utf8_lossy(&buf[..he]).to_string();
                let content_length: usize = head
                    .lines()
                    .find_map(|l| {
                        l.to_ascii_lowercase()
                            .strip_prefix("content-length:")
                            .map(|v| v.trim().parse().unwrap_or(0))
                    })
                    .unwrap_or(0);
                while buf.len() < he + content_length {
                    match s.read(&mut chunk) {
                        Ok(0) => break,
                        Ok(n) => buf.extend_from_slice(&chunk[..n]),
                        Err(_) => break,
                    }
                }
                let body = String::from_utf8_lossy(&buf[he..]).to_string();
                let first = head.lines().next().unwrap_or("").to_string();
                let token_ok = head.lines().any(|l| {
                    l.to_ascii_lowercase().starts_with("x-inject-token:")
                        && l.split(':').nth(1).map(|v| v.trim()) == Some(TOKEN)
                });
                let (code, payload) = if first.starts_with("GET /health") {
                    (200, json!({"ok": true, "service": "nfprouter", "version": "1.0.0"}))
                } else if first.starts_with("POST /api/inject/request") {
                    if !token_ok {
                        (401, json!({"error": {"code": "unauthorized",
                            "message": "Token inject tidak valid."}}))
                    } else {
                        *lb.lock().unwrap() = body.clone();
                        let v: Value = serde_json::from_str(&body).unwrap_or(json!({}));
                        if v.get("name").and_then(|x| x.as_str()).unwrap_or("").is_empty() {
                            (400, json!({"error": {"code": "invalid",
                                "message": "Nama provider wajib diisi."}}))
                        } else {
                            (202, json!({"ok": true, "id": "inj-123",
                                "status": "pending_confirmation",
                                "message": "Menunggu konfirmasi pengguna di dashboard NFPRouter."}))
                        }
                    }
                } else if first.starts_with("GET /api/inject/status") {
                    if !token_ok {
                        (401, json!({"error": {"code": "unauthorized",
                            "message": "Token inject tidak valid."}}))
                    } else {
                        let cur = st.lock().unwrap().clone();
                        if cur == "pending" {
                            (200, json!({"ok": true, "pending": "inj-123", "result": null}))
                        } else {
                            (200, json!({"ok": true, "pending": null,
                                "result": {"id": "inj-123", "status": cur}}))
                        }
                    }
                } else {
                    (404, json!({"error": {"code": "not_found", "message": "tidak dikenal"}}))
                };
                let text = payload.to_string();
                let resp = format!(
                    "HTTP/1.1 {} X\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    code,
                    text.len(),
                    text
                );
                let _ = s.write_all(resp.as_bytes());
            });
        }
    });
    Mock {
        base: format!("http://127.0.0.1:{}", port),
        status,
        last_body,
    }
}

fn token_file(content: Option<&str>) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "pag-test-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("inject-token.txt");
    if let Some(c) = content {
        std::fs::write(&path, c).unwrap();
    }
    path
}

fn payload() -> InjectPayload {
    InjectPayload {
        name: "OpenRouter (free models)".into(),
        base_url: "https://openrouter.ai/api/v1".into(),
        model: "openrouter/free".into(),
        api_type: "openai".into(),
        needs_key: true,
    }
}

#[test]
fn status_terhubung_dan_token() {
    let mock = start_mock();
    let tf = token_file(Some(TOKEN));
    let v = nfprouter_status(&mock.base, &tf);
    assert_eq!(v["connected"], json!(true));
    assert_eq!(v["version"], json!("1.0.0"));
    assert_eq!(v["token_present"], json!(true));
    let missing = token_file(None);
    let v2 = nfprouter_status(&mock.base, &missing);
    assert_eq!(v2["token_present"], json!(false));
}

#[test]
fn inject_token_benar_pending_lalu_accepted() {
    let mock = start_mock();
    let tf = token_file(Some(TOKEN));
    let id = send_inject(&mock.base, &tf, &payload()).unwrap();
    assert_eq!(id, "inj-123");
    // Body persis kontrak, tanpa API key.
    let body: Value = serde_json::from_str(&mock.last_body.lock().unwrap()).unwrap();
    assert_eq!(body["name"], json!("OpenRouter (free models)"));
    assert_eq!(body["base_url"], json!("https://openrouter.ai/api/v1"));
    assert_eq!(body["model"], json!("openrouter/free"));
    assert_eq!(body["api_type"], json!("openai"));
    assert_eq!(body["needs_key"], json!(true));
    assert!(body.get("api_key").is_none());
    assert_eq!(
        inject_status(&mock.base, &tf, &id).unwrap(),
        "pending"
    );
    *mock.status.lock().unwrap() = "accepted".into();
    assert_eq!(
        inject_status(&mock.base, &tf, &id).unwrap(),
        "accepted"
    );
    *mock.status.lock().unwrap() = "rejected".into();
    assert_eq!(
        inject_status(&mock.base, &tf, &id).unwrap(),
        "rejected"
    );
}

#[test]
fn inject_token_salah_dan_tidak_ada() {
    let mock = start_mock();
    let wrong = token_file(Some("token-salah-0123456789-0123456789-xyz"));
    assert_eq!(
        send_inject(&mock.base, &wrong, &payload()),
        Err(InjectError::Unauthorized)
    );
    let missing = token_file(None);
    assert_eq!(
        send_inject(&mock.base, &missing, &payload()),
        Err(InjectError::TokenNotFound)
    );
    let short = token_file(Some("pendek"));
    assert_eq!(
        send_inject(&mock.base, &short, &payload()),
        Err(InjectError::TokenNotFound)
    );
}

#[test]
fn nfprouter_mati() {
    // Port yang baru saja dilepas = tidak ada yang mendengarkan.
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    drop(listener);
    let base = format!("http://127.0.0.1:{}", port);
    let tf = token_file(Some(TOKEN));
    let v = nfprouter_status(&base, &tf);
    assert_eq!(v["connected"], json!(false));
    match send_inject(&base, &tf, &payload()) {
        Err(InjectError::NotRunning(_)) => {}
        other => panic!("harus NotRunning, dapat {:?}", other),
    }
}

#[test]
fn perintah_ui_inject_sampai_accepted() {
    let mock = start_mock();
    let tf = token_file(Some(TOKEN));
    let dir = std::env::temp_dir().join(format!("pag-app-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let app = App {
        dir: dir.clone(),
        data: Mutex::new(
            normalize(&serde_json::from_str::<Value>(include_str!("../src/snapshot.json")).unwrap())
                .unwrap(),
        ),
        source_label: Mutex::new("snapshot bundel".into()),
        state: Mutex::new(PersistState::default()),
        nfprouter_base: mock.base.clone(),
        inject_token_file: tf,
    };
    let snap = handle_command(&app, &json!({"cmd": "get_initial"}));
    assert_eq!(snap["stats"]["total"], json!(141));
    assert_eq!(snap["author"], json!("ADHYNFP"));

    let model = {
        let data = app.data.lock().unwrap();
        let e = data.entries.iter().find(|e| e.id == "openrouter-free").unwrap();
        e.api.as_ref().unwrap().model_ids[0].clone()
    };
    let r = handle_command(
        &app,
        &json!({"cmd": "inject", "id": "openrouter-free", "model": model, "api_type": "openai"}),
    );
    assert_eq!(r["ok"], json!(true));
    assert_eq!(r["status"], json!("pending"));
    assert!(r["message"].as_str().unwrap().contains("Menunggu konfirmasi di NFPRouter"));

    *mock.status.lock().unwrap() = "accepted".into();
    let r2 = handle_command(
        &app,
        &json!({"cmd": "inject_status", "inject_id": "inj-123", "entry_id": "openrouter-free"}),
    );
    assert_eq!(r2["status"], json!("accepted"));
    assert_eq!(r2["injected_ids"], json!(["openrouter-free"]));
    // Persisten ke state.json.
    let saved: Value =
        serde_json::from_str(&std::fs::read_to_string(dir.join("state.json")).unwrap()).unwrap();
    assert_eq!(saved["injected_ids"], json!(["openrouter-free"]));

    // Model karangan ditolak sebelum kirim.
    let r3 = handle_command(
        &app,
        &json!({"cmd": "inject", "id": "openrouter-free", "model": "ngarang", "api_type": "openai"}),
    );
    assert_eq!(r3["ok"], json!(false));
}
