use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result};
use axum::extract::{Path, Query, State};
use axum::http::header::{CONTENT_DISPOSITION, CONTENT_TYPE};
use axum::http::{HeaderValue, StatusCode};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::process::Command;

#[derive(Clone)]
struct AppState {
    config: Arc<DashboardConfig>,
    client: reqwest::Client,
}

#[derive(Debug, Clone, Deserialize)]
struct DashboardConfig {
    #[serde(default = "default_bind")]
    bind: String,
    #[serde(default = "default_packages_dir")]
    packages_dir: String,
    #[serde(default)]
    alerts_feed_url: Option<String>,
    #[serde(default)]
    device: Vec<DeviceConfig>,
}

#[derive(Debug, Clone, Deserialize)]
struct DeviceConfig {
    name: String,
    mode: String,
    #[serde(default)]
    base_url: Option<String>,
    #[serde(default)]
    host: Option<String>,
    #[serde(default)]
    user: Option<String>,
    #[serde(default)]
    password: Option<String>,
    #[serde(default)]
    host_key: Option<String>,
    #[serde(default)]
    command: Option<String>,
}

#[derive(Debug, Serialize)]
struct DeviceStatus {
    name: String,
    mode: String,
    ok: bool,
    summary: String,
    last_snapshot_at: Option<u64>,
    cpu_percent: Option<f64>,
    memory_used_bytes: Option<i64>,
    memory_total_bytes: Option<i64>,
    disk_available_bytes: Option<i64>,
    agent_version: Option<String>,
    config_version: Option<String>,
    raw_error: Option<String>,
}

#[derive(Debug, Serialize)]
struct PackageInfo {
    name: String,
    size_bytes: u64,
    download_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct AlertInfo {
    id: String,
    site: String,
    device_id: String,
    severity: String,
    rule: String,
    summary: String,
    value: Option<Value>,
    threshold: Option<Value>,
    updated_at: Option<u64>,
}

#[derive(Debug, Serialize)]
struct DashboardPayload {
    generated_at: u64,
    hub_version: String,
    device_count: usize,
    online_count: usize,
    issue_count: usize,
    alert_count: usize,
    packages: Vec<PackageInfo>,
    alerts: Vec<AlertInfo>,
    devices: Vec<DeviceStatus>,
}

#[derive(Debug, Deserialize)]
struct DeviceQuery {
    name: String,
}

#[tokio::main]
async fn main() -> Result<()> {
    let config_path = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("examples/dashboard/devices.toml"));
    let raw = fs::read_to_string(&config_path)
        .with_context(|| format!("failed to read {}", config_path.display()))?;
    let config: DashboardConfig = toml::from_str(&raw)
        .with_context(|| format!("failed to parse {}", config_path.display()))?;

    let state = AppState {
        config: Arc::new(config.clone()),
        client: reqwest::Client::builder()
            .timeout(Duration::from_secs(3))
            .build()?,
    };

    let app = Router::new()
        .route("/", get(index))
        .route("/api/devices", get(devices))
        .route("/api/device", get(device))
        .route("/api/alerts", get(alerts))
        .route("/api/dashboard", get(dashboard))
        .route("/packages/{*path}", get(package_download))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind(&config.bind).await?;
    axum::serve(listener, app).await?;
    Ok(())
}

fn default_bind() -> String {
    "127.0.0.1:9580".to_string()
}

fn default_packages_dir() -> String {
    "dist/packages".to_string()
}

async fn index() -> Html<&'static str> {
    Html(
        r#"<!doctype html>
<html>
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1" />
  <title>Luminitor Hub Beta</title>
  <style>
    :root { color-scheme: light; --bg:#efe8da; --panel:#fff8ef; --card:#fffdf8; --ink:#172126; --muted:#687276; --line:#d8c7b0; --good:#166534; --bad:#991b1b; --accent:#155e75; --warn:#9a6700; --soft:#f5ead9; }
    * { box-sizing:border-box; }
    body { margin:0; font-family: "Segoe UI", "Noto Sans SC", sans-serif; background:
      radial-gradient(circle at top left, rgba(255,255,255,.55), transparent 26%),
      linear-gradient(135deg,#efe8da,#dfe8ec 55%,#e8efe4);
      color:var(--ink); }
    main { max-width:1400px; margin:0 auto; padding:32px 20px 56px; }
    h1 { margin:0 0 6px; font-size:36px; letter-spacing:.02em; }
    h2 { margin:0 0 12px; font-size:20px; }
    p { margin:0 0 22px; color:var(--muted); max-width:900px; }
    .stats { display:grid; grid-template-columns:repeat(auto-fit,minmax(160px,1fr)); gap:14px; margin-bottom:18px; }
    .stat { background:var(--panel); border:1px solid var(--line); border-radius:18px; padding:16px; box-shadow:0 10px 28px rgba(23,33,38,.08); }
    .stat strong { display:block; font-size:28px; margin-top:8px; }
    .layout { display:grid; grid-template-columns:minmax(0,1fr) 340px; gap:18px; align-items:start; }
    .sidebar { display:grid; gap:18px; position:sticky; top:20px; }
    .packages, .alerts { background:var(--panel); border:1px solid var(--line); border-radius:18px; padding:18px; box-shadow:0 12px 32px rgba(24,32,34,.08); }
    .packages ul { list-style:none; margin:0; padding:0; display:grid; gap:10px; }
    .packages a { color:var(--accent); text-decoration:none; font-weight:600; }
    .packages a:hover { text-decoration:underline; }
    .alerts ul { list-style:none; margin:0; padding:0; display:grid; gap:10px; }
    .alert { padding:10px 12px; border-radius:14px; background:#fff4e6; border:1px solid var(--line); }
    .alert strong { display:block; margin-bottom:4px; }
    .alert small { color:var(--muted); }
    .grid { display:grid; grid-template-columns:repeat(auto-fit,minmax(300px,1fr)); gap:18px; }
    .card { background:var(--card); border:1px solid var(--line); border-radius:18px; padding:18px; box-shadow:0 12px 32px rgba(24,32,34,.08); }
    .head { display:flex; justify-content:space-between; align-items:center; gap:12px; margin-bottom:14px; }
    .badge { padding:4px 10px; border-radius:999px; font-size:12px; font-weight:700; }
    .ok { background:#dcfce7; color:var(--good); }
    .bad { background:#fee2e2; color:var(--bad); }
    .warn { background:#fef3c7; color:var(--warn); }
    .kv { display:grid; grid-template-columns:1fr auto; gap:8px 12px; font-size:14px; margin-bottom:12px; }
    .kv span:nth-child(odd) { color:var(--muted); }
    .actions { display:flex; gap:10px; flex-wrap:wrap; margin-top:10px; }
    .button { display:inline-flex; align-items:center; justify-content:center; padding:8px 12px; border-radius:999px; background:var(--soft); color:var(--accent); text-decoration:none; font-weight:600; font-size:13px; border:1px solid var(--line); }
    details { margin-top:12px; }
    summary { cursor:pointer; color:var(--accent); font-weight:600; }
    pre { margin-top:10px; padding:12px; border-radius:12px; background:#f6efe4; overflow:auto; font-size:12px; white-space:pre-wrap; }
    @media (max-width: 1040px) { .layout { grid-template-columns:1fr; } .sidebar { position:static; } }
  </style>
</head>
<body>
  <main>
    <h1>Luminitor Hub Beta</h1>
    <p>统一设备视图、交付包索引和边缘诊断面板。页面每 5 秒刷新，聚合 agent、Node-RED 与边缘探针状态，适合生产试点和客户演示。</p>
    <section class="stats" id="stats"></section>
    <section class="layout">
      <div id="grid" class="grid"></div>
      <aside class="sidebar">
        <section class="alerts">
          <h2>Active Alerts</h2>
          <div id="alerts">loading...</div>
        </section>
        <section class="packages">
          <h2>Installer Artifacts</h2>
          <div id="packages">loading...</div>
        </section>
      </aside>
    </section>
  </main>
  <script>
    function formatBytes(value) {
      if (value == null || Number.isNaN(value)) return '-';
      const units = ['B', 'KB', 'MB', 'GB', 'TB'];
      let size = Number(value);
      let unit = 0;
      while (size >= 1024 && unit < units.length - 1) {
        size /= 1024;
        unit += 1;
      }
      return `${size.toFixed(size >= 10 || unit === 0 ? 0 : 1)} ${units[unit]}`;
    }
    function formatTs(value) {
      if (!value) return '-';
      return new Date(value * 1000).toLocaleString();
    }
    function formatPercent(value) {
      if (value == null || Number.isNaN(value)) return '-';
      return `${Number(value).toFixed(1)}%`;
    }
    async function refresh() {
      const res = await fetch('/api/dashboard');
      const payload = await res.json();
      const items = payload.devices;
      const stats = document.getElementById('stats');
      stats.innerHTML = `
        <section class="stat"><span>Hub</span><strong>${payload.hub_version}</strong></section>
        <section class="stat"><span>Devices</span><strong>${payload.device_count}</strong></section>
        <section class="stat"><span>Online</span><strong>${payload.online_count}</strong></section>
        <section class="stat"><span>Issues</span><strong>${payload.issue_count}</strong></section>
        <section class="stat"><span>Alerts</span><strong>${payload.alert_count}</strong></section>
        <section class="stat"><span>Updated</span><strong>${formatTs(payload.generated_at)}</strong></section>
      `;
      const packages = document.getElementById('packages');
      packages.innerHTML = payload.packages.length
        ? `<ul>${payload.packages.map(pkg => `<li><a href="${pkg.download_url}">${pkg.name}</a><br/><small>${formatBytes(pkg.size_bytes)}</small></li>`).join('')}</ul>`
        : 'no packages';
      const alerts = document.getElementById('alerts');
      alerts.innerHTML = payload.alerts.length
        ? `<ul>${payload.alerts.map(alert => `<li class="alert"><strong>${alert.summary}</strong><small>${alert.severity} · ${alert.rule} · ${formatTs(alert.updated_at)}</small></li>`).join('')}</ul>`
        : 'no active alerts';
      const grid = document.getElementById('grid');
      grid.innerHTML = items.map(item => `
        <section class="card">
          <div class="head">
            <div>
              <strong>${item.name}</strong><br/>
              <small>${item.mode}</small>
            </div>
            <span class="badge ${item.ok ? 'ok' : (item.summary === 'segfault' ? 'bad' : 'warn')}">${item.ok ? 'ONLINE' : 'ISSUE'}</span>
          </div>
          <div class="kv">
            <span>Summary</span><span>${item.summary ?? '-'}</span>
            <span>Snapshot</span><span>${formatTs(item.last_snapshot_at)}</span>
            <span>CPU</span><span>${formatPercent(item.cpu_percent)}</span>
            <span>Memory</span><span>${formatBytes(item.memory_used_bytes)} / ${formatBytes(item.memory_total_bytes)}</span>
            <span>Disk Free</span><span>${formatBytes(item.disk_available_bytes)}</span>
            <span>Agent</span><span>${item.agent_version ?? '-'}</span>
            <span>Config</span><span>${item.config_version ?? '-'}</span>
          </div>
          <div class="actions">
            <a class="button" href="/api/device?name=${encodeURIComponent(item.name)}" target="_blank" rel="noreferrer">JSON</a>
          </div>
          ${item.raw_error ? `<details><summary>Raw error</summary><pre>${item.raw_error}</pre></details>` : ''}
        </section>`).join('');
    }
    refresh();
    setInterval(refresh, 5000);
  </script>
</body>
</html>"#,
    )
}

async fn devices(State(state): State<AppState>) -> Json<Vec<DeviceStatus>> {
    Json(load_devices(&state).await)
}

async fn device(
    Query(query): Query<DeviceQuery>,
    State(state): State<AppState>,
) -> Result<Json<DeviceStatus>, StatusCode> {
    load_devices(&state)
        .await
        .into_iter()
        .find(|item| item.name == query.name)
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}

async fn alerts(State(state): State<AppState>) -> Json<Vec<AlertInfo>> {
    Json(load_alerts(&state).await)
}

async fn dashboard(State(state): State<AppState>) -> Json<DashboardPayload> {
    let devices = load_devices(&state).await;
    let alerts = load_alerts(&state).await;
    let online_count = devices.iter().filter(|item| item.ok).count();
    let issue_count = devices.len().saturating_sub(online_count);
    Json(DashboardPayload {
        generated_at: luminitor_core::unix_timestamp_secs(),
        hub_version: env!("CARGO_PKG_VERSION").to_string(),
        device_count: devices.len(),
        online_count,
        issue_count,
        alert_count: alerts.len(),
        packages: load_packages(&state.config.packages_dir),
        alerts,
        devices,
    })
}

async fn load_devices(state: &AppState) -> Vec<DeviceStatus> {
    let mut statuses = Vec::new();
    for device in &state.config.device {
        let items = match device.mode.as_str() {
            "direct_http" => vec![fetch_http(&state.client, device).await],
            "ssh_exec" => vec![fetch_ssh(device).await],
            "feed_http" => fetch_feed_http(&state.client, device).await,
            _ => vec![DeviceStatus {
                name: device.name.clone(),
                mode: device.mode.clone(),
                ok: false,
                summary: "unsupported mode".to_string(),
                last_snapshot_at: None,
                cpu_percent: None,
                memory_used_bytes: None,
                memory_total_bytes: None,
                disk_available_bytes: None,
                agent_version: None,
                config_version: None,
                raw_error: Some("unsupported mode".to_string()),
            }],
        };
        statuses.extend(items);
    }
    statuses.sort_by(|a, b| a.name.cmp(&b.name));
    statuses
}

async fn load_alerts(state: &AppState) -> Vec<AlertInfo> {
    let Some(url) = state.config.alerts_feed_url.clone() else {
        return Vec::new();
    };

    let response = state.client.get(url).send().await;
    let Ok(response) = response else {
        return Vec::new();
    };
    let Ok(payload) = response.json::<Value>().await else {
        return Vec::new();
    };
    let mut alerts = payload
        .get("alerts")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .filter_map(|item| serde_json::from_value::<AlertInfo>(item).ok())
        .collect::<Vec<_>>();
    alerts.sort_by(|a, b| {
        let severity_rank = |value: &str| match value {
            "critical" => 0,
            "warning" => 1,
            _ => 9,
        };
        severity_rank(&a.severity)
            .cmp(&severity_rank(&b.severity))
            .then_with(|| {
                b.updated_at
                    .unwrap_or_default()
                    .cmp(&a.updated_at.unwrap_or_default())
            })
    });
    alerts
}

fn load_packages(path: &str) -> Vec<PackageInfo> {
    let mut packages = Vec::new();
    if let Ok(entries) = fs::read_dir(path) {
        for entry in entries.flatten() {
            if let Ok(metadata) = entry.metadata() {
                if metadata.is_file() {
                    packages.push(PackageInfo {
                        name: entry.file_name().to_string_lossy().to_string(),
                        size_bytes: metadata.len(),
                        download_url: format!("/packages/{}", entry.file_name().to_string_lossy()),
                    });
                }
            }
        }
        packages.sort_by(|a, b| a.name.cmp(&b.name));
    }
    packages
}

async fn package_download(Path(path): Path<String>, State(state): State<AppState>) -> Response {
    let sanitized = path.replace('\\', "/");
    if sanitized.contains("..") || sanitized.is_empty() {
        return StatusCode::BAD_REQUEST.into_response();
    }

    let full_path = PathBuf::from(&state.config.packages_dir).join(&sanitized);
    match tokio::fs::read(&full_path).await {
        Ok(content) => {
            let mut response = (StatusCode::OK, content).into_response();
            response.headers_mut().insert(
                CONTENT_TYPE,
                HeaderValue::from_static("application/octet-stream"),
            );
            if let Ok(value) =
                HeaderValue::from_str(&format!("attachment; filename=\"{}\"", sanitized))
            {
                response.headers_mut().insert(CONTENT_DISPOSITION, value);
            }
            response
        }
        Err(_) => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn fetch_http(client: &reqwest::Client, device: &DeviceConfig) -> DeviceStatus {
    let base = device.base_url.clone().unwrap_or_default();
    let health_url = format!("{base}/healthz");
    let snapshot_url = format!("{base}/v1/snapshot");

    let health = client.get(&health_url).send().await;
    let snapshot = client.get(&snapshot_url).send().await;

    match (health, snapshot) {
        (Ok(health), Ok(snapshot)) => {
            let health_json = health.json::<Value>().await.ok();
            let snapshot_json = snapshot.json::<Value>().await.ok();
            let ok = health_json
                .as_ref()
                .and_then(|v| v.get("ok"))
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let last_snapshot_at = health_json
                .as_ref()
                .and_then(|v| v.get("last_snapshot_at"))
                .and_then(|v| v.as_u64());
            let cpu_percent =
                extract_metric_number(snapshot_json.as_ref(), "system", "cpu.usage_percent");
            let memory_used_bytes =
                extract_metric_integer(snapshot_json.as_ref(), "system", "memory.used_bytes");
            let memory_total_bytes =
                extract_metric_integer(snapshot_json.as_ref(), "system", "memory.total_bytes");
            let disk_available_bytes =
                extract_metric_integer(snapshot_json.as_ref(), "system", "disk.available_bytes");
            let agent_version = snapshot_json
                .as_ref()
                .and_then(|v| v.get("agent_version"))
                .and_then(|v| v.as_str())
                .map(str::to_string);
            let config_version = snapshot_json
                .as_ref()
                .and_then(|v| v.get("config_version"))
                .and_then(|v| v.as_str())
                .map(str::to_string);

            DeviceStatus {
                name: device.name.clone(),
                mode: device.mode.clone(),
                ok,
                summary: if ok {
                    "direct_http ok".to_string()
                } else {
                    "health returned false".to_string()
                },
                last_snapshot_at,
                cpu_percent,
                memory_used_bytes,
                memory_total_bytes,
                disk_available_bytes,
                agent_version,
                config_version,
                raw_error: None,
            }
        }
        (health_err, snapshot_err) => DeviceStatus {
            name: device.name.clone(),
            mode: device.mode.clone(),
            ok: false,
            summary: "direct_http failed".to_string(),
            last_snapshot_at: None,
            cpu_percent: None,
            memory_used_bytes: None,
            memory_total_bytes: None,
            disk_available_bytes: None,
            agent_version: None,
            config_version: None,
            raw_error: Some(format!(
                "health={:?}; snapshot={:?}",
                health_err.err(),
                snapshot_err.err()
            )),
        },
    }
}

async fn fetch_feed_http(client: &reqwest::Client, device: &DeviceConfig) -> Vec<DeviceStatus> {
    let url = device.base_url.clone().unwrap_or_default();
    let response = client.get(&url).send().await;

    match response {
        Ok(response) => match response.json::<Value>().await {
            Ok(payload) => {
                let devices = payload
                    .get("devices")
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default();

                if devices.is_empty() {
                    return vec![DeviceStatus {
                        name: device.name.clone(),
                        mode: device.mode.clone(),
                        ok: false,
                        summary: "feed_http returned no devices".to_string(),
                        last_snapshot_at: None,
                        cpu_percent: None,
                        memory_used_bytes: None,
                        memory_total_bytes: None,
                        disk_available_bytes: None,
                        agent_version: None,
                        config_version: None,
                        raw_error: Some(payload.to_string()),
                    }];
                }

                return devices
                    .into_iter()
                    .map(|item| {
                        let site = item
                            .get("site")
                            .and_then(Value::as_str)
                            .unwrap_or("unknown-site");
                        let device_id = item
                            .get("device_id")
                            .and_then(Value::as_str)
                            .unwrap_or("unknown-device");
                        let state = item
                            .get("state")
                            .and_then(Value::as_str)
                            .unwrap_or("unknown");
                        let last_seen_at = item
                            .get("last_seen_at")
                            .and_then(Value::as_u64)
                            .or_else(|| item.get("timestamp").and_then(Value::as_u64));
                        let ok = match state {
                            "online" => true,
                            "offline" => false,
                            _ => last_seen_at
                                .map(|ts| {
                                    luminitor_core::unix_timestamp_secs().saturating_sub(ts) <= 120
                                })
                                .unwrap_or(false),
                        };

                        DeviceStatus {
                            name: format!("{site}/{device_id}"),
                            mode: format!("{} via {}", device.mode, device.name),
                            ok,
                            summary: format!("{state} via nodered"),
                            last_snapshot_at: item
                                .get("last_metrics_at")
                                .and_then(Value::as_u64)
                                .or(last_seen_at),
                            cpu_percent: item.get("cpu_percent").and_then(Value::as_f64),
                            memory_used_bytes: item
                                .get("memory_used_bytes")
                                .and_then(Value::as_i64),
                            memory_total_bytes: item
                                .get("memory_total_bytes")
                                .and_then(Value::as_i64),
                            disk_available_bytes: item
                                .get("disk_available_bytes")
                                .and_then(Value::as_i64),
                            agent_version: item
                                .get("agent_version")
                                .and_then(Value::as_str)
                                .map(str::to_string),
                            config_version: item
                                .get("config_version")
                                .and_then(Value::as_str)
                                .map(str::to_string),
                            raw_error: None,
                        }
                    })
                    .collect();
            }
            Err(error) => {
                return vec![DeviceStatus {
                    name: device.name.clone(),
                    mode: device.mode.clone(),
                    ok: false,
                    summary: "feed_http parse failed".to_string(),
                    last_snapshot_at: None,
                    cpu_percent: None,
                    memory_used_bytes: None,
                    memory_total_bytes: None,
                    disk_available_bytes: None,
                    agent_version: None,
                    config_version: None,
                    raw_error: Some(error.to_string()),
                }]
            }
        },
        Err(error) => {
            vec![DeviceStatus {
                name: device.name.clone(),
                mode: device.mode.clone(),
                ok: false,
                summary: "feed_http failed".to_string(),
                last_snapshot_at: None,
                cpu_percent: None,
                memory_used_bytes: None,
                memory_total_bytes: None,
                disk_available_bytes: None,
                agent_version: None,
                config_version: None,
                raw_error: Some(error.to_string()),
            }]
        }
    }
}

async fn fetch_ssh(device: &DeviceConfig) -> DeviceStatus {
    let plink = PathBuf::from(r"E:\Tools\luminitor\putty\plink.exe");
    let host = device.host.clone().unwrap_or_default();
    let user = device.user.clone().unwrap_or_else(|| "root".to_string());
    let password = device.password.clone().unwrap_or_default();
    let host_key = device.host_key.clone().unwrap_or_default();
    let command = device
        .command
        .clone()
        .unwrap_or_else(|| "uname -a".to_string());

    let output = Command::new(plink)
        .arg("-ssh")
        .arg("-batch")
        .arg("-pw")
        .arg(password)
        .arg("-hostkey")
        .arg(host_key)
        .arg(format!("{user}@{host}"))
        .arg(command)
        .output()
        .await;

    match output {
        Ok(output) => {
            let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
            let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
            let stdout_json = serde_json::from_str::<Value>(&stdout).ok();
            let json_ok = stdout_json
                .as_ref()
                .and_then(|value| value.get("ok"))
                .and_then(|value| value.as_bool());
            let json_last_snapshot = stdout_json
                .as_ref()
                .and_then(|value| value.get("last_snapshot_at"))
                .and_then(|value| value.as_u64());
            let segfault =
                stdout.contains("Segmentation fault") || stderr.contains("Segmentation fault");
            DeviceStatus {
                name: device.name.clone(),
                mode: device.mode.clone(),
                ok: if segfault {
                    false
                } else {
                    json_ok.unwrap_or(output.status.success())
                },
                summary: if segfault {
                    "segfault".to_string()
                } else if let Some(ok) = json_ok {
                    if ok {
                        "ssh_exec json ok".to_string()
                    } else {
                        "ssh_exec json issue".to_string()
                    }
                } else if output.status.success() {
                    stdout.lines().next().unwrap_or("ssh ok").to_string()
                } else {
                    "ssh_exec failed".to_string()
                },
                last_snapshot_at: json_last_snapshot,
                cpu_percent: stdout_json
                    .as_ref()
                    .and_then(|value| value.get("cpu_percent"))
                    .and_then(Value::as_f64),
                memory_used_bytes: stdout_json
                    .as_ref()
                    .and_then(|value| value.get("memory_used_bytes"))
                    .and_then(Value::as_i64),
                memory_total_bytes: stdout_json
                    .as_ref()
                    .and_then(|value| value.get("memory_total_bytes"))
                    .and_then(Value::as_i64),
                disk_available_bytes: stdout_json
                    .as_ref()
                    .and_then(|value| value.get("disk_available_bytes"))
                    .and_then(Value::as_i64),
                agent_version: stdout_json
                    .as_ref()
                    .and_then(|value| value.get("agent_version"))
                    .and_then(|value| value.as_str())
                    .map(str::to_string),
                config_version: stdout_json
                    .as_ref()
                    .and_then(|value| value.get("config_version"))
                    .and_then(|value| value.as_str())
                    .map(str::to_string),
                raw_error: if stderr.is_empty() {
                    if stdout_json.is_some() {
                        None
                    } else {
                        Some(stdout)
                    }
                } else {
                    Some(stderr)
                },
            }
        }
        Err(error) => DeviceStatus {
            name: device.name.clone(),
            mode: device.mode.clone(),
            ok: false,
            summary: "ssh_exec spawn failed".to_string(),
            last_snapshot_at: None,
            cpu_percent: None,
            memory_used_bytes: None,
            memory_total_bytes: None,
            disk_available_bytes: None,
            agent_version: None,
            config_version: None,
            raw_error: Some(error.to_string()),
        },
    }
}

fn extract_metric_number(snapshot: Option<&Value>, collector: &str, metric: &str) -> Option<f64> {
    extract_metric(snapshot, collector, metric).and_then(Value::as_f64)
}

fn extract_metric_integer(snapshot: Option<&Value>, collector: &str, metric: &str) -> Option<i64> {
    extract_metric(snapshot, collector, metric).and_then(Value::as_i64)
}

fn extract_metric<'a>(
    snapshot: Option<&'a Value>,
    collector: &str,
    metric: &str,
) -> Option<&'a Value> {
    let metrics = snapshot?.get("metrics")?.as_array()?;
    metrics.iter().find_map(|item| {
        let item_collector = item.get("collector")?.as_str()?;
        let item_metric = item.get("metric")?.as_str()?;
        if item_collector == collector && item_metric == metric {
            item.get("value")
        } else {
            None
        }
    })
}
