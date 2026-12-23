/// spike temporal: Google Calendar (escritorio), borrar o evolucionar en la Fase 3
///
/// OAuth Desktop loopback + PKCE S256, lectura completa, alta de evento y sync incremental.
/// Tokens y syncToken solo en memoria; client_id/client_secret en gcal_config.json.
#[cfg(desktop)]
use std::io::{Read, Write};
#[cfg(desktop)]
use std::net::{TcpListener, TcpStream};
#[cfg(desktop)]
use std::path::PathBuf;
#[cfg(desktop)]
use std::sync::Mutex;
#[cfg(desktop)]
use std::time::{Duration, Instant, UNIX_EPOCH};

use serde::Serialize;

#[cfg(desktop)]
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
#[cfg(desktop)]
use base64::Engine as _;
#[cfg(desktop)]
use reqwest::{Client, Url};
#[cfg(desktop)]
use rustls::{ClientConfig, RootCertStore};
#[cfg(desktop)]
use serde::Deserialize;
#[cfg(desktop)]
use sha2::{Digest, Sha256};
#[cfg(desktop)]
use tauri::Manager;
#[cfg(desktop)]
use tauri_plugin_opener::OpenerExt;
#[cfg(desktop)]
use webpki_roots::TLS_SERVER_ROOTS;

#[cfg(desktop)]
const CONFIG_FILE: &str = "gcal_config.json";
#[cfg(desktop)]
const REQUEST_TIMEOUT_SECS: u64 = 10;
#[cfg(desktop)]
const LOGIN_TIMEOUT_SECS: u64 = 120;
#[cfg(desktop)]
const CALENDAR_SCOPE: &str = "https://www.googleapis.com/auth/calendar.events";
#[cfg(desktop)]
const AUTH_ENDPOINT: &str = "https://accounts.google.com/o/oauth2/v2/auth";
#[cfg(desktop)]
const TOKEN_ENDPOINT: &str = "https://oauth2.googleapis.com/token";
#[cfg(desktop)]
const CALENDAR_API_BASE: &str = "https://www.googleapis.com/calendar/v3";
#[cfg(desktop)]
const SYNC_LOOKBACK_SECS: i64 = 30 * 24 * 60 * 60;
#[cfg(desktop)]
const TOKEN_REFRESH_MARGIN_SECS: u64 = 30;

#[derive(Serialize)]
pub struct EventView {
    id: String,
    status: String,
    summary: String,
    start: String,
    end: String,
}

#[cfg(not(desktop))]
const ANDROID_UNAVAILABLE: &str = "no disponible en Android (tarea 1.7b)";

#[cfg(desktop)]
#[derive(Serialize, Deserialize, Clone, Default)]
struct Config {
    client_id: String,
    client_secret: String,
}

#[cfg(desktop)]
#[derive(Default)]
struct StateInner {
    config: Option<Config>,
    access_token: Option<String>,
    refresh_token: Option<String>,
    expires_at: Option<u64>,
    sync_token: Option<String>,
}

#[cfg(desktop)]
pub struct GcalState {
    inner: Mutex<StateInner>,
    client: Client,
}

#[cfg(desktop)]
impl GcalState {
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

#[cfg(desktop)]
fn lock_inner(state: &GcalState) -> Result<std::sync::MutexGuard<'_, StateInner>, String> {
    state
        .inner
        .lock()
        .map_err(|_| "gcal state lock poisoned".to_string())
}

#[cfg(desktop)]
fn config_path(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|error| format!("data dir error: {}", error))?;
    Ok(dir.join(CONFIG_FILE))
}

#[cfg(desktop)]
fn config_for(state: &GcalState, app: &tauri::AppHandle) -> Result<Config, String> {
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

#[cfg(desktop)]
fn truncate_chars(value: &str, limit: usize) -> String {
    if value.chars().count() <= limit {
        return value.to_string();
    }
    if limit <= 3 {
        return value.chars().take(limit).collect();
    }
    let mut truncated: String = value.chars().take(limit - 3).collect();
    truncated.push_str("...");
    truncated
}

#[cfg(desktop)]
fn truncate_body(body: &str) -> String {
    truncate_chars(body, 200)
}

#[cfg(desktop)]
fn sanitize_line(value: &str) -> String {
    value
        .chars()
        .map(|character| if character.is_control() { ' ' } else { character })
        .collect()
}

#[cfg(desktop)]
fn sanitize_error_code(value: &str) -> String {
    truncate_chars(&sanitize_line(value), 100)
}

#[cfg(desktop)]
fn now_secs() -> Result<u64, String> {
    std::time::SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .map_err(|error| format!("clock error: {}", error))
}

#[cfg(desktop)]
fn rfc3339_utc(secs: i64) -> String {
    let days = secs.div_euclid(86_400);
    let secs_of_day = secs.rem_euclid(86_400);
    let (year, month, day) = civil_from_days(days);
    let hour = secs_of_day / 3_600;
    let minute = (secs_of_day % 3_600) / 60;
    let second = secs_of_day % 60;
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
        year, month, day, hour, minute, second
    )
}

#[cfg(desktop)]
fn civil_from_days(days_since_epoch: i64) -> (i64, i64, i64) {
    let z = days_since_epoch + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let year_base = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if month <= 2 { year_base + 1 } else { year_base };
    (year, month, day)
}

#[cfg(desktop)]
fn random_urlsafe(byte_len: usize) -> Result<String, String> {
    let mut buffer = vec![0u8; byte_len];
    getrandom::fill(&mut buffer).map_err(|error| format!("random error: {}", error))?;
    Ok(URL_SAFE_NO_PAD.encode(buffer))
}

#[cfg(desktop)]
fn pkce_challenge(verifier: &str) -> String {
    let digest = Sha256::digest(verifier.as_bytes());
    URL_SAFE_NO_PAD.encode(digest)
}

#[cfg(desktop)]
fn form_encode(pairs: &[(&str, &str)]) -> String {
    let mut encoded = String::new();
    for (index, (key, value)) in pairs.iter().enumerate() {
        if index > 0 {
            encoded.push('&');
        }
        percent_encode(key, &mut encoded);
        encoded.push('=');
        percent_encode(value, &mut encoded);
    }
    encoded
}

#[cfg(desktop)]
fn percent_encode(value: &str, output: &mut String) {
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                output.push(byte as char);
            }
            _ => {
                output.push('%');
                output.push_str(&format!("{:02X}", byte));
            }
        }
    }
}

#[cfg(desktop)]
fn events_url() -> String {
    format!("{}/calendars/primary/events", CALENDAR_API_BASE)
}

#[cfg(desktop)]
fn build_auth_url(
    client_id: &str,
    redirect_uri: &str,
    challenge: &str,
    oauth_state: &str,
) -> Result<String, String> {
    let mut url = Url::parse(AUTH_ENDPOINT).map_err(|error| format!("auth url error: {}", error))?;
    url.query_pairs_mut()
        .append_pair("client_id", client_id)
        .append_pair("redirect_uri", redirect_uri)
        .append_pair("response_type", "code")
        .append_pair("scope", CALENDAR_SCOPE)
        .append_pair("code_challenge", challenge)
        .append_pair("code_challenge_method", "S256")
        .append_pair("state", oauth_state)
        .append_pair("access_type", "offline")
        .append_pair("prompt", "consent");
    Ok(url.to_string())
}

#[cfg(desktop)]
fn write_http_response(stream: &mut TcpStream, status: &str, body: &str) {
    let response = format!(
        "HTTP/1.1 {}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        status,
        body.len(),
        body
    );
    let _ = stream.write_all(response.as_bytes());
    let _ = stream.flush();
}

#[cfg(desktop)]
fn callback_target(request: &str) -> Option<String> {
    let first_line = request.lines().next()?;
    let mut parts = first_line.split_whitespace();
    let method = parts.next()?;
    if method != "GET" {
        return None;
    }
    let target = parts.next()?;
    if !target.starts_with('/') {
        return None;
    }
    Some(target.to_string())
}

#[cfg(desktop)]
fn wait_for_oauth_code(
    listener: TcpListener,
    expected_state: String,
    timeout: Duration,
) -> Result<String, String> {
    listener
        .set_nonblocking(true)
        .map_err(|error| format!("listener error: {}", error))?;
    let deadline = Instant::now() + timeout;
    let success_body = "<!doctype html><html><head><meta charset=\"utf-8\"><title>Google Calendar</title></head><body><p>Listo. Podés cerrar esta pestaña.</p></body></html>";
    let error_body = "<!doctype html><html><head><meta charset=\"utf-8\"><title>Google Calendar</title></head><body><p>No se pudo completar el inicio de sesión. Podés cerrar esta pestaña.</p></body></html>";

    loop {
        match listener.accept() {
            Ok((mut stream, _addr)) => {
                let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
                let mut buffer = [0u8; 8192];
                let read = match stream.read(&mut buffer) {
                    Ok(read) => read,
                    Err(_) => 0,
                };
                let request = String::from_utf8_lossy(&buffer[..read]);
                let target = match callback_target(&request) {
                    Some(target) => target,
                    None => {
                        write_http_response(&mut stream, "400 Bad Request", error_body);
                        continue;
                    }
                };
                let parsed = match Url::parse(&format!("http://127.0.0.1{}", target)) {
                    Ok(parsed) => parsed,
                    Err(_) => {
                        write_http_response(&mut stream, "400 Bad Request", error_body);
                        continue;
                    }
                };
                let mut code: Option<String> = None;
                let mut state: Option<String> = None;
                let mut error: Option<String> = None;
                for (key, value) in parsed.query_pairs() {
                    match key.as_ref() {
                        "code" => code = Some(value.into_owned()),
                        "state" => state = Some(value.into_owned()),
                        "error" => error = Some(value.into_owned()),
                        _ => {}
                    }
                }

                if error.is_none() && state.is_none() && code.is_none() {
                    write_http_response(&mut stream, "404 Not Found", error_body);
                    continue;
                }

                if let Some(oauth_error) = error {
                    write_http_response(&mut stream, "400 Bad Request", error_body);
                    let safe_error = sanitize_error_code(&oauth_error);
                    if oauth_error == "access_denied" {
                        println!("GCALSPIKE rust: login error=access_denied");
                        return Err("acceso denegado (access_denied)".to_string());
                    }
                    println!("GCALSPIKE rust: login error={}", safe_error);
                    return Err(format!("autorización rechazada ({})", safe_error));
                }

                let state_matches = match state.as_deref() {
                    Some(value) => value == expected_state,
                    None => false,
                };
                if !state_matches {
                    write_http_response(&mut stream, "400 Bad Request", error_body);
                    println!("GCALSPIKE rust: login callback mismatch");
                    return Err("estado de autorización inválido".to_string());
                }

                match code {
                    Some(value) if !value.is_empty() => {
                        write_http_response(&mut stream, "200 OK", success_body);
                        return Ok(value);
                    }
                    _ => {
                        write_http_response(&mut stream, "400 Bad Request", error_body);
                        return Err("respuesta sin código de autorización".to_string());
                    }
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                if Instant::now() >= deadline {
                    println!("GCALSPIKE rust: login timeout");
                    return Err("timeout esperando la autorización".to_string());
                }
                std::thread::sleep(Duration::from_millis(50));
            }
            Err(error) => {
                return Err(format!("listener error: {}", error));
            }
        }
    }
}

#[cfg(desktop)]
#[derive(Deserialize)]
struct TokenResponse {
    access_token: String,
    #[serde(default)]
    refresh_token: Option<String>,
    #[serde(default)]
    expires_in: Option<u64>,
}

#[cfg(desktop)]
#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct EventDateTime {
    #[serde(default)]
    date_time: Option<String>,
    #[serde(default)]
    date: Option<String>,
}

#[cfg(desktop)]
#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct GcalEvent {
    #[serde(default)]
    id: Option<String>,
    #[serde(default)]
    status: Option<String>,
    #[serde(default)]
    summary: Option<String>,
    #[serde(default)]
    start: Option<EventDateTime>,
    #[serde(default)]
    end: Option<EventDateTime>,
}

#[cfg(desktop)]
impl GcalEvent {
    fn id_text(&self) -> String {
        match self.id.as_ref() {
            Some(value) => value.clone(),
            None => String::new(),
        }
    }

    fn status_text(&self) -> String {
        match self.status.as_ref() {
            Some(value) => value.clone(),
            None => String::new(),
        }
    }

    fn summary_text(&self) -> String {
        match self.summary.as_ref() {
            Some(value) => value.clone(),
            None => String::new(),
        }
    }

    fn time_text(value: &Option<EventDateTime>) -> String {
        let Some(time) = value.as_ref() else {
            return String::new();
        };
        if let Some(date_time) = time.date_time.as_ref() {
            return date_time.clone();
        }
        match time.date.as_ref() {
            Some(date) => date.clone(),
            None => String::new(),
        }
    }

    fn view(&self) -> EventView {
        EventView {
            id: self.id_text(),
            status: self.status_text(),
            summary: self.summary_text(),
            start: Self::time_text(&self.start),
            end: Self::time_text(&self.end),
        }
    }
}

#[cfg(desktop)]
#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct EventsPage {
    #[serde(default)]
    items: Vec<GcalEvent>,
    #[serde(default)]
    next_page_token: Option<String>,
    #[serde(default)]
    next_sync_token: Option<String>,
}

#[cfg(desktop)]
#[derive(Deserialize)]
struct InsertResponse {
    #[serde(default)]
    id: Option<String>,
}

#[cfg(desktop)]
async fn token_error_code(response: reqwest::Response) -> String {
    let fallback = "unknown".to_string();
    let text = match response.text().await {
        Ok(text) => text,
        Err(_) => return fallback,
    };
    let value: serde_json::Value = match serde_json::from_str(&text) {
        Ok(value) => value,
        Err(_) => return fallback,
    };
    match value.get("error").and_then(|value| value.as_str()) {
        Some(code) => sanitize_error_code(code),
        None => fallback,
    }
}

#[cfg(desktop)]
async fn log_calendar_error(label: &str, response: reqwest::Response) -> String {
    let status = response.status();
    let body = match response.text().await {
        Ok(text) => truncate_body(&text),
        Err(error) => format!("<body read error: {}>", error.without_url()),
    };
    println!(
        "GCALSPIKE rust: {} error status={} body={}",
        label,
        status.as_u16(),
        body
    );
    format!("{} error status={}", label, status.as_u16())
}

#[cfg(desktop)]
fn session_expired_error() -> String {
    "sesión vencida: iniciá sesión de nuevo".to_string()
}

#[cfg(desktop)]
async fn exchange_code_for_tokens(
    state: &GcalState,
    config: &Config,
    code: &str,
    verifier: &str,
    redirect_uri: &str,
) -> Result<(), String> {
    let form = form_encode(&[
        ("client_id", &config.client_id),
        ("client_secret", &config.client_secret),
        ("code", code),
        ("code_verifier", verifier),
        ("grant_type", "authorization_code"),
        ("redirect_uri", redirect_uri),
    ]);

    let response = state
        .client
        .post(TOKEN_ENDPOINT)
        .header(
            reqwest::header::CONTENT_TYPE,
            "application/x-www-form-urlencoded",
        )
        .body(form)
        .send()
        .await
        .map_err(|_error| {
            println!("GCALSPIKE rust: token request error");
            "token request error".to_string()
        })?;

    let status = response.status();
    if !status.is_success() {
        let error_field = token_error_code(response).await;
        println!(
            "GCALSPIKE rust: token error status={} error={}",
            status.as_u16(),
            error_field
        );
        return Err(format!(
            "token error status={} error={}",
            status.as_u16(),
            error_field
        ));
    }

    let token: TokenResponse = response.json().await.map_err(|_error| {
        println!(
            "GCALSPIKE rust: token response error status={}",
            status.as_u16()
        );
        "token response error".to_string()
    })?;

    let expires_at = match token.expires_in {
        Some(secs) => Some(now_secs()?.saturating_add(secs)),
        None => None,
    };
    {
        let mut guard = lock_inner(state)?;
        guard.access_token = Some(token.access_token.clone());
        guard.refresh_token = match token.refresh_token {
            Some(value) => Some(value),
            None => guard.refresh_token.clone(),
        };
        guard.expires_at = expires_at;
        guard.sync_token = None;
    }

    println!("GCALSPIKE rust: token ok status={}", status.as_u16());
    Ok(())
}

#[cfg(desktop)]
async fn refresh_access_token(
    app: &tauri::AppHandle,
    state: &GcalState,
) -> Result<String, String> {
    let config = config_for(state, app)?;
    let refresh_token = {
        let guard = lock_inner(state)?;
        match guard.refresh_token.as_ref() {
            Some(token) => token.clone(),
            None => return Err("no hay refresh token: iniciá sesión de nuevo".to_string()),
        }
    };

    let form = form_encode(&[
        ("client_id", &config.client_id),
        ("client_secret", &config.client_secret),
        ("grant_type", "refresh_token"),
        ("refresh_token", &refresh_token),
    ]);

    let response = state
        .client
        .post(TOKEN_ENDPOINT)
        .header(
            reqwest::header::CONTENT_TYPE,
            "application/x-www-form-urlencoded",
        )
        .body(form)
        .send()
        .await
        .map_err(|_error| {
            println!("GCALSPIKE rust: token request error");
            "renovación de token falló: iniciá sesión de nuevo".to_string()
        })?;

    let status = response.status();
    if !status.is_success() {
        let error_field = token_error_code(response).await;
        println!(
            "GCALSPIKE rust: token error status={} error={}",
            status.as_u16(),
            error_field
        );
        {
            let mut guard = lock_inner(state)?;
            guard.access_token = None;
            guard.refresh_token = None;
            guard.expires_at = None;
        }
        return Err(format!(
            "renovación de token falló (status={} error={}): iniciá sesión de nuevo",
            status.as_u16(),
            error_field
        ));
    }

    let token: TokenResponse = response.json().await.map_err(|_error| {
        println!(
            "GCALSPIKE rust: token response error status={}",
            status.as_u16()
        );
        "respuesta de token inválida: iniciá sesión de nuevo".to_string()
    })?;

    let expires_at = match token.expires_in {
        Some(secs) => Some(now_secs()?.saturating_add(secs)),
        None => None,
    };
    {
        let mut guard = lock_inner(state)?;
        guard.access_token = Some(token.access_token.clone());
        guard.expires_at = expires_at;
        if let Some(new_refresh) = token.refresh_token {
            guard.refresh_token = Some(new_refresh);
        }
    }

    println!("GCALSPIKE rust: token refreshed");
    Ok(token.access_token)
}

#[cfg(desktop)]
async fn access_token_for_request(
    app: &tauri::AppHandle,
    state: &GcalState,
) -> Result<(String, bool), String> {
    let now = now_secs()?;
    let (valid_token, has_refresh) = {
        let guard = lock_inner(state)?;
        let valid = match guard.access_token.as_ref() {
            Some(token) => match guard.expires_at {
                Some(expires_at) if expires_at <= now.saturating_add(TOKEN_REFRESH_MARGIN_SECS) => {
                    None
                }
                _ => Some(token.clone()),
            },
            None => None,
        };
        (valid, guard.refresh_token.is_some())
    };

    if let Some(token) = valid_token {
        return Ok((token, false));
    }
    if !has_refresh {
        return Err("no hay sesión iniciada: iniciá sesión de nuevo".to_string());
    }
    let token = refresh_access_token(app, state).await?;
    Ok((token, true))
}

#[cfg(desktop)]
async fn send_with_token(
    label: &str,
    client: &Client,
    token: &str,
    method: &reqwest::Method,
    url: &str,
    query: &[(&str, String)],
    body: Option<&serde_json::Value>,
) -> Result<reqwest::Response, String> {
    let mut request = client
        .request(method.clone(), url)
        .query(query)
        .bearer_auth(token);
    if let Some(body) = body {
        request = request.json(body);
    }
    request.send().await.map_err(|error| {
        let detail = error.without_url().to_string();
        println!(
            "GCALSPIKE rust: {} request error body={}",
            label,
            truncate_body(&detail)
        );
        format!("{} request error: {}", label, truncate_body(&detail))
    })
}

#[cfg(desktop)]
async fn send_calendar_request(
    app: &tauri::AppHandle,
    state: &GcalState,
    label: &str,
    method: reqwest::Method,
    url: &str,
    query: &[(&str, String)],
    body: Option<serde_json::Value>,
) -> Result<reqwest::Response, String> {
    let (token, refreshed) = access_token_for_request(app, state).await?;
    let response = send_with_token(
        label,
        &state.client,
        &token,
        &method,
        url,
        query,
        body.as_ref(),
    )
    .await?;

    if response.status().as_u16() == 401 {
        if refreshed {
            return Err(session_expired_error());
        }
        let new_token = refresh_access_token(app, state).await?;
        let retried = send_with_token(
            label,
            &state.client,
            &new_token,
            &method,
            url,
            query,
            body.as_ref(),
        )
        .await?;
        if retried.status().as_u16() == 401 {
            return Err(session_expired_error());
        }
        return Ok(retried);
    }

    Ok(response)
}

#[cfg(desktop)]
async fn run_login_flow(
    app: tauri::AppHandle,
    listener: TcpListener,
    expected_state: String,
    verifier: String,
    redirect_uri: String,
) {
    let wait = tauri::async_runtime::spawn_blocking(move || {
        wait_for_oauth_code(
            listener,
            expected_state,
            Duration::from_secs(LOGIN_TIMEOUT_SECS),
        )
    });
    let code = match wait.await {
        Ok(Ok(code)) => code,
        Ok(Err(error)) => {
            println!(
                "GCALSPIKE rust: login failed reason={}",
                truncate_body(&error)
            );
            return;
        }
        Err(_) => {
            println!("GCALSPIKE rust: login failed reason=listener task error");
            return;
        }
    };

    let state = app.state::<GcalState>();
    let config = match config_for(state.inner(), &app) {
        Ok(config) => config,
        Err(error) => {
            println!(
                "GCALSPIKE rust: login failed reason={}",
                truncate_body(&error)
            );
            return;
        }
    };
    match exchange_code_for_tokens(state.inner(), &config, &code, &verifier, &redirect_uri).await {
        Ok(()) => println!("GCALSPIKE rust: login ok"),
        Err(error) => println!(
            "GCALSPIKE rust: login failed reason={}",
            truncate_body(&error)
        ),
    }
}

#[cfg(desktop)]
#[tauri::command(rename_all = "snake_case")]
pub async fn gcal_save_config(
    app: tauri::AppHandle,
    state: tauri::State<'_, GcalState>,
    client_id: String,
    client_secret: String,
) -> Result<(), String> {
    let client_id = client_id.trim().to_string();
    let client_secret = client_secret.trim().to_string();
    if client_id.is_empty() || client_secret.is_empty() {
        return Err("client_id y client_secret no pueden estar vacíos".to_string());
    }

    let config = Config {
        client_id,
        client_secret,
    };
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

    println!("GCALSPIKE rust: config saved");
    Ok(())
}

#[cfg(desktop)]
#[tauri::command(rename_all = "snake_case")]
pub async fn gcal_login(
    app: tauri::AppHandle,
    state: tauri::State<'_, GcalState>,
) -> Result<String, String> {
    let config = config_for(state.inner(), &app)?;
    let verifier = random_urlsafe(64)?;
    let challenge = pkce_challenge(&verifier);
    let oauth_state = random_urlsafe(32)?;

    let listener = TcpListener::bind(("127.0.0.1", 0))
        .map_err(|error| format!("listener bind error: {}", error))?;
    let port = listener
        .local_addr()
        .map_err(|error| format!("listener addr error: {}", error))?
        .port();
    let redirect_uri = format!("http://127.0.0.1:{}", port);
    let auth_url = build_auth_url(&config.client_id, &redirect_uri, &challenge, &oauth_state)?;

    let app_handle = app.clone();
    tauri::async_runtime::spawn(async move {
        run_login_flow(app_handle, listener, oauth_state, verifier, redirect_uri).await;
    });

    println!("GCALSPIKE rust: login started");
    if app
        .opener()
        .open_url(auth_url.clone(), None::<&str>)
        .is_err()
    {
        println!("GCALSPIKE rust: browser open failed");
    }
    Ok(auth_url)
}

#[cfg(desktop)]
#[tauri::command(rename_all = "snake_case")]
pub async fn gcal_list_full(
    app: tauri::AppHandle,
    state: tauri::State<'_, GcalState>,
) -> Result<(usize, Vec<EventView>), String> {
    let now = now_secs()?;
    let time_min = rfc3339_utc(now as i64 - SYNC_LOOKBACK_SECS);
    let mut page_token: Option<String> = None;
    let mut events: Vec<GcalEvent> = Vec::new();
    let mut next_sync_token: Option<String> = None;

    loop {
        let mut params: Vec<(&str, String)> = vec![
            ("timeMin", time_min.clone()),
            ("singleEvents", "false".to_string()),
        ];
        if let Some(page) = page_token.as_ref() {
            params.push(("pageToken", page.clone()));
        }
        let response = send_calendar_request(
            &app,
            state.inner(),
            "list",
            reqwest::Method::GET,
            &events_url(),
            &params,
            None,
        )
        .await?;
        if !response.status().is_success() {
            return Err(log_calendar_error("list", response).await);
        }
        let page_data: EventsPage = response
            .json()
            .await
            .map_err(|error| format!("list response error: {}", error.without_url()))?;
        events.extend(page_data.items);
        if let Some(token) = page_data.next_sync_token {
            next_sync_token = Some(token);
        }
        match page_data.next_page_token {
            Some(token) if !token.is_empty() => page_token = Some(token),
            _ => break,
        }
    }

    let has_sync_token = next_sync_token.is_some();
    {
        let mut guard = lock_inner(state.inner())?;
        guard.sync_token = next_sync_token;
    }

    let views: Vec<EventView> = events.iter().map(GcalEvent::view).collect();
    println!(
        "GCALSPIKE rust: list count={} has_sync_token={}",
        views.len(),
        has_sync_token
    );
    Ok((views.len(), views))
}

#[cfg(desktop)]
#[tauri::command(rename_all = "snake_case")]
pub async fn gcal_create_event(
    app: tauri::AppHandle,
    state: tauri::State<'_, GcalState>,
    summary: String,
    start_iso: String,
    end_iso: String,
) -> Result<String, String> {
    let start_iso = start_iso.trim().to_string();
    let end_iso = end_iso.trim().to_string();
    if start_iso.is_empty() || end_iso.is_empty() {
        return Err("inicio y fin son obligatorios".to_string());
    }

    let body = serde_json::json!({
        "summary": summary,
        "start": { "dateTime": start_iso },
        "end": { "dateTime": end_iso },
    });
    let response = send_calendar_request(
        &app,
        state.inner(),
        "create",
        reqwest::Method::POST,
        &events_url(),
        &[],
        Some(body),
    )
    .await?;
    let status = response.status();
    if !status.is_success() {
        return Err(log_calendar_error("create", response).await);
    }
    let created: InsertResponse = response
        .json()
        .await
        .map_err(|error| format!("create response error: {}", error.without_url()))?;
    let id = match created.id {
        Some(id) => id,
        None => String::new(),
    };
    println!(
        "GCALSPIKE rust: create status={} id={}",
        status.as_u16(),
        id
    );
    Ok(id)
}

#[cfg(desktop)]
#[tauri::command(rename_all = "snake_case")]
pub async fn gcal_sync_incremental(
    app: tauri::AppHandle,
    state: tauri::State<'_, GcalState>,
) -> Result<(usize, Vec<EventView>), String> {
    let sync_token = {
        let guard = lock_inner(state.inner())?;
        match guard.sync_token.as_ref() {
            Some(token) => token.clone(),
            None => {
                return Err("no hay syncToken guardado: hacé primero una lectura completa".to_string())
            }
        }
    };

    let mut page_token: Option<String> = None;
    let mut events: Vec<GcalEvent> = Vec::new();
    let mut next_sync_token: Option<String> = None;

    loop {
        let mut params: Vec<(&str, String)> = vec![
            ("syncToken", sync_token.clone()),
            ("singleEvents", "false".to_string()),
        ];
        if let Some(page) = page_token.as_ref() {
            params.push(("pageToken", page.clone()));
        }
        let response = send_calendar_request(
            &app,
            state.inner(),
            "sync",
            reqwest::Method::GET,
            &events_url(),
            &params,
            None,
        )
        .await?;
        if response.status().as_u16() == 410 {
            println!("GCALSPIKE rust: syncToken invalid (410)");
            let mut guard = lock_inner(state.inner())?;
            guard.sync_token = None;
            return Err("syncToken inválido (410): hacé una lectura completa de nuevo".to_string());
        }
        if !response.status().is_success() {
            return Err(log_calendar_error("sync", response).await);
        }
        let page_data: EventsPage = response
            .json()
            .await
            .map_err(|error| format!("sync response error: {}", error.without_url()))?;
        events.extend(page_data.items);
        if let Some(token) = page_data.next_sync_token {
            next_sync_token = Some(token);
        }
        match page_data.next_page_token {
            Some(token) if !token.is_empty() => page_token = Some(token),
            _ => break,
        }
    }

    if let Some(token) = next_sync_token {
        let mut guard = lock_inner(state.inner())?;
        guard.sync_token = Some(token);
    }

    let views: Vec<EventView> = events.iter().map(GcalEvent::view).collect();
    println!("GCALSPIKE rust: sync count={}", views.len());
    for view in &views {
        let summary = truncate_chars(&sanitize_line(&view.summary), 40);
        println!(
            "GCALSPIKE rust: sync event id={} status={} summary={}",
            view.id, view.status, summary
        );
    }
    Ok((views.len(), views))
}

#[cfg(not(desktop))]
#[tauri::command(rename_all = "snake_case")]
pub async fn gcal_save_config(client_id: String, client_secret: String) -> Result<(), String> {
    let _ = (client_id, client_secret);
    Err(ANDROID_UNAVAILABLE.to_string())
}

#[cfg(not(desktop))]
#[tauri::command(rename_all = "snake_case")]
pub async fn gcal_login() -> Result<String, String> {
    Err(ANDROID_UNAVAILABLE.to_string())
}

#[cfg(not(desktop))]
#[tauri::command(rename_all = "snake_case")]
pub async fn gcal_list_full() -> Result<(usize, Vec<EventView>), String> {
    Err(ANDROID_UNAVAILABLE.to_string())
}

#[cfg(not(desktop))]
#[tauri::command(rename_all = "snake_case")]
pub async fn gcal_create_event(
    summary: String,
    start_iso: String,
    end_iso: String,
) -> Result<String, String> {
    let _ = (summary, start_iso, end_iso);
    Err(ANDROID_UNAVAILABLE.to_string())
}

#[cfg(not(desktop))]
#[tauri::command(rename_all = "snake_case")]
pub async fn gcal_sync_incremental() -> Result<(usize, Vec<EventView>), String> {
    Err(ANDROID_UNAVAILABLE.to_string())
}
