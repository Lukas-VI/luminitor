use std::net::SocketAddr;
use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::State;
use axum::response::IntoResponse;
use axum::routing::{get, post};
use axum::{Json, Router};
use futures_util::StreamExt;
use luminitor_core::{AppConfig, HealthResponse, HttpConfig, Snapshot};
use tokio::sync::{broadcast, mpsc, oneshot, RwLock};
use tokio::task::JoinHandle;
use tracing::info;

pub struct HttpServerHandle {
    pub snapshots: broadcast::Sender<Snapshot>,
    shutdown_tx: Option<oneshot::Sender<()>>,
    join_handle: JoinHandle<()>,
}

impl HttpServerHandle {
    pub async fn shutdown(mut self) {
        if let Some(tx) = self.shutdown_tx.take() {
            let _ = tx.send(());
        }
        let _ = tokio::time::timeout(Duration::from_secs(2), &mut self.join_handle).await;
    }
}

#[derive(Clone)]
struct HttpState {
    started_at: Instant,
    latest_snapshot: Arc<RwLock<Option<Snapshot>>>,
    config: Arc<RwLock<AppConfig>>,
    reload_tx: mpsc::Sender<()>,
    snapshots: broadcast::Sender<Snapshot>,
}

pub async fn spawn(
    http: HttpConfig,
    config: Arc<RwLock<AppConfig>>,
    latest_snapshot: Arc<RwLock<Option<Snapshot>>>,
    reload_tx: mpsc::Sender<()>,
) -> Result<Option<HttpServerHandle>> {
    if !http.enabled {
        return Ok(None);
    }

    let (snapshots, _) = broadcast::channel(64);
    let (shutdown_tx, shutdown_rx) = oneshot::channel();
    let state = HttpState {
        started_at: Instant::now(),
        latest_snapshot,
        config,
        reload_tx,
        snapshots: snapshots.clone(),
    };
    let router = Router::new()
        .route("/healthz", get(healthz))
        .route("/v1/snapshot", get(snapshot))
        .route("/v1/config", get(config_route))
        .route("/v1/reload", post(reload))
        .route("/ws/live", get(ws_live))
        .with_state(state);

    let addr: SocketAddr = http.bind.parse().context("invalid http bind address")?;
    let join_handle = tokio::spawn(async move {
        let listener = match tokio::net::TcpListener::bind(addr).await {
            Ok(listener) => listener,
            Err(error) => {
                tracing::error!(?error, "failed to bind http listener");
                return;
            }
        };
        info!(%addr, "http transport listening");
        if let Err(error) = axum::serve(listener, router)
            .with_graceful_shutdown(async {
                let _ = shutdown_rx.await;
            })
            .await
        {
            tracing::error!(?error, "http transport stopped");
        }
    });
    Ok(Some(HttpServerHandle {
        snapshots,
        shutdown_tx: Some(shutdown_tx),
        join_handle,
    }))
}

async fn healthz(State(state): State<HttpState>) -> Json<HealthResponse> {
    let snapshot = state.latest_snapshot.read().await;
    Json(HealthResponse {
        ok: true,
        uptime_secs: state.started_at.elapsed().as_secs(),
        last_snapshot_at: snapshot.as_ref().map(|snapshot| snapshot.timestamp),
    })
}

async fn snapshot(State(state): State<HttpState>) -> Json<Option<Snapshot>> {
    Json(state.latest_snapshot.read().await.clone())
}

async fn config_route(State(state): State<HttpState>) -> Json<AppConfig> {
    Json(state.config.read().await.clone())
}

async fn reload(State(state): State<HttpState>) -> impl IntoResponse {
    let _ = state.reload_tx.send(()).await;
    Json(serde_json::json!({ "ok": true }))
}

async fn ws_live(ws: WebSocketUpgrade, State(state): State<HttpState>) -> impl IntoResponse {
    ws.on_upgrade(move |socket| live_stream(socket, state))
}

async fn live_stream(mut socket: WebSocket, state: HttpState) {
    if let Some(snapshot) = state.latest_snapshot.read().await.clone() {
        if socket
            .send(Message::Text(
                serde_json::to_string(&snapshot)
                    .unwrap_or_else(|_| "{}".to_string())
                    .into(),
            ))
            .await
            .is_err()
        {
            return;
        }
    }

    let mut rx = state.snapshots.subscribe();
    loop {
        tokio::select! {
            message = rx.recv() => {
                match message {
                    Ok(snapshot) => {
                        if socket.send(Message::Text(
                            serde_json::to_string(&snapshot).unwrap_or_else(|_| "{}".to_string()).into()
                        )).await.is_err() {
                            break;
                        }
                    }
                    Err(_) => break,
                }
            }
            incoming = socket.next() => {
                if incoming.is_none() {
                    break;
                }
            }
        }
    }
}
