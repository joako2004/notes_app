/// spike temporal, borrar en la Fase 3
///
/// Supabase sync spike: config on disk, session token and pull cursor in memory.
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use reqwest::{Client, Url};
use rustls::{ClientConfig, RootCertStore};
use serde::{Deserialize, Serialize};
use tauri::Manager;
use webpki_roots::TLS_SERVER_ROOTS;

const CONFIG_FILE: &str = "supabase_config.json";
const REQUEST_TIMEOUT_SECS: u64 = 10;

#[derive(Serialize, Deserialize, Clone, Default)]
struct Config {
    url: String,
    apikey: String,
}

#[derive(Default)]
struct StateInner {
    config: Option<Config>,
    token: Option<String>,
    cursor: Option<(String, String)>,
}

pub struct SyncState {
    inner: Mutex<StateInner>,
    client: Client,
}

impl SyncState {
    pub fn new() -> Result<Self, String> {
        let root_store = RootCertStore {
            roots: TLS_SERVER_ROOTS.to_vec(),
        };
        let tls_config = ClientConfig::builder()
            .with_root_certificates(root_store)
            .with_no_client_auth();
        let client = Client::builder()
            .timeout(Duration::from_secs(REQUEST_TIMEOUT_SECS))
            .use_preconfigured_tls(tls_config)
            .build()
            .map_err(|error| format!("client build error: {}", error.without_url()))?;

        Ok(Self {
            inner: Mutex::new(StateInner::default()),
            client,
        })
    }
}

fn lock_inner(state: &SyncState) -> Result<std::sync::MutexGuard<'_, StateInner>, String> {
    state
        .inner
        .lock()
        .map_err(|_| "sync state lock poisoned".to_string())
}

fn config_path(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|error| format!("data dir error: {}", error))?;
    Ok(dir.join(CONFIG_FILE))
}

fn config_for(state: &SyncState, app: &tauri::AppHandle) -> Result<Config, String> {
    {
        let guard = lock_inner(state)?;
        if let Some(config) = guard.config.as_ref() {
            return Ok(config.clone());
        }
    }

    let path = config_path(app)?;
    if !path.exists() {
        return Err("no hay configuración guardada".to_string());
    }

    let text =
        std::fs::read_to_string(&path).map_err(|error| format!("config read error: {}", error))?;
    let config: Config =
        serde_json::from_str(&text).map_err(|error| format!("config parse error: {}", error))?;

    let mut guard = lock_inner(state)?;
    guard.config = Some(config.clone());
    Ok(config)
}

fn token_for(state: &SyncState) -> Result<String, String> {
    let guard = lock_inner(state)?;
    match guard.token.as_ref() {
        Some(token) => Ok(token.clone()),
        None => Err("no hay sesión iniciada".to_string()),
    }
}

fn cursor_for(state: &SyncState) -> Result<Option<(String, String)>, String> {
    let guard = lock_inner(state)?;
    Ok(guard.cursor.clone())
}

fn endpoint(base: &str, path: &str) -> String {
    format!(
        "{}/{}",
        base.trim_end_matches('/'),
        path.trim_start_matches('/')
    )
}

fn truncate_body(body: &str) -> String {
    const LIMIT: usize = 200;
    if body.chars().count() <= LIMIT {
        return body.to_string();
    }
    let mut truncated: String = body.chars().take(LIMIT - 3).collect();
    truncated.push_str("...");
    truncated
}

async fn log_http_error(label: &str, response: reqwest::Response) -> String {
    let status = response.status();
    let body = match response.text().await {
        Ok(text) => truncate_body(&text),
        Err(error) => format!("<body read error: {}>", error.without_url()),
    };
    println!(
        "SYNCSPIKE rust: {} error status={} body={}",
        label,
        status.as_u16(),
        body
    );
    format!("{} error status={}", label, status.as_u16())
}

#[tauri::command]
pub async fn sync_spike_save_config(
    app: tauri::AppHandle,
    state: tauri::State<'_, SyncState>,
    url: String,
    key: String,
) -> Result<(), String> {
    if !url.starts_with("https://") {
        return Err("la URL debe empezar con https://".to_string());
    }

    let parsed = Url::parse(&url).map_err(|error| format!("invalid url: {}", error))?;
    let host = match parsed.host_str() {
        Some(host) => host.to_string(),
        None => return Err("la URL no tiene host".to_string()),
    };

    let config = Config { url, apikey: key };

    let path = config_path(&app)?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|error| format!("data dir create error: {}", error))?;
    }
    let json = serde_json::to_string_pretty(&config)
        .map_err(|error| format!("config serialize error: {}", error))?;
    std::fs::write(&path, json).map_err(|error| format!("config write error: {}", error))?;

    {
        let mut guard = lock_inner(state.inner())?;
        guard.config = Some(config);
    }

    println!("SYNCSPIKE rust: config saved host={}", host);
    Ok(())
}

#[derive(Deserialize)]
struct LoginResponse {
    access_token: String,
}

#[tauri::command]
pub async fn sync_spike_login(
    app: tauri::AppHandle,
    state: tauri::State<'_, SyncState>,
    email: String,
    password: String,
) -> Result<(), String> {
    let config = config_for(state.inner(), &app)?;
    let client = state.inner().client.clone();

    let response = client
        .post(endpoint(&config.url, "auth/v1/token"))
        .query(&[("grant_type", "password")])
        .header("apikey", &config.apikey)
        .json(&serde_json::json!({
            "email": email,
            "password": password,
        }))
        .send()
        .await
        .map_err(|error| {
            let detail = error.without_url().to_string();
            println!(
                "SYNCSPIKE rust: login request error body={}",
                truncate_body(&detail)
            );
            format!("login request error: {}", detail)
        })?;

    let status = response.status();
    if !status.is_success() {
        return Err(log_http_error("login", response).await);
    }

    let login: LoginResponse = response
        .json()
        .await
        .map_err(|error| format!("login response error: {}", error.without_url()))?;

    {
        let mut guard = lock_inner(state.inner())?;
        guard.token = Some(login.access_token);
    }

    println!("SYNCSPIKE rust: login ok");
    Ok(())
}

#[tauri::command]
pub async fn sync_spike_push(
    app: tauri::AppHandle,
    state: tauri::State<'_, SyncState>,
) -> Result<String, String> {
    let config = config_for(state.inner(), &app)?;
    let token = token_for(state.inner())?;

    let os_arch = format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH);
    let now_secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| format!("clock error: {}", error))?
        .as_secs() as i64;
    let id = uuid::Uuid::new_v4().to_string();

    let body = serde_json::json!({
        "id": id,
        "title": format!("spike {}", os_arch),
        "body": format!("sync spike at {}", now_secs),
        "updated_at": now_secs,
        "deleted_at": null,
        "device_id": os_arch,
    });

    let response = state
        .inner()
        .client
        .post(endpoint(&config.url, "rest/v1/sync_notes"))
        .header("apikey", &config.apikey)
        .bearer_auth(&token)
        .header("Prefer", "resolution=merge-duplicates")
        .json(&body)
        .send()
        .await
        .map_err(|error| {
            let detail = error.without_url().to_string();
            println!(
                "SYNCSPIKE rust: push request error body={}",
                truncate_body(&detail)
            );
            format!("push request error: {}", detail)
        })?;

    let status = response.status();
    if !status.is_success() {
        return Err(log_http_error("push", response).await);
    }

    println!(
        "SYNCSPIKE rust: push ok id={} status={}",
        id,
        status.as_u16()
    );
    Ok(id)
}

#[derive(Deserialize)]
struct PullRow {
    id: String,
    title: Option<String>,
    device_id: Option<String>,
    deleted_at: Option<i64>,
    server_updated_at: String,
}

#[tauri::command]
pub async fn sync_spike_pull(
    app: tauri::AppHandle,
    state: tauri::State<'_, SyncState>,
) -> Result<(usize, Vec<(String, String, String, Option<i64>)>), String> {
    let config = config_for(state.inner(), &app)?;
    let token = token_for(state.inner())?;
    let cursor = cursor_for(state.inner())?;

    let mut params: Vec<(&str, String)> = vec![
        (
            "select",
            "id,title,device_id,deleted_at,server_updated_at".to_string(),
        ),
        ("order", "server_updated_at.asc,id.asc".to_string()),
    ];

    if let Some((server_updated_at, id)) = cursor.as_ref() {
        params.push((
            "or",
            format!(
                "(server_updated_at.gt.{},and(server_updated_at.eq.{},id.gt.{}))",
                server_updated_at, server_updated_at, id
            ),
        ));
    }

    let response = state
        .inner()
        .client
        .get(endpoint(&config.url, "rest/v1/sync_notes"))
        .query(&params)
        .header("apikey", &config.apikey)
        .bearer_auth(&token)
        .send()
        .await
        .map_err(|error| {
            let detail = error.without_url().to_string();
            println!(
                "SYNCSPIKE rust: pull request error body={}",
                truncate_body(&detail)
            );
            format!("pull request error: {}", detail)
        })?;

    let status = response.status();
    if !status.is_success() {
        return Err(log_http_error("pull", response).await);
    }

    let rows: Vec<PullRow> = response
        .json()
        .await
        .map_err(|error| format!("pull response error: {}", error.without_url()))?;

    let count = rows.len();
    let mut result = Vec::with_capacity(count);
    let mut last_cursor: Option<(String, String)> = None;

    for row in &rows {
        let title = match row.title.as_ref() {
            Some(title) => title.clone(),
            None => String::new(),
        };
        let device_id = match row.device_id.as_ref() {
            Some(device_id) => device_id.clone(),
            None => String::new(),
        };
        result.push((row.id.clone(), title, device_id, row.deleted_at));
        last_cursor = Some((row.server_updated_at.clone(), row.id.clone()));
    }

    if let Some(cursor) = last_cursor.as_ref() {
        let mut guard = lock_inner(state.inner())?;
        guard.cursor = Some(cursor.clone());
    }

    match last_cursor.as_ref() {
        Some((server_updated_at, id)) => println!(
            "SYNCSPIKE rust: pull count={} cursor={},{}",
            count, server_updated_at, id
        ),
        None => match cursor.as_ref() {
            Some((server_updated_at, id)) => println!(
                "SYNCSPIKE rust: pull count={} cursor={},{}",
                count, server_updated_at, id
            ),
            None => println!("SYNCSPIKE rust: pull count={} cursor=none", count),
        },
    }

    Ok((count, result))
}
