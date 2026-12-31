//! Pencari AI Gratis untuk Windows — radar provider AI gratis.
//! Data live dari awesome-free-ai-coding, inject provider ke NFPRouter
//! lokal lewat penerima inject terproteksi token. Aplikasi ini tidak
//! pernah meminta, menyimpan, atau menampilkan API key provider;
//! konfirmasi + pengisian key terjadi di dashboard NFPRouter.
//! Author: ADHYNFP.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::Duration;

pub const APP_NAME: &str = "Pencari AI Gratis";
pub const AUTHOR: &str = "ADHYNFP";
pub const VERSION: &str = "1.0.0";
pub const DATA_URL: &str = "https://mvalentsev.github.io/awesome-free-ai-coding/index.json";
pub const NFPROUTER_BASE: &str = "http://127.0.0.1:20128";
const SNAPSHOT_JSON: &str = include_str!("snapshot.json");
pub const UI_HTML: &str = include_str!("ui.html");

// ---------- model data ----------

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ApiInfo {
    #[serde(default)]
    pub base_url: String,
    #[serde(default)]
    pub anthropic_base_url: String,
    #[serde(default)]
    pub key_url: String,
    #[serde(default)]
    pub auth: String,
    #[serde(default)]
    pub openai_compatible: bool,
    #[serde(default)]
    pub model_ids: Vec<String>,
    #[serde(default)]
    pub note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Entry {
    pub id: String,
    pub name: String,
    pub category: String,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub page: String,
    #[serde(default)]
    pub card_required: bool,
    #[serde(default)]
    pub offering: String,
    #[serde(default)]
    pub limits: String,
    #[serde(default)]
    pub free_part: String,
    #[serde(default)]
    pub no_account: bool,
    #[serde(default)]
    pub provisional: bool,
    #[serde(default)]
    pub first_seen: String,
    #[serde(default)]
    pub last_verified: String,
    #[serde(default)]
    pub models: Vec<String>,
    #[serde(default)]
    pub data_use: String,
    #[serde(default)]
    pub api: Option<ApiInfo>,
    // Turunan, dihitung saat normalisasi untuk UI.
    #[serde(default)]
    pub injectable: bool,
    #[serde(default)]
    pub inject_reason: String,
    #[serde(default)]
    pub has_openai: bool,
    #[serde(default)]
    pub has_anthropic: bool,
    #[serde(default)]
    pub needs_key: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DataSet {
    #[serde(default)]
    pub generated: String,
    #[serde(default)]
    pub entries: Vec<Entry>,
}

pub fn category_label(cat: &str) -> &'static str {
    match cat {
        "agent-cli" => "Agent",
        "api-free-tier" => "API",
        "trial" => "Trial",
        "aggregator" => "Aggregator",
        _ => "Lainnya",
    }
}

/// Normalisasi index.json mentah: buang archived, ratakan models
/// (string atau {family}) dan data_use (string atau {trains}),
/// hitung injectability persis aturan APK.
pub fn normalize(raw: &Value) -> Result<DataSet, String> {
    let entries_raw = raw
        .get("entries")
        .and_then(|v| v.as_array())
        .ok_or_else(|| "Format data tidak dikenal (entries tidak ada).".to_string())?;
    let mut entries = Vec::new();
    for e in entries_raw {
        if e.get("archived").and_then(|v| v.as_bool()).unwrap_or(false) {
            continue;
        }
        let s = |k: &str| e.get(k).and_then(|v| v.as_str()).unwrap_or("").to_string();
        let b = |k: &str| e.get(k).and_then(|v| v.as_bool()).unwrap_or(false);
        let mut models = Vec::new();
        if let Some(ms) = e.get("models").and_then(|v| v.as_array()) {
            for m in ms {
                if let Some(t) = m.as_str() {
                    if !t.is_empty() {
                        models.push(t.to_string());
                    }
                } else if let Some(f) = m.get("family").and_then(|v| v.as_str()) {
                    if !f.is_empty() {
                        models.push(f.to_string());
                    }
                }
            }
        }
        let data_use = match e.get("data_use") {
            Some(Value::String(t)) => t.clone(),
            Some(v) => v
                .get("trains")
                .and_then(|t| t.as_str())
                .unwrap_or("")
                .to_string(),
            None => String::new(),
        };
        let api = e.get("api").filter(|v| !v.is_null()).map(|a| {
            let sa = |k: &str| a.get(k).and_then(|v| v.as_str()).unwrap_or("").to_string();
            ApiInfo {
                base_url: sa("base_url"),
                anthropic_base_url: sa("anthropic_base_url"),
                key_url: sa("key_url"),
                auth: sa("auth"),
                openai_compatible: a
                    .get("openai_compatible")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false),
                model_ids: a
                    .get("model_ids")
                    .and_then(|v| v.as_array())
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|x| x.as_str().map(|t| t.to_string()))
                            .collect()
                    })
                    .unwrap_or_default(),
                note: sa("note"),
            }
        });
        let mut entry = Entry {
            id: s("id"),
            name: s("name"),
            category: s("category"),
            url: s("url"),
            page: s("page"),
            card_required: b("card_required"),
            offering: s("offering"),
            limits: s("limits"),
            free_part: s("free_part"),
            no_account: b("no_account"),
            provisional: b("provisional"),
            first_seen: s("first_seen"),
            last_verified: s("last_verified"),
            models,
            data_use,
            api,
            ..Default::default()
        };
        let chk = injectable(&entry);
        entry.injectable = chk.ok;
        entry.inject_reason = chk.reason;
        entry.has_openai = chk.has_openai;
        entry.has_anthropic = chk.has_anthropic;
        entry.needs_key = entry
            .api
            .as_ref()
            .map(|a| a.auth == "api-key")
            .unwrap_or(false);
        if !entry.id.is_empty() && !entry.name.is_empty() {
            entries.push(entry);
        }
    }
    if entries.is_empty() {
        return Err("Data kosong sesudah normalisasi.".into());
    }
    Ok(DataSet {
        generated: raw
            .get("generated")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        entries,
    })
}

#[derive(Debug, Clone, PartialEq)]
pub struct Injectable {
    pub ok: bool,
    pub reason: String,
    pub has_openai: bool,
    pub has_anthropic: bool,
}

/// Hanya provider yang data sumbernya menyediakan Base URL compatible
/// + ID model yang boleh di-inject. Tidak ada URL/model karangan.
pub fn injectable(e: &Entry) -> Injectable {
    let Some(api) = &e.api else {
        return Injectable {
            ok: false,
            reason: "Data sumber tidak mencantumkan Base URL API untuk provider ini.".into(),
            has_openai: false,
            has_anthropic: false,
        };
    };
    let has_openai = !api.base_url.is_empty() && api.openai_compatible;
    let has_anthropic = !api.anthropic_base_url.is_empty();
    if !has_openai && !has_anthropic {
        return Injectable {
            ok: false,
            reason: "Base URL di data tidak ditandai OpenAI/Anthropic-compatible.".into(),
            has_openai,
            has_anthropic,
        };
    }
    if api.model_ids.is_empty() {
        return Injectable {
            ok: false,
            reason: "Data sumber tidak mencantumkan ID model yang bisa dikirim ke NFPRouter."
                .into(),
            has_openai,
            has_anthropic,
        };
    }
    Injectable {
        ok: true,
        reason: String::new(),
        has_openai,
        has_anthropic,
    }
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct InjectPayload {
    pub name: String,
    pub base_url: String,
    pub model: String,
    pub api_type: String,
    pub needs_key: bool,
}

/// Payload persis kontrak penerima inject NFPRouter
/// (POST /api/inject/request). Tanpa API key, selalu.
pub fn build_inject_payload(
    e: &Entry,
    model: &str,
    api_type: Option<&str>,
) -> Result<InjectPayload, String> {
    let chk = injectable(e);
    if !chk.ok {
        return Err(chk.reason);
    }
    let api = e.api.as_ref().unwrap();
    let ty = match api_type {
        Some(t) if !t.is_empty() => t.to_ascii_lowercase(),
        _ => {
            if chk.has_openai {
                "openai".into()
            } else {
                "anthropic".into()
            }
        }
    };
    if ty == "openai" && !chk.has_openai {
        return Err("Provider ini tidak punya Base URL OpenAI-compatible di data.".into());
    }
    if ty == "anthropic" && !chk.has_anthropic {
        return Err("Provider ini tidak punya Base URL Anthropic-compatible di data.".into());
    }
    if ty != "openai" && ty != "anthropic" {
        return Err("Jenis API harus openai atau anthropic.".into());
    }
    if model.is_empty() || !api.model_ids.iter().any(|m| m == model) {
        return Err("Pilih model dari daftar model gratis provider ini dulu.".into());
    }
    Ok(InjectPayload {
        name: e.name.clone(),
        base_url: if ty == "anthropic" {
            api.anthropic_base_url.clone()
        } else {
            api.base_url.clone()
        },
        model: model.to_string(),
        api_type: ty,
        needs_key: api.auth == "api-key",
    })
}

// ---------- filter & urutan ----------

#[derive(Debug, Clone, Default, Deserialize)]
pub struct FilterOpts {
    #[serde(default)]
    pub query: String,
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub chips: Vec<String>,
    #[serde(default)]
    pub favorites_only: bool,
    #[serde(default)]
    pub new_only: bool,
    #[serde(default)]
    pub sort: String,
}

fn matches_chip(e: &Entry, chip: &str) -> bool {
    match chip {
        "permanen" => e.category != "trial",
        "trial" => e.category == "trial",
        "tanpa-kartu" => !e.card_required,
        "tanpa-akun" => {
            e.no_account
                || e.api
                    .as_ref()
                    .map(|a| a.auth == "none")
                    .unwrap_or(false)
        }
        "openai" => e.has_openai,
        "anthropic" => e.has_anthropic,
        "inject" => e.injectable,
        _ => true,
    }
}

/// Tanggal YYYY-MM-DD -> hari sejak epoch (algoritma civil), untuk
/// jendela "baru 14 hari" tanpa crate tanggal.
pub fn date_to_days(s: &str) -> Option<i64> {
    let mut it = s.split('-');
    let y: i64 = it.next()?.parse().ok()?;
    let m: i64 = it.next()?.parse().ok()?;
    let d: i64 = it.next()?.parse().ok()?;
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    let y_adj = if m <= 2 { y - 1 } else { y };
    let era = if y_adj >= 0 { y_adj } else { y_adj - 399 } / 400;
    let yoe = y_adj - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some(era * 146097 + doe - 719468)
}

pub fn is_new(e: &Entry, generated: &str, days: i64) -> bool {
    let (Some(fs), Some(gen)) = (date_to_days(&e.first_seen), date_to_days(generated)) else {
        return false;
    };
    fs >= gen - days
}

pub fn filter_entries<'a>(
    entries: &'a [Entry],
    generated: &str,
    favorites: &HashSet<String>,
    opts: &FilterOpts,
) -> Vec<&'a Entry> {
    let q = opts.query.trim().to_ascii_lowercase();
    let mut out: Vec<&Entry> = entries
        .iter()
        .filter(|e| {
            if !opts.category.is_empty()
                && opts.category != "semua"
                && e.category != opts.category
            {
                return false;
            }
            if opts.chips.iter().any(|c| !matches_chip(e, c)) {
                return false;
            }
            if opts.favorites_only && !favorites.contains(&e.id) {
                return false;
            }
            if opts.new_only && !is_new(e, generated, 14) {
                return false;
            }
            if !q.is_empty() {
                let hay = format!(
                    "{} {} {} {} {}",
                    e.name,
                    e.offering,
                    category_label(&e.category),
                    e.models.join(" "),
                    e.api
                        .as_ref()
                        .map(|a| a.model_ids.join(" "))
                        .unwrap_or_default()
                )
                .to_ascii_lowercase();
                if !hay.contains(&q) {
                    return false;
                }
            }
            true
        })
        .collect();
    match opts.sort.as_str() {
        "nama" => out.sort_by(|a, b| a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase())),
        "terbaru" => out.sort_by(|a, b| {
            b.first_seen
                .cmp(&a.first_seen)
                .then(a.name.cmp(&b.name))
        }),
        "terverifikasi" => out.sort_by(|a, b| {
            b.last_verified
                .cmp(&a.last_verified)
                .then(a.name.cmp(&b.name))
        }),
        // Rekomendasi: bisa inject dulu, tanpa kartu, terverifikasi terbaru.
        _ => out.sort_by(|a, b| {
            b.injectable
                .cmp(&a.injectable)
                .then(a.card_required.cmp(&b.card_required))
                .then(b.last_verified.cmp(&a.last_verified))
                .then(a.name.cmp(&b.name))
        }),
    }
    out
}

pub fn stats_json(data: &DataSet) -> Value {
    let mut cats = serde_json::Map::new();
    for k in ["agent-cli", "api-free-tier", "trial", "aggregator"] {
        cats.insert(
            k.into(),
            json!(data.entries.iter().filter(|e| e.category == k).count()),
        );
    }
    json!({
        "total": data.entries.len(),
        "generated": data.generated,
        "categories": cats,
        "injectable": data.entries.iter().filter(|e| e.injectable).count(),
        "no_card": data.entries.iter().filter(|e| !e.card_required).count(),
        "no_account": data.entries.iter().filter(|e| matches_chip(e, "tanpa-akun")).count(),
        "new_14d": data.entries.iter().filter(|e| is_new(e, &data.generated, 14)).count(),
    })
}

// ---------- penyimpanan lokal ----------

pub fn app_data_dir() -> PathBuf {
    if let Ok(d) = std::env::var("PENCARI_AI_DATA_DIR") {
        if !d.is_empty() {
            return PathBuf::from(d);
        }
    }
    if let Some(appdata) = std::env::var_os("APPDATA") {
        return PathBuf::from(appdata).join("PencariAIGratis");
    }
    if let Some(home) = std::env::var_os("HOME") {
        return PathBuf::from(home).join(".config").join("pencari-ai-gratis");
    }
    PathBuf::from(".pencari-ai-gratis")
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PersistState {
    #[serde(default)]
    pub favorites: Vec<String>,
    #[serde(default = "default_theme")]
    pub theme: String,
    #[serde(default)]
    pub injected_ids: Vec<String>,
}

fn default_theme() -> String {
    "light".into()
}

pub struct App {
    pub dir: PathBuf,
    pub data: Mutex<DataSet>,
    pub source_label: Mutex<String>,
    pub state: Mutex<PersistState>,
    pub nfprouter_base: String,
    pub inject_token_file: PathBuf,
}

impl App {
    pub fn new() -> App {
        let dir = app_data_dir();
        let _ = std::fs::create_dir_all(&dir);
        let state: PersistState = std::fs::read_to_string(dir.join("state.json"))
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default();
        // Cache offline dulu, snapshot bundel bila cache tidak ada/rusak.
        let (data, label) = match std::fs::read_to_string(dir.join("cache.json"))
            .ok()
            .and_then(|t| serde_json::from_str::<Value>(&t).ok())
            .and_then(|v| normalize(&v).ok())
        {
            Some(d) => (d, "cache offline".to_string()),
            None => {
                let raw: Value = serde_json::from_str(SNAPSHOT_JSON).unwrap_or(json!({}));
                (
                    normalize(&raw).unwrap_or_default(),
                    "snapshot bundel".to_string(),
                )
            }
        };
        let nfprouter_base = std::env::var("PENCARI_AI_NFPROUTER_BASE")
            .ok()
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| NFPROUTER_BASE.to_string());
        let inject_token_file = std::env::var("PENCARI_AI_INJECT_TOKEN_FILE")
            .ok()
            .filter(|s| !s.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(default_inject_token_file);
        App {
            dir,
            data: Mutex::new(data),
            source_label: Mutex::new(label),
            state: Mutex::new(state),
            nfprouter_base,
            inject_token_file,
        }
    }

    fn save_state(&self) {
        let st = self.state.lock().unwrap();
        if let Ok(text) = serde_json::to_string_pretty(&*st) {
            let tmp = self.dir.join("state.json.tmp");
            if std::fs::write(&tmp, text).is_ok() {
                let _ = std::fs::rename(&tmp, self.dir.join("state.json"));
            }
        }
    }

    /// Ambil data live, validasi, simpan cache atomik. Gagal = data
    /// lama tetap dipakai, pesan jujur dikembalikan.
    pub fn refresh(&self) -> Result<Value, String> {
        let agent = ureq::AgentBuilder::new()
            .timeout(Duration::from_secs(25))
            .build();
        let resp = agent
            .get(DATA_URL)
            .set("User-Agent", "PencariAIGratis/1.0.0 (ADHYNFP)")
            .call()
            .map_err(|e| format!("Gagal mengambil data live: {}", short_err(&e)))?;
        let text = resp
            .into_string()
            .map_err(|e| format!("Data live gagal dibaca: {}", e))?;
        let raw: Value =
            serde_json::from_str(&text).map_err(|e| format!("Data live bukan JSON sah: {}", e))?;
        let data = normalize(&raw)?;
        let tmp = self.dir.join("cache.json.tmp");
        if std::fs::write(&tmp, &text).is_ok() {
            let _ = std::fs::rename(&tmp, self.dir.join("cache.json"));
        }
        let stats = stats_json(&data);
        *self.data.lock().unwrap() = data;
        *self.source_label.lock().unwrap() = "data live".into();
        Ok(stats)
    }

    fn favorites_set(&self) -> HashSet<String> {
        self.state
            .lock()
            .unwrap()
            .favorites
            .iter()
            .cloned()
            .collect()
    }

    pub fn snapshot_json(&self) -> Value {
        let data = self.data.lock().unwrap();
        let st = self.state.lock().unwrap();
        json!({
            "ok": true,
            "app": APP_NAME, "author": AUTHOR, "version": VERSION,
            "generated": data.generated,
            "source_label": self.source_label.lock().unwrap().clone(),
            "stats": stats_json(&data),
            "entries": data.entries,
            "favorites": st.favorites,
            "injected_ids": st.injected_ids,
            "theme": st.theme,
        })
    }
}

fn short_err(e: &ureq::Error) -> String {
    match e {
        ureq::Error::Status(code, _) => format!("HTTP {}", code),
        ureq::Error::Transport(t) => t.to_string(),
    }
}

pub fn default_inject_token_file() -> PathBuf {
    if let Some(appdata) = std::env::var_os("APPDATA") {
        return PathBuf::from(appdata).join("NFPRouter").join("inject-token.txt");
    }
    if let Some(home) = std::env::var_os("HOME") {
        return PathBuf::from(home)
            .join(".config")
            .join("nfprouter")
            .join("inject-token.txt");
    }
    PathBuf::from("inject-token.txt")
}

// ---------- klien NFPRouter ----------

#[derive(Debug, Clone, PartialEq)]
pub enum InjectError {
    TokenNotFound,
    NotRunning(String),
    Unauthorized,
    Invalid(String),
}

impl InjectError {
    pub fn code(&self) -> &'static str {
        match self {
            InjectError::TokenNotFound => "token_not_found",
            InjectError::NotRunning(_) => "not_running",
            InjectError::Unauthorized => "unauthorized",
            InjectError::Invalid(_) => "invalid",
        }
    }
    pub fn message(&self) -> String {
        match self {
            InjectError::TokenNotFound => {
                "Token inject NFPRouter tidak ditemukan. Jalankan NFPRouter sekali dulu, lalu coba lagi."
                    .into()
            }
            InjectError::NotRunning(d) => {
                format!("NFPRouter belum jalan di 127.0.0.1:20128. Jalankan NFPRouter dulu ya. ({})", d)
            }
            InjectError::Unauthorized => {
                "Token inject ditolak NFPRouter. Restart NFPRouter lalu coba lagi.".into()
            }
            InjectError::Invalid(m) => m.clone(),
        }
    }
}

fn read_inject_token(path: &PathBuf) -> Result<String, InjectError> {
    let raw = std::fs::read_to_string(path).map_err(|_| InjectError::TokenNotFound)?;
    let token = raw.trim().to_string();
    if token.len() < 32 {
        return Err(InjectError::TokenNotFound);
    }
    Ok(token)
}

fn local_agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(2))
        .timeout(Duration::from_secs(6))
        .build()
}

/// Status koneksi NFPRouter: GET /health (tanpa token) + keberadaan
/// file token inject. Tidak membaca isi token untuk status.
pub fn nfprouter_status(base: &str, token_file: &PathBuf) -> Value {
    let token_present = std::fs::read_to_string(token_file)
        .map(|t| t.trim().len() >= 32)
        .unwrap_or(false);
    match local_agent().get(&format!("{}/health", base)).call() {
        Ok(resp) => {
            let v: Value = resp.into_json().unwrap_or(json!({}));
            let is_nfp = v.get("service").and_then(|s| s.as_str()) == Some("nfprouter")
                || v.get("ok").and_then(|b| b.as_bool()).unwrap_or(false);
            json!({
                "connected": is_nfp,
                "version": v.get("version").cloned().unwrap_or(json!("")),
                "token_present": token_present,
                "endpoint": "127.0.0.1:20128",
            })
        }
        Err(_) => json!({
            "connected": false, "version": "",
            "token_present": token_present,
            "endpoint": "127.0.0.1:20128",
        }),
    }
}

/// Kirim permintaan inject. Sukses = 202 pending_confirmation dari
/// NFPRouter; belum tersimpan sampai pengguna konfirmasi di sana.
pub fn send_inject(
    base: &str,
    token_file: &PathBuf,
    payload: &InjectPayload,
) -> Result<String, InjectError> {
    let token = read_inject_token(token_file)?;
    let body = json!({
        "name": payload.name, "base_url": payload.base_url,
        "model": payload.model, "api_type": payload.api_type,
        "needs_key": payload.needs_key,
    });
    match local_agent()
        .post(&format!("{}/api/inject/request", base))
        .set("X-Inject-Token", &token)
        .set("Content-Type", "application/json")
        .send_json(body)
    {
        Ok(resp) => {
            let v: Value = resp.into_json().unwrap_or(json!({}));
            let id = v
                .get("id")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string();
            if id.is_empty() {
                return Err(InjectError::Invalid(
                    "NFPRouter membalas tanpa ID inject.".into(),
                ));
            }
            Ok(id)
        }
        Err(ureq::Error::Status(401, _)) => Err(InjectError::Unauthorized),
        Err(ureq::Error::Status(code, resp)) => {
            let v: Value = resp.into_json().unwrap_or(json!({}));
            let msg = v
                .pointer("/error/message")
                .and_then(|m| m.as_str())
                .unwrap_or("Permintaan inject ditolak NFPRouter.")
                .to_string();
            Err(InjectError::Invalid(format!("{} (HTTP {})", msg, code)))
        }
        Err(ureq::Error::Transport(t)) => Err(InjectError::NotRunning(t.to_string())),
    }
}

/// Status balik inject: "pending" | "accepted" | "rejected" | "unknown".
pub fn inject_status(base: &str, token_file: &PathBuf, inject_id: &str) -> Result<String, InjectError> {
    let token = read_inject_token(token_file)?;
    match local_agent()
        .get(&format!("{}/api/inject/status", base))
        .set("X-Inject-Token", &token)
        .call()
    {
        Ok(resp) => {
            let v: Value = resp.into_json().unwrap_or(json!({}));
            if let Some(result) = v.get("result") {
                if result.get("id").and_then(|x| x.as_str()) == Some(inject_id) {
                    return Ok(result
                        .get("status")
                        .and_then(|s| s.as_str())
                        .unwrap_or("unknown")
                        .to_string());
                }
            }
            if v.get("pending").and_then(|x| x.as_str()) == Some(inject_id) {
                return Ok("pending".into());
            }
            Ok("unknown".into())
        }
        Err(ureq::Error::Status(401, _)) => Err(InjectError::Unauthorized),
        Err(ureq::Error::Status(code, _)) => {
            Err(InjectError::Invalid(format!("Status inject gagal dibaca (HTTP {}).", code)))
        }
        Err(ureq::Error::Transport(t)) => Err(InjectError::NotRunning(t.to_string())),
    }
}

// ---------- buka URL / jalankan NFPRouter ----------

pub fn open_url(url: &str) -> Result<(), String> {
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return Err("URL tidak sah.".into());
    }
    #[cfg(windows)]
    {
        use std::ffi::OsStr;
        use std::os::windows::ffi::OsStrExt;
        use windows_sys::Win32::UI::Shell::ShellExecuteW;
        use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
        let wide = |s: &str| -> Vec<u16> {
            OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
        };
        let op = wide("open");
        let file = wide(url);
        let rc = unsafe {
            ShellExecuteW(
                std::ptr::null_mut(),
                op.as_ptr(),
                file.as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                SW_SHOWNORMAL,
            )
        };
        if (rc as isize) > 32 {
            Ok(())
        } else {
            Err("Browser gagal dibuka.".into())
        }
    }
    #[cfg(not(windows))]
    {
        std::process::Command::new("xdg-open")
            .arg(url)
            .spawn()
            .map(|_| ())
            .map_err(|e| e.to_string())
    }
}

/// Coba jalankan NFPRouter.exe yang berada di folder yang sama dengan
/// Pencari AI Gratis.exe. Mengembalikan true bila berhasil dimulai.
pub fn launch_nfprouter_beside() -> bool {
    let Ok(exe) = std::env::current_exe() else {
        return false;
    };
    let Some(dir) = exe.parent() else {
        return false;
    };
    for name in ["NFPRouter-v1.0.0.exe", "NFPRouter.exe"] {
        let candidate = dir.join(name);
        if candidate.is_file() {
            return std::process::Command::new(&candidate).spawn().is_ok();
        }
    }
    false
}

// ---------- perintah UI (IPC) ----------

pub fn handle_command(app: &App, req: &Value) -> Value {
    let cmd = req.get("cmd").and_then(|v| v.as_str()).unwrap_or("");
    match cmd {
        "get_initial" => app.snapshot_json(),
        "refresh" => match app.refresh() {
            Ok(_) => app.snapshot_json(),
            Err(msg) => {
                let mut snap = app.snapshot_json();
                snap["refresh_error"] = json!(msg);
                snap
            }
        },
        "filter" => {
            let opts: FilterOpts =
                serde_json::from_value(req.get("opts").cloned().unwrap_or(json!({})))
                    .unwrap_or_default();
            let data = app.data.lock().unwrap();
            let favs = app.favorites_set();
            let ids: Vec<&str> = filter_entries(&data.entries, &data.generated, &favs, &opts)
                .iter()
                .map(|e| e.id.as_str())
                .collect();
            json!({"ok": true, "ids": ids, "count": ids.len()})
        }
        "set_favorite" => {
            let id = req.get("id").and_then(|v| v.as_str()).unwrap_or("");
            let on = req.get("on").and_then(|v| v.as_bool()).unwrap_or(false);
            {
                let mut st = app.state.lock().unwrap();
                st.favorites.retain(|f| f != id);
                if on && !id.is_empty() {
                    st.favorites.push(id.to_string());
                }
            }
            app.save_state();
            json!({"ok": true, "favorites": app.state.lock().unwrap().favorites})
        }
        "set_theme" => {
            let theme = req.get("theme").and_then(|v| v.as_str()).unwrap_or("light");
            app.state.lock().unwrap().theme =
                if theme == "dark" { "dark".into() } else { "light".into() };
            app.save_state();
            json!({"ok": true})
        }
        "nfprouter_status" => {
            let mut v = nfprouter_status(&app.nfprouter_base, &app.inject_token_file);
            v["ok"] = json!(true);
            v
        }
        "launch_nfprouter" => json!({"ok": true, "launched": launch_nfprouter_beside()}),
        "inject" => {
            let id = req.get("id").and_then(|v| v.as_str()).unwrap_or("");
            let model = req.get("model").and_then(|v| v.as_str()).unwrap_or("");
            let api_type = req.get("api_type").and_then(|v| v.as_str());
            let payload = {
                let data = app.data.lock().unwrap();
                let Some(entry) = data.entries.iter().find(|e| e.id == id) else {
                    return json!({"ok": false, "code": "not_found",
                                  "message": "Provider tidak ditemukan di data."});
                };
                match build_inject_payload(entry, model, api_type) {
                    Ok(p) => p,
                    Err(msg) => return json!({"ok": false, "code": "invalid", "message": msg}),
                }
            };
            match send_inject(&app.nfprouter_base, &app.inject_token_file, &payload) {
                Ok(inject_id) => json!({
                    "ok": true, "inject_id": inject_id, "status": "pending",
                    "message": "Terkirim. Menunggu konfirmasi di NFPRouter — buka dashboard NFPRouter dari ikon tray, periksa isian, isi API key bila diminta, lalu konfirmasi di sana."
                }),
                Err(e) => json!({"ok": false, "code": e.code(), "message": e.message()}),
            }
        }
        "inject_status" => {
            let inject_id = req.get("inject_id").and_then(|v| v.as_str()).unwrap_or("");
            let entry_id = req.get("entry_id").and_then(|v| v.as_str()).unwrap_or("");
            match inject_status(&app.nfprouter_base, &app.inject_token_file, inject_id) {
                Ok(status) => {
                    if status == "accepted" && !entry_id.is_empty() {
                        {
                            let mut st = app.state.lock().unwrap();
                            if !st.injected_ids.iter().any(|x| x == entry_id) {
                                st.injected_ids.push(entry_id.to_string());
                            }
                        }
                        app.save_state();
                    }
                    json!({"ok": true, "status": status,
                           "injected_ids": app.state.lock().unwrap().injected_ids})
                }
                Err(e) => json!({"ok": false, "code": e.code(), "message": e.message()}),
            }
        }
        "open_url" => {
            let url = req.get("url").and_then(|v| v.as_str()).unwrap_or("");
            match open_url(url) {
                Ok(()) => json!({"ok": true}),
                Err(msg) => json!({"ok": false, "message": msg}),
            }
        }
        "about" => json!({
            "ok": true, "app": APP_NAME, "author": AUTHOR, "version": VERSION,
            "data_dir": app.dir.to_string_lossy(),
        }),
        _ => json!({"ok": false, "message": "Perintah tidak dikenal."}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snapshot() -> DataSet {
        let raw: Value = serde_json::from_str(SNAPSHOT_JSON).unwrap();
        normalize(&raw).unwrap()
    }

    #[test]
    fn snapshot_counts() {
        let d = snapshot();
        assert_eq!(d.generated, "2026-12-31");
        assert_eq!(d.entries.len(), 141);
        let count = |c: &str| d.entries.iter().filter(|e| e.category == c).count();
        assert_eq!(count("agent-cli"), 36);
        assert_eq!(count("api-free-tier"), 45);
        assert_eq!(count("trial"), 30);
        assert_eq!(count("aggregator"), 30);
        assert_eq!(d.entries.iter().filter(|e| e.injectable).count(), 91);
    }

    #[test]
    fn payload_contract_no_key() {
        let d = snapshot();
        let or = d.entries.iter().find(|e| e.id == "openrouter-free").unwrap();
        let p = build_inject_payload(or, &or.api.as_ref().unwrap().model_ids[0], Some("openai"))
            .unwrap();
        assert_eq!(p.base_url, "https://openrouter.ai/api/v1");
        assert_eq!(p.api_type, "openai");
        assert!(p.needs_key);
        let v = serde_json::to_value(&p).unwrap();
        assert!(v.get("api_key").is_none() && v.get("key").is_none());
        let pa = build_inject_payload(or, &or.api.as_ref().unwrap().model_ids[0], Some("anthropic"))
            .unwrap();
        assert_eq!(pa.base_url, or.api.as_ref().unwrap().anthropic_base_url);
        assert!(build_inject_payload(or, "model-ngarang", Some("openai")).is_err());
    }

    #[test]
    fn non_injectable_has_reason() {
        let d = snapshot();
        let no_api = d.entries.iter().find(|e| e.api.is_none()).unwrap();
        assert!(!no_api.injectable);
        assert!(no_api.inject_reason.contains("Base URL"));
        assert!(build_inject_payload(no_api, "x", None).is_err());
        let keyless = d
            .entries
            .iter()
            .find(|e| e.injectable && !e.needs_key)
            .unwrap();
        let p = build_inject_payload(
            keyless,
            &keyless.api.as_ref().unwrap().model_ids[0],
            None,
        )
        .unwrap();
        assert!(!p.needs_key);
    }

    #[test]
    fn filters_and_sort() {
        let d = snapshot();
        let favs: HashSet<String> = ["openrouter-free".to_string()].into_iter().collect();
        let q = FilterOpts { query: "openrouter".into(), ..Default::default() };
        assert!(filter_entries(&d.entries, &d.generated, &favs, &q)
            .iter()
            .any(|e| e.id == "openrouter-free"));
        let none = FilterOpts { query: "zzz-tidak-ada".into(), ..Default::default() };
        assert!(filter_entries(&d.entries, &d.generated, &favs, &none).is_empty());
        let trial = FilterOpts { category: "trial".into(), ..Default::default() };
        assert!(filter_entries(&d.entries, &d.generated, &favs, &trial)
            .iter()
            .all(|e| e.category == "trial"));
        let chips = FilterOpts {
            chips: vec!["tanpa-kartu".into(), "inject".into()],
            ..Default::default()
        };
        assert!(filter_entries(&d.entries, &d.generated, &favs, &chips)
            .iter()
            .all(|e| !e.card_required && e.injectable));
        let fav_only = FilterOpts { favorites_only: true, ..Default::default() };
        assert_eq!(
            filter_entries(&d.entries, &d.generated, &favs, &fav_only).len(),
            1
        );
        let baru = FilterOpts { new_only: true, ..Default::default() };
        let baru = filter_entries(&d.entries, &d.generated, &favs, &baru);
        assert!(!baru.is_empty());
        assert!(baru.iter().all(|e| is_new(e, &d.generated, 14)));
        // Urutan rekomendasi: injectable di depan.
        let all = filter_entries(&d.entries, &d.generated, &favs, &FilterOpts::default());
        assert!(all[0].injectable);
        let nama = FilterOpts { sort: "nama".into(), ..Default::default() };
        let nama = filter_entries(&d.entries, &d.generated, &favs, &nama);
        assert!(nama.windows(2).all(|w| {
            w[0].name.to_ascii_lowercase() <= w[1].name.to_ascii_lowercase()
        }));
    }

    #[test]
    fn date_math() {
        assert_eq!(date_to_days("1970-01-01"), Some(0));
        assert_eq!(date_to_days("2026-12-31").unwrap() - date_to_days("2026-12-17").unwrap(), 14);
        assert_eq!(date_to_days("bukan-tanggal"), None);
    }

    #[test]
    fn archived_and_shapes_normalized() {
        let raw = json!({"generated": "2026-12-31", "entries": [
            {"id": "a", "name": "A", "category": "trial", "archived": true},
            {"id": "b", "name": "B", "category": "aggregator",
             "models": [{"family": "glm"}, "llama"],
             "data_use": {"trains": "yes"},
             "api": {"base_url": "https://x.example/v1", "auth": "none",
                     "openai_compatible": true, "model_ids": ["m1"]}}
        ]});
        let d = normalize(&raw).unwrap();
        assert_eq!(d.entries.len(), 1);
        assert_eq!(d.entries[0].models, vec!["glm", "llama"]);
        assert_eq!(d.entries[0].data_use, "yes");
        assert!(d.entries[0].injectable && !d.entries[0].needs_key);
    }
}
